use super::*;
use crate::backing::transport::{
    SparseBatch, SparsePlacement, SparseStaging, TileBinding, TileRun, alias_barrier,
};
use crate::host::{Host, HostList, transition};
use anyhow::{Context, Result, ensure};
use windows::Win32::Graphics::Direct3D12::*;

struct PendingMappings(bool);

impl Drop for PendingMappings {
    fn drop(&mut self) {
        if self.0 {
            // Do not release sparse heaps or views when the queue may still
            // have a reference. This fixture runs in its own process.
            std::process::abort();
        }
    }
}

fn read_routes(
    host: &Host,
    list: &HostList,
    staging: &SparseStaging,
    routes: &[(&Shadow, u32)],
) -> Result<()> {
    const COMMON: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COMMON;
    const SOURCE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_SOURCE;
    for (slot, &(route, tile)) in routes.iter().enumerate() {
        let resource = &route.buffer;
        // SAFETY: all views enter COMMON, and each probe lands in a distinct
        // slot. An intentionally unbound sparse coordinate reads zeros.
        unsafe {
            list.list.ResourceBarrier(&[
                alias_barrier(None, Some(resource)),
                transition(resource, COMMON, SOURCE),
            ]);
            staging.record_readback(
                &list.list,
                resource,
                u64::from(tile) * PAGE as u64,
                (slot * PAGE) as u64,
                PAGE as u64,
            )?;
            list.list
                .ResourceBarrier(&[transition(resource, SOURCE, COMMON)]);
        }
    }
    let before = host.completed_fence();
    list.close();
    host.execute(&[list]);
    if host.completed_fence() <= before {
        crate::host::fail(format_args!("physical route fixture did not retire"));
    }
    Ok(())
}

fn exercise() -> Result<()> {
    let host = host().context("D3D12 host required")?;
    // These are two guest VA aliases of a single slot inside the same sparse
    // root. The second VA is indexed but initially untiled.
    let root = Arc::new(sparse_buffer(CHUNK, 8 * PAGE as u64, None).context("reserved root")?);
    let sparse = root.sparse.as_ref().context("root sparse state")?;
    let va = |i: usize| root.start as usize + i * PAGE;
    let mut batch = SparseBatch::new(&host.device, host.queue(), SparsePlacement::Local, 1)?;
    let companion = sparse_buffer(2 * CHUNK, PAGE as u64, None).context("transfer companion")?;
    let expect = (0..PAGE).map(|i| (i % 251 + 1) as u8).collect::<Vec<_>>();
    let readback = SparseStaging::new(&host.device, 6)?;
    let first = host.new_list()?;
    let next = host.new_list()?;
    let mut pending = PendingMappings(true);
    root.tile(sparse, va(3)).context("first legacy tile")?;
    let early = root
        .sparse_on_element((va(3) + 4) as u64, 12)
        .context("first shifted view")?;
    ensure!(early.start == va(1) as u64);

    let run = [TileRun {
        resource_tile: 0,
        heap_tile: 0,
        tiles: 1,
    }];
    let routes = [TileBinding {
        buffer: &companion.buffer,
        runs: &run,
    }];
    {
        let _submit = host.lock_submitted_no_drain();
        let order = host.lock_queue_order();
        let tiles = sparse.tiles.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: fresh resources with no submitted users, ordered on DIRECT.
        // Bind the transfer view without touching the tested root. Only the
        // normal root mapping path below puts existing routes on DEFAULT.
        ensure!(unsafe { batch.map_many(order.queue(), &routes, &[]) }?);
        let bindings = sparse.physical_bindings.get_or_init(Default::default);
        bindings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .extend([3, 6].map(|at| {
                (
                    at,
                    Binding {
                        heap: batch.heap().clone(),
                        slot: 0,
                    },
                )
            }));
        let mapped = tiles
            .iter()
            .map(|(&at, &tile)| (at, tile))
            .collect::<Vec<_>>();
        map_root_tiles_ordered(&order, &root, sparse, &mapped);
    }
    // SAFETY: new staging; its content and all routes are retained through the wait.
    unsafe {
        batch.write_upload_slot(0, &expect)?;
        batch.record_prefix(&first.list, 1)?;
    }
    read_routes(
        host,
        &first,
        &readback,
        &[(&root, 3), (&early, 2), (&root, 6)],
    )?;
    pending.0 = false;
    let mut out = vec![0; PAGE];
    for slot in 0..3 {
        // SAFETY: above waits for all writes to complete.
        unsafe { readback.readback_into((slot * PAGE) as u64, &mut out)? };
        if slot < 2 {
            ensure!(out == expect, "existing route {slot} was not rebound");
        } else {
            ensure!(
                out.iter().all(|&b| b == 0),
                "physical alias activated a sparse hole"
            );
        }
    }

    pending.0 = true;
    root.tile(sparse, va(6))
        .context("late tile materialization")?;
    let late = root
        .sparse_on_element((va(6) + 8) as u64, 12)
        .context("late shifted view")?;
    ensure!(late.start == va(2) as u64);
    let routes = [
        (&*root, 3),
        (&*early, 2),
        (&*late, 1),
        (&*root, 6),
        (&*early, 5),
        (&*late, 4),
    ];
    read_routes(host, &next, &readback, &routes)?;
    pending.0 = false;
    for slot in 0..routes.len() {
        // SAFETY: above waits for all writes to complete.
        unsafe { readback.readback_into((slot * PAGE) as u64, &mut out)? };
        ensure!(
            out == expect,
            "late root/shifted route {slot} used a legacy slot"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires D3D12 sparse buffers on the pinned hardware stack"]
fn same_root_physical_binding_keeps_holes_and_reaches_late_views() {
    exercise().unwrap();
}
