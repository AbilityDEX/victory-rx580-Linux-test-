//! One-frame draw and dispatch breakdown (`VICTORY_DRAW_MAP=<file>`).
//!
//! Off by default with zero per-frame cost (a single relaxed atomic load on the
//! draw path, and zero work once the single frame has been written).
//!
//! When `VICTORY_DRAW_MAP=<path>` is set, the profiler arms on the first
//! present and waits for either:
//! - pressing **F9**, or
//! - creating `<path>.trigger` (deleted automatically when consumed).
//!
//! It then records the **next complete frame** (all draws, indirects, mesh
//! draws, and compute dispatches between two consecutive presents), writes the
//! top 40 groups sorted by call count to `<path>`, and stops permanently.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::D3D12_VIEWPORT;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;

use crate::object::This;
use crate::pipeline::host::HostPipeline;

const UNINIT: u8 = 0;
const OFF: u8 = 1;
const ARMED: u8 = 2;
const RECORDING: u8 = 3;
const DONE: u8 = 4;

static STATE: AtomicU8 = AtomicU8::new(UNINIT);
static OUTPUT_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static TRIGGER_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static F9_WAS_DOWN: AtomicBool = AtomicBool::new(false);
static RECORD_START_FRAME: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Eq, PartialEq, Hash)]
struct GroupKey {
    kind: &'static str,
    rt_set: String,
    depth_only: bool,
    viewport: (u32, u32),
    has_ps: bool,
    mesh_hash: String,
    pso: String,
    pix: String,
}

#[derive(Default, Clone, Copy)]
struct GroupStats {
    calls: u64,
    dispatches: u64,
    tris: u64,
    verts: u64,
    indirect_counted: u64,
}

#[derive(Default)]
struct Capture {
    groups: HashMap<GroupKey, GroupStats>,
    total_draws: u64,
    total_dispatches: u64,
    total_indirect_calls: u64,
}

static CAPTURE: Mutex<Option<Capture>> = Mutex::new(None);

fn init_once() -> u8 {
    let path = OUTPUT_PATH.get_or_init(|| {
        std::env::var_os("VICTORY_DRAW_MAP")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    });
    let Some(path) = path.as_ref() else {
        STATE.store(OFF, Ordering::Relaxed);
        return OFF;
    };
    let trigger = TRIGGER_PATH.get_or_init(|| {
        let mut s = path.as_os_str().to_os_string();
        s.push(".trigger");
        Some(PathBuf::from(s))
    });
    let trig_disp = trigger
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    tracing::info!(
        out = %path.display(),
        trigger = %trig_disp,
        "VICTORY_DRAW_MAP armed: press F9 or create trigger file to dump next complete frame"
    );
    // Clear any stale edge state on F9 before arming.
    let _ = f9_pressed();
    STATE.store(ARMED, Ordering::Release);
    ARMED
}

fn f9_pressed() -> bool {
    const VK_F9: i32 = 0x78;
    // SAFETY: Win32 GetAsyncKeyState is safe to query with a virtual key code.
    let raw = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(VK_F9) };
    let down = (raw as u16 & 0x8000) != 0;
    let was = F9_WAS_DOWN.swap(down, Ordering::Relaxed);
    let edge_bit = (raw as u16 & 0x0001) != 0;
    (down && !was) || edge_bit
}

fn trigger_fired() -> Option<&'static str> {
    if f9_pressed() {
        return Some("F9");
    }
    if let Some(Some(trig)) = TRIGGER_PATH.get()
        && trig.exists()
    {
        let _ = std::fs::remove_file(trig);
        return Some("trigger-file");
    }
    None
}

/// Fast-path check for the draw/dispatch hot paths (single relaxed load).
#[inline(always)]
pub(crate) fn is_recording() -> bool {
    STATE.load(Ordering::Relaxed) == RECORDING
}

/// Called once per presented frame from `queue::show_planes`.
pub(crate) fn on_present(frame: u64) {
    let st = match STATE.load(Ordering::Relaxed) {
        UNINIT => init_once(),
        other => other,
    };
    if st == OFF || st == DONE {
        return;
    }
    if st == ARMED {
        if let Some(how) = trigger_fired() {
            {
                let mut guard = CAPTURE.lock().unwrap_or_else(|e| e.into_inner());
                *guard = Some(Capture::default());
            }
            RECORD_START_FRAME.store(frame, Ordering::Relaxed);
            STATE.store(RECORDING, Ordering::Release);
            tracing::info!(frame, trigger = how, "VICTORY_DRAW_MAP recording next complete frame");
        }
        return;
    }
    if st == RECORDING {
        // Stop immediately so no further frames incur any overhead.
        STATE.store(DONE, Ordering::Release);
        let captured = {
            let mut guard = CAPTURE.lock().unwrap_or_else(|e| e.into_inner());
            guard.take()
        };
        if let (Some(cap), Some(Some(path))) = (captured, OUTPUT_PATH.get()) {
            let start = RECORD_START_FRAME.load(Ordering::Relaxed);
            write_report(path, start, frame, cap);
        }
    }
}

/// Records one draw, mesh draw, indirect execution, or compute dispatch during
/// the single captured frame. Callers gate on `is_recording()` first.
#[allow(clippy::too_many_arguments)]
pub(crate) fn record(
    kind: &'static str,
    targets: &[usize],
    depth: usize,
    depth_read_only: bool,
    viewports: &[D3D12_VIEWPORT],
    p: Option<&HostPipeline>,
    pipeline_raw: usize,
    dispatches: u64,
    tris: u64,
    verts: u64,
    indirect_counted: bool,
) {
    if !is_recording() {
        return;
    }
    let rt_set = describe_targets(targets, depth, depth_read_only);
    let depth_only = targets.is_empty() && depth != 0;
    let viewport = viewports
        .first()
        .map(|v| (v.Width as u32, v.Height as u32))
        .unwrap_or((0, 0));
    let (has_ps, mesh_hash, pso) = match p {
        Some(hp) => {
            let has_ps = hp.stages.iter().any(|s| s.shader.stage == "pixel");
            let mesh_hash = hp
                .mesh_emu
                .as_ref()
                .map(|e| e.cs_stage.shader.hash.clone())
                .or_else(|| {
                    hp.stages
                        .iter()
                        .find(|s| s.shader.stage == "mesh")
                        .map(|s| s.shader.hash.clone())
                })
                .unwrap_or_else(|| "-".to_owned());
            let mut stages = String::new();
            if let Some(emu) = &hp.mesh_emu {
                let _ = write!(stages, "ms:{}", emu.cs_stage.shader.hash);
            }
            for s in &hp.stages {
                if !stages.is_empty() {
                    stages.push(' ');
                }
                let tag = match s.shader.stage {
                    "vertex" => "vs",
                    "pixel" => "ps",
                    "mesh" => "ms",
                    "compute" => "cs",
                    other => other,
                };
                let _ = write!(stages, "{tag}:{}", s.shader.hash);
            }
            if stages.is_empty() {
                stages = format!("pso:{pipeline_raw:#x}");
            }
            let pso_id = hp.name.split_whitespace().next().unwrap_or("-");
            let pso = format!("{stages} [{pso_id}]");
            (has_ps, mesh_hash, pso)
        }
        None => (false, "-".to_owned(), format!("pso:{pipeline_raw:#x}")),
    };

    let key = GroupKey {
        kind,
        rt_set,
        depth_only,
        viewport,
        has_ps,
        mesh_hash,
        pso,
        pix: "-".to_owned(),
    };

    let mut guard = CAPTURE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(cap) = guard.as_mut() else {
        return;
    };
    if kind == "dispatch" || kind == "ind_disp" {
        cap.total_dispatches += 1;
    } else {
        cap.total_draws += 1;
    }
    if kind.starts_with("ind_") {
        cap.total_indirect_calls += 1;
    }
    let e = cap.groups.entry(key).or_default();
    e.calls += 1;
    e.dispatches += dispatches;
    e.tris += tris;
    e.verts += verts;
    if indirect_counted {
        e.indirect_counted += 1;
    }
}

fn describe_targets(targets: &[usize], depth: usize, depth_read_only: bool) -> String {
    let mut out = String::new();
    if targets.is_empty() {
        if depth != 0 {
            out.push_str("DEPTH_ONLY");
        } else {
            out.push_str("NO_RT");
        }
    } else {
        let _ = write!(out, "{}x[", targets.len());
        for (i, &r) in targets.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&describe_tex(r));
        }
        out.push(']');
    }
    if depth != 0 {
        let mode = if depth_read_only { "R" } else { "W" };
        let _ = write!(out, "+D({mode}):{}", describe_tex(depth));
    }
    out
}

fn describe_tex(resource: usize) -> String {
    let Some(tex) = crate::resource::host_resource(resource as This) else {
        return "null".to_owned();
    };
    // SAFETY: live ID3D12Resource returned by host_resource.
    let desc = unsafe { tex.GetDesc() };
    format!("{} {}x{}", fmt_short(desc.Format), desc.Width, desc.Height)
}

fn fmt_short(fmt: DXGI_FORMAT) -> &'static str {
    match fmt.0 {
        2 => "R32G32B32A32F",
        10 => "R16G16B16A16F",
        11 => "R16G16B16A16UN",
        16 => "R32G32F",
        24 => "R10G10B10A2UN",
        26 => "R11G11B10F",
        28 => "R8G8B8A8UN",
        29 => "R8G8B8A8_SRGB",
        30 => "R8G8B8A8UI",
        34 => "R16G16F",
        35 => "R16G16UN",
        40 => "D32F",
        41 => "R32F",
        42 => "R32UI",
        45 => "D24S8",
        49 => "R8G8UN",
        54 => "R16F",
        55 => "D16UN",
        56 => "R16UN",
        61 => "R8UN",
        62 => "R8UI",
        87 => "B8G8R8A8UN",
        91 => "B8G8R8A8_SRGB",
        20 => "D32S8",
        39 => "R32T",
        19 => "R32G8X24T",
        _ => "FMT?",
    }
}

fn write_report(path: &PathBuf, start_frame: u64, end_frame: u64, cap: Capture) {
    let mut rows: Vec<(GroupKey, GroupStats)> = cap.groups.into_iter().collect();
    rows.sort_by(|a, b| {
        b.1.calls
            .cmp(&a.1.calls)
            .then_with(|| b.1.dispatches.cmp(&a.1.dispatches))
            .then_with(|| b.1.tris.cmp(&a.1.tris))
    });
    let unique = rows.len();
    let mut text = String::with_capacity(8192);
    let _ = writeln!(
        text,
        "# VICTORY_DRAW_MAP one-frame breakdown (frames {start_frame} -> {end_frame})"
    );
    let _ = writeln!(
        text,
        "# total_draws={} total_dispatches={} total_indirect_calls={} unique_groups={} showing_top={}",
        cap.total_draws,
        cap.total_dispatches,
        cap.total_indirect_calls,
        unique,
        unique.min(40),
    );
    let _ = writeln!(
        text,
        "rank | calls | dispatches | approx_tris | approx_verts | cnt_ind | kind           | donly | ps | viewport   | mesh_hash        | pix | rt_set | pso"
    );
    let _ = writeln!(
        text,
        "-----+-------+------------+-------------+--------------+---------+----------------+-------+----+------------+------------------+-----+--------+----"
    );
    for (idx, (k, s)) in rows.iter().take(40).enumerate() {
        let vp = format!("{}x{}", k.viewport.0, k.viewport.1);
        let _ = writeln!(
            text,
            "{:>4} | {:>5} | {:>10} | {:>11} | {:>12} | {:>7} | {:<14} | {:<5} | {:<2} | {:<10} | {:<16} | {:<3} | {} | {}",
            idx + 1,
            s.calls,
            s.dispatches,
            s.tris,
            s.verts,
            s.indirect_counted,
            k.kind,
            if k.depth_only { "Y" } else { "N" },
            if k.has_ps { "Y" } else { "N" },
            vp,
            k.mesh_hash,
            k.pix,
            k.rt_set,
            k.pso,
        );
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::write(path, text) {
        Ok(()) => tracing::info!(
            out = %path.display(),
            start_frame,
            end_frame,
            draws = cap.total_draws,
            dispatches = cap.total_dispatches,
            unique_groups = unique,
            "VICTORY_DRAW_MAP wrote one-frame breakdown (stopped)"
        ),
        Err(e) => tracing::warn!(
            out = %path.display(),
            error = %e,
            "VICTORY_DRAW_MAP failed to write breakdown"
        ),
    }
}
