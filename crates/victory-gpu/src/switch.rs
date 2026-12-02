//! The `VICTORY_*` on/off switches (`VICTORY_D3D12_DEBUG=1` and its siblings)
//! and live `@<name>=0|1` overrides parsed from `VICTORY_SKIP_FILE` (`skip.txt`).

use std::ffi::OsStr;
#[cfg(windows)]
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed};

/// Whether a switch's value turns it on: it is set, and is not `0`.
///
/// A switch used to be on whenever its variable existed, so `VICTORY_D3D12_WARP=0` (typed to switch it off, or left
/// over from comparing two runs) still selected the software adapter. Any other value keeps the old meaning.
fn value_is_on(value: Option<&OsStr>) -> bool {
    value.is_some_and(|v| v != "0")
}

/// Whether the environment variable `name` switches something on.
pub(crate) fn on(name: &str) -> bool {
    value_is_on(std::env::var_os(name).as_deref())
}

/// Live-togglable boolean switches readable at runtime from `@<key>=0|1` lines
/// in `%LOCALAPPDATA%\victory-rx580\skip.txt` (`VICTORY_SKIP_FILE`), falling
/// back to their `VICTORY_<ENV>` environment variable (default OFF).
///
/// Encoding in `LIVE_FLAGS`: `0` = unset in skip.txt (use env default OFF),
/// `1` = forced OFF (`@key=0`), `2` = forced ON (`@key=1`).
#[cfg(windows)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub(crate) enum LiveFlag {
    PageMapAside = 0,
    TakeUnlocked = 1,
    PortGuard = 2,
    WideWake = 3,
    PlaceApart = 4,
    PlaceLane = 5,
    IndirectBatch8 = 6,
    MeshPacked = 7,
    PreciseBarriers = 8,
    PlacedMirror = 9,
    PlacedTitle = 10,
    RefreshBatch = 11,
    WatchWords = 12,
    HelperPriority = 13,
    ClampPool = 14,
    PoolTight = 15,
    // Task 11 follow-up + Task 14 switches:
    PreludeOfflineBatch = 16,
    StateCache = 17,
    PortAllHeaps = 18,
    SimdCopyBack = 19,
    SubmitCoalesce = 20,
    PortJournal = 21,
    AskNoReset = 22,
    AskSpread = 23,
    // Task 15 (Project-Echidna / Kachow) switches:
    GuardBatch = 24,
    HeapPassLite = 25,
    LazyLists = 26,
    // Task 14 Round 2 switches:
    KeepDedup = 27,
    ShadowMru = 28,
    EmuArena = 29,
    DescCopyBatch = 30,
    ParallelGather = 31,
    // Task 14 Round 3 switches (recording CPU crusher):
    ResetReuse = 32,
    TargetsFast = 33,
    ThinLockBatch = 34,
    TableFastHash = 35,
    // Task 17 (newest forks mine: ReVIctory, Hydra, Dark-Victory, Neo):
    LockfreePools = 36,
    ShadowFastLocks = 37,
    ViewsFastKey = 38,
    PsoFastWait = 39,
    DropNoopRefresh = 40,
    DepthTwinUav = 41,
    // Task 18 (structural recording wins):
    CbvDedup = 42,
    MeshMultiEi = 43,
    // Task 19 (State::tables structural wins):
    FrameViewCache = 44,
    TableContentDedup = 45,
}

#[cfg(windows)]
const LIVE_COUNT: usize = 46;

#[cfg(windows)]
const LIVE_KEYS: [(&str, LiveFlag); LIVE_COUNT] = [
    ("page_map_aside", LiveFlag::PageMapAside),
    ("take_unlocked", LiveFlag::TakeUnlocked),
    ("port_guard", LiveFlag::PortGuard),
    ("wide_wake", LiveFlag::WideWake),
    ("place_apart", LiveFlag::PlaceApart),
    ("place_lane", LiveFlag::PlaceLane),
    ("indirect_batch8", LiveFlag::IndirectBatch8),
    ("mesh_packed", LiveFlag::MeshPacked),
    ("precise_barriers", LiveFlag::PreciseBarriers),
    ("placed_mirror", LiveFlag::PlacedMirror),
    ("placed_title", LiveFlag::PlacedTitle),
    ("refresh_batch", LiveFlag::RefreshBatch),
    ("watch_words", LiveFlag::WatchWords),
    ("helper_priority", LiveFlag::HelperPriority),
    ("clamp_pool", LiveFlag::ClampPool),
    ("pool_tight", LiveFlag::PoolTight),
    ("prelude_offline_batch", LiveFlag::PreludeOfflineBatch),
    ("state_cache", LiveFlag::StateCache),
    ("port_all_heaps", LiveFlag::PortAllHeaps),
    ("simd_copy_back", LiveFlag::SimdCopyBack),
    ("submit_coalesce", LiveFlag::SubmitCoalesce),
    ("port_journal", LiveFlag::PortJournal),
    ("ask_noreset", LiveFlag::AskNoReset),
    ("ask_spread", LiveFlag::AskSpread),
    ("guard_batch", LiveFlag::GuardBatch),
    ("heap_pass_lite", LiveFlag::HeapPassLite),
    ("lazy_lists", LiveFlag::LazyLists),
    ("keep_dedup", LiveFlag::KeepDedup),
    ("shadow_mru", LiveFlag::ShadowMru),
    ("emu_arena", LiveFlag::EmuArena),
    ("desc_copy_batch", LiveFlag::DescCopyBatch),
    ("parallel_gather", LiveFlag::ParallelGather),
    ("reset_reuse", LiveFlag::ResetReuse),
    ("targets_fast", LiveFlag::TargetsFast),
    ("thin_lock_batch", LiveFlag::ThinLockBatch),
    ("table_fast_hash", LiveFlag::TableFastHash),
    ("lockfree_pools", LiveFlag::LockfreePools),
    ("shadow_fast_locks", LiveFlag::ShadowFastLocks),
    ("views_fast_key", LiveFlag::ViewsFastKey),
    ("pso_fast_wait", LiveFlag::PsoFastWait),
    ("drop_noop_refresh", LiveFlag::DropNoopRefresh),
    ("depth_twin_uav", LiveFlag::DepthTwinUav),
    ("cbv_dedup", LiveFlag::CbvDedup),
    ("mesh_multi_ei", LiveFlag::MeshMultiEi),
    ("frame_view_cache", LiveFlag::FrameViewCache),
    ("table_content_dedup", LiveFlag::TableContentDedup),
];

#[cfg(windows)]
static LIVE_FLAGS: [AtomicU8; LIVE_COUNT] = [const { AtomicU8::new(0) }; LIVE_COUNT];

/// Live integer override for `VICTORY_LATE_WAIT_LISTS` (`@late_wait_lists=<N>`
/// in `skip.txt`; `0` = unset, fall back to env/default 256).
#[cfg(windows)]
static LIVE_LATE_WAIT_LISTS: AtomicUsize = AtomicUsize::new(0);

/// Parses `@<key>=0|1` (and `@late_wait_lists=<N>`) lines from `VICTORY_SKIP_FILE` (`skip.txt`).
#[cfg(windows)]
pub(crate) fn read_live(text: &str) {
    let mut vals = [0u8; LIVE_COUNT];
    let mut late_lists = 0usize;
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix('@') else { continue };
        let Some((k, v)) = rest.split_once('=') else { continue };
        let k = k.trim();
        let v = v.trim();
        if k.eq_ignore_ascii_case("late_wait_lists") {
            if let Ok(n) = v.parse::<usize>()
                && n > 0
            {
                late_lists = n.clamp(1, 4096);
            }
            continue;
        }
        let parsed = match v {
            "1" | "on" | "true" => 2u8,
            "0" | "off" | "false" => 1u8,
            _ => continue,
        };
        for &(key, flag) in &LIVE_KEYS {
            if k.eq_ignore_ascii_case(key) {
                vals[flag as usize] = parsed;
                break;
            }
        }
    }
    for (slot, val) in LIVE_FLAGS.iter().zip(vals) {
        slot.store(val, Relaxed);
    }
    LIVE_LATE_WAIT_LISTS.store(late_lists, Relaxed);
}

/// Live `@late_wait_lists=<N>` override if set (> 0), else `None`.
#[cfg(windows)]
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn live_late_wait_lists() -> Option<usize> {
    let n = LIVE_LATE_WAIT_LISTS.load(Relaxed);
    (n > 0).then_some(n)
}

/// Fast-path live switch check (default OFF). If `@<key>` is set in `skip.txt`,
/// that value wins immediately; otherwise returns `env_default`.
#[cfg(windows)]
#[allow(dead_code)]
#[inline(always)]
pub(crate) fn live_or(flag: LiveFlag, env_default: bool) -> bool {
    match LIVE_FLAGS[flag as usize].load(Relaxed) {
        2 => true,
        1 => false,
        _ => env_default,
    }
}

/// Live-overridable default-OFF switch: checks `@<key>` in `skip.txt` first,
/// then cached `VICTORY_<ENV>` env var (default OFF).
#[cfg(windows)]
#[macro_export]
#[doc(hidden)]
macro_rules! live_off {
    ($flag:expr, $env:literal) => {{
        static ENV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let env_on = *ENV.get_or_init(|| $crate::switch::on($env));
        $crate::switch::live_or($flag, env_on)
    }};
}

/// A switch that is on unless its variable is `0`, read once; with
/// `VICTORY_AB` naming it (diagnostics builds, `crate::ab`), on and off while
/// the title runs.
#[cfg(windows)]
#[macro_export]
#[doc(hidden)]
macro_rules! toggled {
    ($name:literal) => {{
        #[cfg(feature = "diagnostics")]
        {
            static BIT: std::sync::OnceLock<Result<bool, u32>> = std::sync::OnceLock::new();
            match BIT.get_or_init(|| match $crate::ab::bit($name) {
                Some(bit) => Err(bit),
                None => Ok(std::env::var_os($name).is_none_or(|v| v != "0")),
            }) {
                Ok(on) => *on,
                Err(bit) => $crate::ab::on(*bit),
            }
        }
        #[cfg(not(feature = "diagnostics"))]
        {
            static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            *ON.get_or_init(|| std::env::var_os($name).is_none_or(|v| v != "0"))
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::value_is_on;
    use std::ffi::OsStr;

    #[test]
    fn unset_is_off() {
        assert!(!value_is_on(None));
    }

    #[test]
    fn zero_is_off() {
        assert!(!value_is_on(Some(OsStr::new("0"))));
    }

    #[test]
    fn one_is_on() {
        assert!(value_is_on(Some(OsStr::new("1"))));
    }

    #[test]
    fn other_values_keep_their_old_meaning() {
        // Documented as `=1`; anything else that was on before stays on: only `0` is new.
        for value in ["", "true", "yes", "2", "00", " 0", "0 "] {
            assert!(value_is_on(Some(OsStr::new(value))), "{value:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn live_flags_parse_and_override() {
        super::read_live(
            "@watch_words=1\n@placed_mirror=0\n@lockfree_pools=1\n@shadow_fast_locks=1\n@views_fast_key=1\n@pso_fast_wait=1\n@drop_noop_refresh=1\n@depth_twin_uav=1\n",
        );
        assert!(super::live_or(super::LiveFlag::WatchWords, false));
        assert!(!super::live_or(super::LiveFlag::PlacedMirror, true));
        assert!(!super::live_or(super::LiveFlag::TakeUnlocked, false));
        assert!(super::live_or(super::LiveFlag::LockfreePools, false));
        assert!(super::live_or(super::LiveFlag::ShadowFastLocks, false));
        assert!(super::live_or(super::LiveFlag::ViewsFastKey, false));
        assert!(super::live_or(super::LiveFlag::PsoFastWait, false));
        assert!(super::live_or(super::LiveFlag::DropNoopRefresh, false));
        assert!(super::live_or(super::LiveFlag::DepthTwinUav, false));
        super::read_live("");
        assert!(!super::live_or(super::LiveFlag::WatchWords, false));
        assert!(!super::live_or(super::LiveFlag::LockfreePools, false));
        assert!(!super::live_or(super::LiveFlag::PsoFastWait, false));
    }
}
