//! Sample the merged synchronous title envelope on the existing DIRECT queue.
//! Separate Execute calls order the markers around the intact merged batch;
//! the timestamp difference is queue elapsed time, including bubbles.
//! The prior COPY queue dependency, query resolve and final fence signal are
//! outside the GPU bracket, as are CPU preparation and post-fence copy-back.

use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use super::Host;

const SAMPLE_EVERY: u32 = 37;

pub(super) struct Clock {
    prefix: [Option<ID3D12CommandList>; 1],
    suffix: [Option<ID3D12CommandList>; 1],
    _allocator: ID3D12CommandAllocator,
    _queries: ID3D12QueryHeap,
    _readback: ID3D12Resource,
    ticks: *const u8,
    frequency: u64,
    until_sample: u32,
    last_end: u64,
}

// SAFETY: the pointer refers to the readback resource's persistent mapping.
// It is only read under `Host::submitted` after the exact completion fence.
unsafe impl Send for Clock {}

impl Clock {
    pub(super) fn enabled(host: &Host) -> Option<Mutex<Self>> {
        if !std::env::var_os("VICTORY_SUBMISSION_CLOCK").is_some_and(|v| v == "1") {
            return None;
        }
        match Self::new(host) {
            Ok(clock) => {
                tracing::info!(
                    frequency_hz = clock.frequency,
                    sample_every = SAMPLE_EVERY,
                    mode = "merged synchronous title, single flight, non-relay",
                    "DIRECT submission clock enabled"
                );
                Some(Mutex::new(clock))
            }
            Err(error) => {
                tracing::warn!(%error, "DIRECT submission clock unavailable");
                None
            }
        }
    }

    fn new(host: &Host) -> windows::core::Result<Self> {
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let unavailable = || windows::core::Error::from_hresult(E_FAIL);
        // SAFETY: the objects belong to this device; record one list at a time
        // on the private allocator and keep it alive for both immutable lists.
        unsafe {
            let frequency = host.queue.GetTimestampFrequency()?;
            if frequency == 0 {
                return Err(unavailable());
            }
            let mut queries: Option<ID3D12QueryHeap> = None;
            host.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC {
                    Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                    Count: 2,
                    NodeMask: 0,
                },
                &mut queries,
            )?;
            let queries = queries.ok_or_else(unavailable)?;
            let (readback, ticks) = host.readback_buffer(16).ok_or_else(unavailable)?;
            if ticks.is_null() {
                return Err(unavailable());
            }
            let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(kind)?;
            let prefix: ID3D12GraphicsCommandList =
                host.device.CreateCommandList(0, kind, &allocator, None)?;
            prefix.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            prefix.Close()?;
            let suffix: ID3D12GraphicsCommandList =
                host.device.CreateCommandList(0, kind, &allocator, None)?;
            suffix.EndQuery(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 1);
            suffix.ResolveQueryData(&queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 2, &readback, 0);
            suffix.Close()?;
            Ok(Self {
                prefix: [Some(prefix.cast()?)],
                suffix: [Some(suffix.cast()?)],
                _allocator: allocator,
                _queries: queries,
                _readback: readback,
                ticks,
                frequency,
                until_sample: SAMPLE_EVERY,
                last_end: 0,
            })
        }
    }

    /// Called under `Host::submitted`, with no previous sample in flight.
    pub(super) fn start<'a>(
        clock: &'a Mutex<Self>,
        queue: &ID3D12CommandQueue,
    ) -> Option<Sample<'a>> {
        let mut clock = clock.lock().unwrap_or_else(|e| e.into_inner());
        clock.until_sample -= 1;
        if clock.until_sample != 0 {
            return None;
        }
        clock.until_sample = SAMPLE_EVERY;
        let frame = crate::queue::presented();
        let started = Instant::now();
        // SAFETY: closed DIRECT list; the previous exact fence completed.
        unsafe { queue.ExecuteCommandLists(&clock.prefix) };
        Some(Sample {
            clock,
            frame,
            started,
            prefix_enqueued: Instant::now(),
        })
    }
}

pub(super) struct Sample<'a> {
    clock: MutexGuard<'a, Clock>,
    frame: u64,
    started: Instant,
    prefix_enqueued: Instant,
}

impl Sample<'_> {
    pub(super) fn enqueue_suffix(&self, queue: &ID3D12CommandQueue) {
        // SAFETY: closed DIRECT suffix on this queue, after the original batch.
        unsafe { queue.ExecuteCommandLists(&self.clock.suffix) };
    }

    /// Signal and wait on the original synchronous fence, once.
    /// The caller still owns `Host::submitted` and its completion event.
    pub(super) fn finish(
        mut self,
        host: &Host,
        fence: u64,
        prepared: Instant,
        merged_enqueued: Instant,
        suffix_enqueued: Instant,
    ) -> Observation {
        let signal_started = Instant::now();
        // SAFETY: the fence belongs to this queue, with the original value.
        let signalled = unsafe { host.queue.Signal(&host.fence, fence) };
        let wait_started = Instant::now();
        host.require_submission_completion(fence, signalled);
        let completed = Instant::now();

        // SAFETY: the exact fence covers the 16-byte resolve. The mapping lives with _readback
        // and no subsequent sample can enqueue while `submitted` is held.
        let [begin_tick, end_tick] =
            unsafe { self.clock.ticks.cast::<[u64; 2]>().read_unaligned() };
        let valid = begin_tick != 0 && begin_tick >= self.clock.last_end && end_tick > begin_tick;
        if valid {
            self.clock.last_end = end_tick;
        }
        let us = |from: Instant, to: Instant| (to - from).as_micros() as u64;
        Observation {
            fence,
            frame: self.frame,
            begin_tick,
            end_tick,
            frequency: self.clock.frequency,
            valid,
            before_prefix_us: us(prepared, self.started),
            prefix_enqueue_us: us(self.started, self.prefix_enqueued),
            merged_enqueue_us: us(self.prefix_enqueued, merged_enqueued),
            suffix_enqueue_us: us(merged_enqueued, suffix_enqueued),
            before_signal_us: us(suffix_enqueued, signal_started),
            signal_us: us(signal_started, wait_started),
            fence_wait_us: us(wait_started, completed),
            prepared_to_fence_us: us(prepared, completed),
        }
    }
}

pub(super) struct Observation {
    fence: u64,
    frame: u64,
    begin_tick: u64,
    end_tick: u64,
    frequency: u64,
    valid: bool,
    before_prefix_us: u64,
    prefix_enqueue_us: u64,
    merged_enqueue_us: u64,
    suffix_enqueue_us: u64,
    before_signal_us: u64,
    signal_us: u64,
    fence_wait_us: u64,
    prepared_to_fence_us: u64,
}

impl Observation {
    pub(super) fn log(
        self,
        submission: u64,
        title_lists: usize,
        merged_lists: usize,
        host_bucket: std::time::Duration,
    ) {
        if !self.valid {
            tracing::warn!(
                submission,
                fence = self.fence,
                begin_tick = self.begin_tick,
                end_tick = self.end_tick,
                frequency_hz = self.frequency,
                "invalid DIRECT submission clock sample"
            );
            return;
        }
        let queue_ticks = self.end_tick - self.begin_tick;
        tracing::info!(
            submission,
            frame = self.frame,
            title_lists,
            merged_lists,
            fence = self.fence,
            begin_tick = self.begin_tick,
            end_tick = self.end_tick,
            frequency_hz = self.frequency,
            queue_ticks,
            queue_ms = queue_ticks as f64 * 1000.0 / self.frequency as f64,
            before_prefix_us = self.before_prefix_us,
            prefix_enqueue_us = self.prefix_enqueue_us,
            merged_enqueue_us = self.merged_enqueue_us,
            suffix_enqueue_us = self.suffix_enqueue_us,
            before_signal_us = self.before_signal_us,
            signal_us = self.signal_us,
            fence_wait_us = self.fence_wait_us,
            prepared_to_fence_us = self.prepared_to_fence_us,
            host_bucket_us = host_bucket.as_micros() as u64,
            "DIRECT submission clock sample"
        );
    }
}
