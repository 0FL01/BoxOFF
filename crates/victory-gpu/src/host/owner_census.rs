//! Qualification only. Compare declarations and the pre-clear write bitmap
//! with snapshots of the xmem index; never prepare a view or alter publication.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::owner_access::{AccessKind, inventory};
use super::{HostList, join_ranges};
use crate::backing::{
    PHYSICAL_PAGE_BYTES as PAGE, PhysicalMappingClass, PhysicalPageAlias,
    PhysicalPageIdentity, PhysicalPageInspection, inspect_physical_pages,
    snapshot_physical_page_aliases,
};
use crate::shadow::{Shadow, SparseOwnerCensusRoot};

// A wide/unknown declaration must not turn into an unbounded page inventory.
// The bound is 4 GiB of 64 KiB pages per submission and reporting window.
const MAX_PAGES: usize = 65_536;

fn route_census() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_OWNER_ROUTE_CENSUS").is_some_and(|v| v == "1"))
}

pub(super) fn observes_first() -> bool {
    enabled() && route_census() && !crate::heap_worker::on()
}

struct SourceProbe {
    index: usize,
    comparison: crate::shadow::physical_routes::ByteComparison,
}

/// Old bindless writes can stay in the GPU shadow, while a partial refresh
/// need not initialize neighboring CPU bytes. A stable physical identity
/// alone is not evidence that an eager upload from CPU reproduces the old
/// GPU-visible bytes. Probe at most one owner per diagnostic second.
fn source_probe(addresses: &[usize], pages: &[PhysicalPageInspection]) -> Option<SourceProbe> {
    static ON: OnceLock<bool> = OnceLock::new();
    static LIMIT: Mutex<Option<(Instant, usize)>> = Mutex::new(None);
    if !observes_first()
        || !*ON.get_or_init(|| std::env::var_os("VICTORY_OWNER_BYTE_CENSUS").is_some_and(|v| v == "1"))
    {
        return None;
    }
    let seed = {
        let mut last = LIMIT.lock().unwrap_or_else(|e| e.into_inner());
        let next = match *last {
            Some((time, _)) if time.elapsed() < Duration::from_secs(1) => return None,
            Some((_, seed)) => seed.wrapping_add(97),
            None => 0,
        };
        *last = Some((Instant::now(), next));
        next
    };
    let ordinary = |p: &PhysicalPageInspection| {
        p.map_incarnation != 0 && p.class == PhysicalMappingClass::MultiAlias
    };
    let n = pages.iter().filter(|p| ordinary(p)).count();
    let index = pages.iter().enumerate().filter(|(_, p)| ordinary(p)).nth(seed.checked_rem(n)?)?.0;
    let p = pages[index];
    let id = p.identity?;
    let anchor = PhysicalPageAlias { at: addresses[index], map_incarnation: p.map_incarnation };
    let mut aliases = [PhysicalPageAlias::default(); 32];
    let section = snapshot_physical_page_aliases(anchor, id, &mut aliases)?;
    let mut physical = vec![0u8; PAGE];
    // Sample the indexed alias without creating a side mapping or pinning
    // whole promotion. Ordinary title stores and native I/O may still race
    // this guarded read; it is not a coherent snapshot or an access lease.
    if !super::read_into(anchor.at as *const u8, &mut physical) {
        return None;
    }
    // SAFETY: this census is called under submitted, on the synchronous
    // path after confirming the prior queue point, with no heap worker.
    let comparison = unsafe { crate::shadow::physical_routes::compare_l0(
        &aliases[..section.count], physical.as_slice().try_into().ok()?,
    ) };
    let mut recheck = [PhysicalPageAlias::default(); 32];
    if snapshot_physical_page_aliases(anchor, id, &mut recheck) != Some(section)
        || aliases[..section.count] != recheck[..section.count]
    {
        return None;
    }
    Some(SourceProbe { index, comparison })
}

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    #[cfg(feature = "diagnostics")]
    if super::no_work() {
        return false;
    }
    *ON.get_or_init(|| std::env::var("VICTORY_OWNER_CENSUS").as_deref() == Ok("1"))
}

fn range(at: usize, len: usize) -> Option<(usize, usize)> {
    at.checked_add(len)
        .filter(|&end| end > at)
        .map(|end| (at, end))
}

fn overlaps(ranges: &[(usize, usize)], at: usize) -> bool {
    let i = ranges.partition_point(|&(_, end)| end <= at);
    ranges
        .get(i)
        .is_some_and(|&(start, _)| start < at.saturating_add(PAGE))
}

fn page_addresses(ranges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut pages = Vec::new();
    join_ranges(
        &mut pages,
        ranges.iter().map(|&(a, e)| (a / PAGE, e.div_ceil(PAGE))),
    );
    if pages.iter().map(|&(a, e)| e - a).sum::<usize>() > MAX_PAGES {
        return None;
    }
    Some(
        pages
            .into_iter()
            .flat_map(|(a, e)| (a..e).map(|i| i * PAGE))
            .collect(),
    )
}

fn mark_bit(words: Option<*const u32>, at: usize) -> Option<bool> {
    let words = words.filter(|_| at < 1usize << 40)?;
    // SAFETY: `words` points into the retained bitmap. Both callers have
    // verified the queue point and are serializing synchronous submits.
    Some(unsafe { crate::marks::is_word_bit_set(words, at).0 })
}

pub(super) struct Submission {
    addrs: Vec<usize>,
    before: Vec<PhysicalPageInspection>,
    before_marks: Vec<Option<bool>>,
    roots: Vec<SparseOwnerCensusRoot>,
    forced: Vec<(usize, usize)>,
    read_hints: Vec<(usize, usize)>,
    read_owners: Option<HashSet<PhysicalPageIdentity>>,
    first_owners: Option<HashSet<PhysicalPageIdentity>>,
    first_candidates: usize,
    source_probe: Option<SourceProbe>,
    declared_va_bytes: usize,
    opaque_host: bool,
    bindless: bool,
    writable_bindless: bool,
    first_uninspected: bool,
}

impl Submission {
    pub(super) fn observe(
        runs: &[&HostList],
        writes: &[(Arc<Shadow>, usize, usize)],
        consulted_first: &[(usize, usize)],
    ) -> Option<Self> {
        let mut ranges = Vec::new();
        join_ranges(
            &mut ranges,
            writes.iter().filter_map(|(shadow, at, len)| {
                shadow.is_sparse().then(|| range(*at, *len)).flatten()
            }),
        );
        if ranges.is_empty() {
            return None;
        }
        let Some(addrs) = page_addresses(&ranges) else {
            WINDOW
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get_or_insert_with(Window::new)
                .oversize += 1;
            return None;
        };
        let mut roots = HashMap::new();
        for (shadow, _, _) in writes {
            if shadow.is_sparse() {
                roots
                    .entry(shadow.root_key())
                    .or_insert_with(|| shadow.owner_census_root());
            }
        }
        let mut roots: Vec<_> = roots.into_values().flatten().collect();
        roots.sort_unstable_by_key(|root| root.start);
        let inventory = inventory(runs);
        let mut forced = Vec::new();
        let mut read_hints = Vec::new();
        let mut opaque_host = false;
        let mut bindless = false;
        let mut writable_bindless = false;
        for run in inventory.runs {
            bindless |= run.bindless_heaps > 0;
            writable_bindless |= run.writable_bindless_heaps > 0;
            opaque_host |= run.unknown_host_callbacks > 0 || run.invalid_ranges > 0;
            for access in run.ranges {
                let span = (access.span.start, access.span.end);
                match access.kind {
                    AccessKind::GpuWrite { unmarked: true } => forced.push(span),
                    AccessKind::CpuRead
                    | AccessKind::ControlRead
                    | AccessKind::TextureSource
                    | AccessKind::TextureBack => read_hints.push(span),
                    _ => {}
                }
            }
        }
        join_ranges(&mut forced, std::iter::empty());
        join_ranges(&mut read_hints, std::iter::empty());
        let first_owners = observes_first()
            .then(|| page_addresses(consulted_first))
            .flatten()
            .map(|pages| {
                inspect_physical_pages(&pages)
                    .into_iter()
                    .filter_map(|page| page.identity)
                    .collect()
            });
        let (before, read_owners) = if let Some(mut pages) = page_addresses(&read_hints) {
            pages.extend_from_slice(&addrs);
            let mut inspected = inspect_physical_pages(&pages);
            let before = inspected.split_off(pages.len() - addrs.len());
            (
                before,
                Some(
                    inspected
                        .into_iter()
                        .filter_map(|page| page.identity)
                        .collect(),
                ),
            )
        } else {
            (inspect_physical_pages(&addrs), None)
        };
        let words = crate::marks::existing_words_ptr();
        let before_marks = addrs.iter().map(|&at| mark_bit(words, at)).collect();
        let source_probe = source_probe(&addrs, &before);
        Some(Self {
            addrs,
            before,
            before_marks,
            roots,
            forced,
            read_hints,
            read_owners,
            first_owners,
            first_candidates: consulted_first.len(),
            source_probe,
            declared_va_bytes: ranges.iter().map(|&(a, e)| e - a).sum(),
            opaque_host,
            bindless,
            writable_bindless,
            first_uninspected: inventory.first_uninspected,
        })
    }

    pub(super) fn after_gpu(self) {
        let after = inspect_physical_pages(&self.addrs);
        let marks = crate::marks::existing_words_ptr();
        let mut guard = WINDOW.lock().unwrap_or_else(|e| e.into_inner());
        let w = guard.get_or_insert_with(Window::new);
        w.submissions += 1;
        w.opaque_host += u64::from(self.opaque_host);
        w.bindless += u64::from(self.bindless);
        w.writable_bindless += u64::from(self.writable_bindless);
        w.first_uninspected += u64::from(self.first_uninspected);
        if self.first_owners.is_some() {
            w.first_scoped_submissions += 1;
            w.first_candidates += self.first_candidates;
        }
        w.read_hint_oversize += u64::from(self.read_owners.is_none());
        w.declared_va_bytes += self.declared_va_bytes as u64;
        w.mark_samples += u64::from(marks.is_some());
        let mut physical = HashSet::new();
        let mut section = SectionQuery::default();
        for (i, (((at, pre), post), before_mark)) in self
            .addrs
            .into_iter()
            .zip(self.before)
            .zip(after)
            .zip(self.before_marks)
            .enumerate()
        {
            let stable = pre.identity == post.identity
                && pre.class == post.class
                && pre.map_incarnation == post.map_incarnation;
            if !stable && pre.identity.is_some() && pre.identity == post.identity {
                w.same_physical_changed += 1;
            }
            let class = if !stable {
                w.endpoint_changed += 1;
                "changed_between_xmem_endpoints"
            } else {
                match pre.class {
                    PhysicalMappingClass::Ordinary => "ordinary",
                    PhysicalMappingClass::MultiAlias => "multi_alias",
                    PhysicalMappingClass::Whole => "whole",
                    PhysicalMappingClass::Placed => "placed",
                    PhysicalMappingClass::Other => section.class(at),
                }
            };
            *w.classes.entry(class).or_default() += 1;
            let marked = mark_bit(marks, at) == Some(true);
            let forced = overlaps(&self.forced, at);
            let fresh = marked && !forced && before_mark == Some(false);
            w.va_marked += u64::from(fresh);
            w.va_ambiguous_mark += u64::from(marked && !forced && !fresh);
            w.va_forced += u64::from(forced);
            let route = self
                .roots
                .get(self.roots.partition_point(|root| root.end <= at))
                .filter(|root| root.start <= at && at < root.end);
            let no_cover = route.is_some_and(|root| root.covered_from.is_none_or(|from| at < from));
            let tile_zero = route.is_some_and(|root| at == root.start);
            if let Some(root) = route {
                let key = (root.key, at);
                if w.routes.len() < MAX_PAGES || w.routes.contains_key(&key) {
                    let flags = u8::from(fresh)
                        | (u8::from(fresh && no_cover) << 1)
                        | (u8::from(fresh && tile_zero) << 2);
                    *w.routes.entry(key).or_default() |= flags;
                } else {
                    w.window_truncated = true;
                }
            }
            let Some(id) = pre.identity else { continue };
            physical.insert(id);
            // Endpoint equality is weaker than a map-incarnation lease, and
            // a non-forced bitmap bit is exposure, not exact written bytes.
            let ordinary = matches!(
                pre.class,
                PhysicalMappingClass::Ordinary | PhysicalMappingClass::MultiAlias
            );
            let shader_mark = stable && pre.map_incarnation != 0 && fresh;
            if let Some(probe) = self.source_probe.as_ref().filter(|probe| probe.index == i) {
                let comparisons = &probe.comparison;
                tracing::info!(
                    section = id.section, page_index = id.index, stable,
                    fresh_shader_mark = shader_mark, compared_l0 = comparisons.compared,
                    skipped_l1 = comparisons.skipped_l1, different_tiles = comparisons.different_tiles,
                    differing_bytes = comparisons.differing_bytes,
                    legacy_aliases_differ = comparisons.legacy_aliases_differ,
                    "VPM pre-submit owner versus legacy L0 (full-page sample, not active view bounds)"
                );
            }
            if shader_mark && ordinary && route_census() {
                w.route_closure.observe(id, PhysicalPageAlias {
                    at,
                    map_incarnation: pre.map_incarnation,
                });
            }
            let read_hint = overlaps(&self.read_hints, at)
                || self
                    .read_owners
                    .as_ref()
                    .is_some_and(|owners| owners.contains(&id));
            let flags = u8::from(ordinary)
                | (u8::from(shader_mark) << 1)
                | (u8::from(stable && forced) << 2)
                | (u8::from(shader_mark && ordinary) << 3)
                | (u8::from(read_hint) << 4)
                | (u8::from(shader_mark && read_hint) << 5)
                | (u8::from(shader_mark && ordinary && no_cover) << 6)
                | (u8::from(shader_mark && ordinary && tile_zero) << 7);
            if w.physical.len() < MAX_PAGES || w.physical.contains_key(&id) {
                *w.physical.entry(id).or_default() |= flags;
                if shader_mark && ordinary
                    && self.first_owners.as_ref().is_some_and(|first| first.contains(&id))
                {
                    w.first_overlap.insert(id);
                }
            } else {
                w.window_truncated = true;
            }
        }
        w.physical_page_visits += physical.len() as u64;
        if w.started.elapsed() >= Duration::from_secs(5) {
            w.report();
            *guard = None;
        }
    }
}

static WINDOW: Mutex<Option<Window>> = Mutex::new(None);

struct Window {
    started: Instant,
    physical: HashMap<PhysicalPageIdentity, u8>,
    routes: HashMap<(usize, usize), u8>,
    route_closure: RouteClosure,
    classes: BTreeMap<&'static str, u64>,
    submissions: u64,
    opaque_host: u64,
    bindless: u64,
    writable_bindless: u64,
    first_uninspected: u64,
    first_scoped_submissions: u64,
    first_candidates: usize,
    first_overlap: HashSet<PhysicalPageIdentity>,
    read_hint_oversize: u64,
    mark_samples: u64,
    va_marked: u64,
    va_ambiguous_mark: u64,
    va_forced: u64,
    physical_page_visits: u64,
    declared_va_bytes: u64,
    endpoint_changed: u64,
    same_physical_changed: u64,
    oversize: u64,
    window_truncated: bool,
}

impl Window {
    fn new() -> Self {
        Self {
            started: Instant::now(),
            physical: Default::default(),
            routes: Default::default(),
            route_closure: RouteClosure::default(),
            classes: Default::default(),
            submissions: 0,
            opaque_host: 0,
            bindless: 0,
            writable_bindless: 0,
            first_uninspected: 0,
            first_scoped_submissions: 0,
            first_candidates: 0,
            first_overlap: Default::default(),
            read_hint_oversize: 0,
            mark_samples: 0,
            va_marked: 0,
            va_ambiguous_mark: 0,
            va_forced: 0,
            physical_page_visits: 0,
            declared_va_bytes: 0,
            endpoint_changed: 0,
            same_physical_changed: 0,
            oversize: 0,
            window_truncated: false,
        }
    }

    fn report(&self) {
        if route_census() {
            self.route_closure.report();
            tracing::info!(
                submissions = self.submissions, scoped = self.first_scoped_submissions,
                candidates = self.first_candidates, fresh_ordinary_overlap_bytes = self.first_overlap.len() * PAGE,
                "VPM FIRST refresh candidates (VA resolved at later pre-submit endpoint)"
            );
        }
        let bytes = |mask| {
            self.physical
                .values()
                .filter(|&&flags| flags & mask == mask)
                .count()
                * PAGE
        };
        let route_bytes = |mask| {
            self.routes
                .values()
                .filter(|&&flags| flags & mask == mask)
                .count()
                * PAGE
        };
        tracing::info!(
            seconds = self.started.elapsed().as_secs_f64(), submissions = self.submissions,
            opaque_host_submissions = self.opaque_host, bindless_submissions = self.bindless,
            writable_bindless_submissions = self.writable_bindless,
            first_uninspected_submissions = self.first_uninspected, read_hint_oversize = self.read_hint_oversize,
            mark_samples = self.mark_samples, va_fresh_mark_page_visits = self.va_marked,
            va_ambiguous_mark_page_visits = self.va_ambiguous_mark,
            va_forced_page_visits = self.va_forced, declared_va_byte_visits = self.declared_va_bytes,
            physical_page_visits = self.physical_page_visits, endpoint_changes = self.endpoint_changed,
            changed_same_physical = self.same_physical_changed,
            oversize = self.oversize, truncated = self.window_truncated,
            indexed_unique_bytes = bytes(0), ordinary_unique_bytes = bytes(1),
            fresh_mark_indexed_unique_bytes = bytes(2), fresh_mark_ordinary_unique_bytes = bytes(8),
            forced_indexed_unique_bytes = bytes(4), explicit_read_overlap_unique_bytes = bytes(16),
            marked_read_overlap_unique_bytes = bytes(32), mapping_va_page_visits = ?self.classes,
            declared_route_unique_bytes = route_bytes(0), fresh_mark_route_unique_bytes = route_bytes(1),
            fresh_mark_route_without_cover_unique_bytes = route_bytes(2), fresh_mark_route_tile_zero_unique_bytes = route_bytes(4),
            fresh_mark_ordinary_without_cover_unique_bytes = bytes(64), fresh_mark_ordinary_tile_zero_unique_bytes = bytes(128),
            "VPM sparse write coverage (64 KiB pages; no CPU demand or eligibility proof)"
        );
    }
}

#[derive(Default)]
struct RouteClosure {
    seen: HashSet<PhysicalPageIdentity>,
    sections: HashMap<u64, usize>,
    snapshots: usize,
    rejections: usize,
    truncated: bool,
    guest_aliases: usize,
    untiled_aliases: usize,
    root_tiles: usize,
    l1_tiles: usize,
    shifted_tiles: usize,
    multi_root: usize,
    multi_chunk: usize,
    all_tiled: usize,
    with_non_sparse_buffer: usize,
    with_cross_chunk_buffer: usize,
}

impl RouteClosure {
    fn observe(&mut self, id: PhysicalPageIdentity, anchor: PhysicalPageAlias) {
        const MAX_OWNERS: usize = 1024;
        if self.seen.contains(&id) {
            return;
        }
        if self.seen.len() == MAX_OWNERS {
            self.truncated = true;
            return;
        }
        self.seen.insert(id);
        let mut aliases = [PhysicalPageAlias::default(); 32];
        let mut after = [PhysicalPageAlias::default(); 32];
        let Some(sample) = snapshot_physical_page_aliases(anchor, id, &mut aliases) else {
            self.rejections += 1;
            return;
        };
        let routes = crate::shadow::physical_routes::count(
            aliases[..sample.count].iter().map(|a| a.at),
        );
        if snapshot_physical_page_aliases(anchor, id, &mut after) != Some(sample)
            || aliases[..sample.count] != after[..sample.count]
        {
            self.rejections += 1;
            return;
        }
        self.snapshots += 1;
        self.sections.insert(id.section, sample.section_bytes);
        self.guest_aliases += sample.count;
        self.untiled_aliases += routes.aliases_without_tile;
        self.root_tiles += routes.root_tiles;
        self.l1_tiles += routes.l1_tiles;
        self.shifted_tiles += routes.shifted_tiles;
        self.multi_root += usize::from(routes.distinct_roots > 1);
        self.multi_chunk += usize::from(routes.other_potential_root);
        self.with_non_sparse_buffer += usize::from(routes.non_sparse_buffer_overlap);
        self.with_cross_chunk_buffer += usize::from(routes.cross_chunk_buffer);
        if routes.aliases_without_tile == 0 {
            self.all_tiled += 1;
        }
    }

    fn report(&self) {
        tracing::info!(
            sampled = self.snapshots, rejected = self.rejections, truncated = self.truncated,
            sampled_physical_bytes = self.snapshots * PAGE,
            underlying_section_virtual_bytes = self.sections.values().sum::<usize>(),
            guest_aliases = self.guest_aliases, untiled_aliases = self.untiled_aliases,
            root_tiles = self.root_tiles, l1_tiles = self.l1_tiles, shifted_tiles = self.shifted_tiles,
            multi_root_owners = self.multi_root, multi_chunk_owners = self.multi_chunk,
            all_tiled_owners = self.all_tiled,
            non_sparse_buffer_overlap_owners = self.with_non_sparse_buffer,
            cross_chunk_buffer_owners = self.with_cross_chunk_buffer,
            "VPM physical alias route snapshots (not a GPU route lease)"
        );
    }
}

#[derive(Default)]
struct SectionQuery {
    start: usize,
    end: usize,
    kind: u32,
    state: u32,
}

impl SectionQuery {
    fn class(&mut self, at: usize) -> &'static str {
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_IMAGE, MEM_MAPPED, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, VirtualQuery,
        };
        if !(self.start..self.end).contains(&at) {
            // SAFETY: `out` is writable for the supplied size. VirtualQuery
            // inspects OS mappings without touching the guest bytes.
            unsafe {
                let mut out: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                if VirtualQuery(
                    at as *const _,
                    &mut out,
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                ) == 0
                {
                    return "query_failed";
                }
                self.start = out.BaseAddress as usize;
                self.end = self.start.saturating_add(out.RegionSize);
                self.state = out.State;
                self.kind = out.Type;
            }
        }
        if self.state != MEM_COMMIT {
            return "uncommitted";
        }
        match self.kind {
            MEM_PRIVATE => "post_query_private",
            MEM_MAPPED => "post_query_mapped_without_xmem_key",
            MEM_IMAGE => "post_query_image",
            _ => "unknown",
        }
    }
}
