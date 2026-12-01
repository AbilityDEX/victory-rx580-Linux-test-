//! Cheap per-frame breakdown of CPU "preparing" and recording time
//! (`VICTORY_PREP_PARTS=1`, default off).
//!
//! Uses `QueryPerformanceCounter` and thread-local accumulators flushed at
//! coarse boundaries (submission end, thin-list chunk end, present, heap sync)
//! to avoid per-call cross-thread atomic contention and per-call logging.
//! Emits one log line per second at the frame-rate cadence.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};

/// Breakdown buckets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub(crate) enum Part {
    // Recording (CPU time across recording / thin-list worker threads).
    RecState = 0,
    RecDrawIndexed = 1,
    RecDispatch = 2,
    RecIndirect = 3,
    RecMeshFallback = 4,

    // Submission / preparing (submit + sender thread).
    HeapSync = 5,
    Watch = 6,
    Copies = 7,
    TexUpload = 8,
    SweepOther = 9,

    // Waits.
    WaitFence = 10,
    WaitHeap = 11,
    WaitPresent = 12,

    // Direct3D12 ExecuteCommandLists + Signal.
    ExecuteCommandLists = 13,
}

const COUNT: usize = 14;

static TOTALS: [AtomicU64; COUNT] = [const { AtomicU64::new(0) }; COUNT];
/// Recording chunk wall-time QPC ticks and OS CPU 100-ns ticks (to split `rec` into `cpu` vs `wait`).
static REC_WALL_TICKS: AtomicU64 = AtomicU64::new(0);
static REC_CPU_100NS: AtomicU64 = AtomicU64::new(0);

/// Current thread OS CPU time (`kernel + user`, 100-ns units), or `0` when `VICTORY_PREP_PARTS` is OFF.
#[inline(always)]
pub(crate) fn thread_cpu_start() -> u64 {
    if !on() {
        return 0;
    }
    thread_cpu_now()
}

#[inline(always)]
fn thread_cpu_now() -> u64 {
    let mut c = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let mut e = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let mut k = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let mut u = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    // SAFETY: plain current-thread CPU time query.
    if unsafe { GetThreadTimes(GetCurrentThread(), &mut c, &mut e, &mut k, &mut u) } == 0 {
        return 0;
    }
    let kt = (u64::from(k.dwHighDateTime) << 32) | u64::from(k.dwLowDateTime);
    let ut = (u64::from(u.dwHighDateTime) << 32) | u64::from(u.dwLowDateTime);
    kt.wrapping_add(ut)
}

/// Records a thin-list recording chunk's wall QPC ticks and OS thread CPU 100-ns delta.
#[inline(always)]
pub(crate) fn add_rec_cpu_wall(wall_ticks: u64, cpu_since_100ns: u64) {
    if wall_ticks != 0 {
        REC_WALL_TICKS.fetch_add(wall_ticks, Relaxed);
    }
    if cpu_since_100ns != 0 {
        let dt = thread_cpu_now().saturating_sub(cpu_since_100ns);
        if dt != 0 {
            REC_CPU_100NS.fetch_add(dt, Relaxed);
        }
    }
}

thread_local! {
    static LOCAL: Cell<[u64; COUNT]> = const { Cell::new([0; COUNT]) };
    static REC_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Whether `VICTORY_PREP_PARTS=1` is enabled (env var, default off).
#[inline(always)]
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PREP_PARTS"))
}

#[inline(always)]
fn freq() -> f64 {
    static FREQ: OnceLock<f64> = OnceLock::new();
    *FREQ.get_or_init(|| {
        let mut f = 0i64;
        // SAFETY: plain QPC frequency query.
        unsafe { QueryPerformanceFrequency(&mut f) };
        (f.max(1)) as f64
    })
}

/// Current QPC ticks, or `0` when disabled.
#[inline(always)]
pub(crate) fn start() -> u64 {
    if !on() {
        return 0;
    }
    qpc()
}

#[inline(always)]
fn qpc() -> u64 {
    let mut t = 0i64;
    // SAFETY: plain QPC query.
    unsafe { QueryPerformanceCounter(&mut t) };
    t as u64
}

/// Adds elapsed QPC ticks since `since` into the thread-local bucket `part`.
#[inline(always)]
pub(crate) fn stop(part: Part, since: u64) {
    if since == 0 {
        return;
    }
    let dt = qpc().saturating_sub(since);
    add_ticks(part, dt);
}

/// Adds raw QPC ticks into the thread-local bucket `part`.
#[inline(always)]
pub(crate) fn add_ticks(part: Part, ticks: u64) {
    if ticks == 0 {
        return;
    }
    LOCAL.with(|cell| {
        let mut arr = cell.get();
        arr[part as usize] = arr[part as usize].wrapping_add(ticks);
        cell.set(arr);
    });
}

/// Returns the current thread-local tick sum of the draw/dispatch/indirect/mesh
/// recording buckets so `RecState` can subtract nested draw time without
/// double-counting.
#[inline(always)]
pub(crate) fn rec_sub_ticks() -> u64 {
    if !on() {
        return 0;
    }
    LOCAL.with(|cell| {
        let arr = cell.get();
        arr[Part::RecDrawIndexed as usize]
            .wrapping_add(arr[Part::RecDispatch as usize])
            .wrapping_add(arr[Part::RecIndirect as usize])
            .wrapping_add(arr[Part::RecMeshFallback as usize])
    })
}

/// Flushes this thread's accumulated ticks into the global counters.
#[inline]
pub(crate) fn flush_local() {
    if !on() {
        return;
    }
    LOCAL.with(|cell| {
        let arr = cell.replace([0; COUNT]);
        for (i, &ticks) in arr.iter().enumerate() {
            if ticks != 0 {
                TOTALS[i].fetch_add(ticks, Relaxed);
            }
        }
    });
}

/// RAII scope guard for a single bucket (flushes into thread-local on drop).
pub(crate) struct Scope {
    part: Part,
    since: u64,
    rec: bool,
    flush: bool,
}

impl Scope {
    /// Scope that also flushes this thread's local counters on drop (useful
    /// on background worker threads like heap-sync or texture refresh).
    #[inline(always)]
    pub(crate) fn flushed(part: Part) -> Self {
        Self { part, since: start(), rec: false, flush: true }
    }

    /// Outermost-only recording scope (prevents double-counting when e.g.
    /// `execute_indirect` or `dispatch_emulated_mesh` calls `flush_emu_batch`).
    #[inline(always)]
    pub(crate) fn rec(part: Part) -> Self {
        if !on() {
            return Self { part, since: 0, rec: false, flush: false };
        }
        let depth = REC_DEPTH.with(|d| {
            let cur = d.get();
            d.set(cur + 1);
            cur
        });
        Self { part, since: if depth == 0 { qpc() } else { 0 }, rec: true, flush: false }
    }
}

impl Drop for Scope {
    #[inline(always)]
    fn drop(&mut self) {
        if self.rec {
            REC_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        }
        stop(self.part, self.since);
        if self.flush && self.since != 0 {
            flush_local();
        }
    }
}

/// Emits one per-frame breakdown line at the frame-rate cadence (1 line/sec).
pub(crate) fn line(frames: f64) {
    if !on() || frames <= 0.0 {
        return;
    }
    let scale = 1000.0 / (freq() * frames);
    let ms = |p: Part| TOTALS[p as usize].swap(0, Relaxed) as f64 * scale;

    let rec_state = ms(Part::RecState);
    let rec_draw = ms(Part::RecDrawIndexed);
    let rec_disp = ms(Part::RecDispatch);
    let rec_ind = ms(Part::RecIndirect);
    let rec_mesh = ms(Part::RecMeshFallback);
    let rec_total = rec_state + rec_draw + rec_disp + rec_ind + rec_mesh;
    let rec_wall = REC_WALL_TICKS.swap(0, Relaxed) as f64 * scale;
    let rec_cpu = REC_CPU_100NS.swap(0, Relaxed) as f64 / (10_000.0 * frames);
    let rec_wait = (rec_wall - rec_cpu).max(0.0);

    let heap_sync = ms(Part::HeapSync);
    let watch = ms(Part::Watch);
    let copies = ms(Part::Copies);
    let tex_up = ms(Part::TexUpload);
    let sweep = ms(Part::SweepOther);

    let wait_fence = ms(Part::WaitFence);
    let wait_heap = ms(Part::WaitHeap);
    let wait_present = ms(Part::WaitPresent);
    let ecl = ms(Part::ExecuteCommandLists);

    tracing::info!(
        "prep parts per frame (VICTORY_PREP_PARTS=1): \
         rec {rec_total:.1} ms (cpu {rec_cpu:.1}, wait {rec_wait:.1} | state {rec_state:.1}, drawIdx {rec_draw:.1}, disp {rec_disp:.1}, ind {rec_ind:.1}, meshEmu {rec_mesh:.1}) | \
         prep: watch {watch:.1}, copies {copies:.1}, texUp {tex_up:.1}, heapSync {heap_sync:.1}, sweep {sweep:.1} | \
         waits: fence {wait_fence:.1}, heap {wait_heap:.1}, present {wait_present:.1} | \
         ecl {ecl:.1}"
    );
}
