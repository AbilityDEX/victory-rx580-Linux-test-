//! Dual-GPU Intel iGPU Frame Generation (`VICTORY_IGPU_FG=2|3`).
//!
//! Renders 100% of the game on the primary GPU (e.g. AMD RX 580), asynchronously
//! reads back only the finished SDR swap-chain surface (typically 720p = 3.5 MiB)
//! through a 3-slot ring without blocking the primary GPU, and runs coarse-to-fine
//! optical-flow motion estimation + HUD-masked bidirectional frame interpolation
//! and swap-chain presentation on a secondary GPU (preferring Intel UHD iGPU).
//!
//! When `VICTORY_IGPU_FG` is unset/`0`, or if no secondary GPU supports the format,
//! initialization returns `Err` and the presenter falls back seamlessly to direct
//! primary-GPU presentation.

use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, HWND, LUID, RECT};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
use windows::core::{Interface, PCSTR, s};

use crate::host::{Host, transition};

const BUFFERS: u32 = 2;
const READBACK_SLOTS: usize = 3;
const FLOW_DIV: u32 = 4;

static ACTIVE_MULTIPLIER: AtomicU32 = AtomicU32::new(0);
static DISPLAY_FPS_X10: AtomicU32 = AtomicU32::new(0);

/// Requested multiplier from `VICTORY_IGPU_FG` (`0` = disabled, `2` or `3` = active).
pub(crate) fn requested_multiplier() -> u32 {
    parse_multiplier(std::env::var("VICTORY_IGPU_FG").ok().as_deref())
}

pub(crate) fn parse_multiplier(raw: Option<&str>) -> u32 {
    match raw.map(str::trim).and_then(|s| s.parse::<u32>().ok()) {
        Some(n) if n >= 2 => n.min(3),
        _ => 0,
    }
}

/// Active dual-GPU frame generation multiplier (`0` when inactive, `2` or `3` when running).
pub(crate) fn active_multiplier() -> u32 {
    ACTIVE_MULTIPLIER.load(Ordering::Relaxed)
}

/// Real displayed output FPS from the secondary GPU swap chain (if active and measured).
pub(crate) fn display_fps() -> Option<f64> {
    let v = DISPLAY_FPS_X10.load(Ordering::Relaxed);
    (v > 0).then(|| f64::from(v) / 10.0)
}

fn format_supported(format: DXGI_FORMAT) -> bool {
    matches!(
        format,
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_R10G10B10A2_UNORM
    )
}

const FLOW_HLSL: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0, visibility=SHADER_VISIBILITY_PIXEL), DescriptorTable(SRV(t0, numDescriptors=2), visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
cbuffer Params : register(b0) {
    float inv_w;
    float inv_h;
    float pad0;
    float pad1;
};
Texture2D<float4> prev_tex : register(t0);
Texture2D<float4> curr_tex : register(t1);
SamplerState lin : register(s0);
struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };
[RootSignature(RS)]
V vs(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
float luma(float3 c) { return dot(c, float3(0.299, 0.587, 0.114)); }
float patch_sad(float2 uv, float2 d) {
    float2 o = float2(2.0 * inv_w, 2.0 * inv_h);
    float2 p = saturate(uv - 0.5 * d);
    float2 c = saturate(uv + 0.5 * d);
    float s = 0.0;
    s += abs(luma(prev_tex.SampleLevel(lin, p, 0).rgb) - luma(curr_tex.SampleLevel(lin, c, 0).rgb));
    s += abs(luma(prev_tex.SampleLevel(lin, p + float2(o.x, 0), 0).rgb) - luma(curr_tex.SampleLevel(lin, c + float2(o.x, 0), 0).rgb));
    s += abs(luma(prev_tex.SampleLevel(lin, p - float2(o.x, 0), 0).rgb) - luma(curr_tex.SampleLevel(lin, c - float2(o.x, 0), 0).rgb));
    s += abs(luma(prev_tex.SampleLevel(lin, p + float2(0, o.y), 0).rgb) - luma(curr_tex.SampleLevel(lin, c + float2(0, o.y), 0).rgb));
    s += abs(luma(prev_tex.SampleLevel(lin, p - float2(0, o.y), 0).rgb) - luma(curr_tex.SampleLevel(lin, c - float2(0, o.y), 0).rgb));
    return s * 0.2;
}
[RootSignature(RS)]
float2 flow_ps(V v) : SV_Target {
    float2 px = float2(inv_w, inv_h);
    float2 best = float2(0, 0);
    float best_cost = patch_sad(v.uv, float2(0, 0));
    [unroll] for (int gy = -2; gy <= 2; gy++) {
        [unroll] for (int gx = -2; gx <= 2; gx++) {
            float2 cand = float2(gx * 4.0, gy * 4.0) * px;
            float cost = patch_sad(v.uv, cand) + 0.008 * length(float2(gx, gy));
            if (cost < best_cost) {
                best_cost = cost;
                best = cand;
            }
        }
    }
    float2 center = best;
    [unroll] for (int my = -1; my <= 1; my++) {
        [unroll] for (int mx = -1; mx <= 1; mx++) {
            float2 cand = center + float2(mx * 2.0, my * 2.0) * px;
            float cost = patch_sad(v.uv, cand) + 0.0025 * length(cand / px);
            if (cost < best_cost) {
                best_cost = cost;
                best = cand;
            }
        }
    }
    center = best;
    [unroll] for (int fy = -1; fy <= 1; fy++) {
        [unroll] for (int fx = -1; fx <= 1; fx++) {
            float2 cand = center + float2((float)fx, (float)fy) * px;
            float cost = patch_sad(v.uv, cand) + 0.0015 * length(cand / px);
            if (cost < best_cost) {
                best_cost = cost;
                best = cand;
            }
        }
    }
    return best;
}
"#;

const WARP_HLSL: &str = r#"
#define RS "RootConstants(num32BitConstants=4, b0, visibility=SHADER_VISIBILITY_PIXEL), DescriptorTable(SRV(t0, numDescriptors=3), visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
cbuffer Params : register(b0) {
    float t;
    float hud_x1;
    float hud_y1;
    float inv_fw;
};
Texture2D<float4> prev_tex : register(t0);
Texture2D<float4> curr_tex : register(t1);
Texture2D<float2> flow_tex : register(t2);
SamplerState lin : register(s0);
struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };
[RootSignature(RS)]
V vs(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
[RootSignature(RS)]
float4 warp_ps(V v) : SV_Target {
    if (t >= 0.999) {
        return float4(curr_tex.SampleLevel(lin, v.uv, 0).rgb, 1.0);
    }
    if (v.uv.x < hud_x1 && v.uv.y < hud_y1) {
        return float4(curr_tex.SampleLevel(lin, v.uv, 0).rgb, 1.0);
    }
    float2 mv_c = flow_tex.SampleLevel(lin, v.uv, 0).xy;
    float2 mv_r = flow_tex.SampleLevel(lin, v.uv + float2(inv_fw, 0), 0).xy;
    float2 mv_l = flow_tex.SampleLevel(lin, v.uv - float2(inv_fw, 0), 0).xy;
    float2 mv_d = flow_tex.SampleLevel(lin, v.uv + float2(0, inv_fw), 0).xy;
    float2 mv_u = flow_tex.SampleLevel(lin, v.uv - float2(0, inv_fw), 0).xy;
    float2 mv = mv_c * 0.5 + (mv_r + mv_l + mv_d + mv_u) * 0.125;
    float spread = length(mv_r - mv_l) + length(mv_d - mv_u);
    float coh = 1.0 - saturate((spread - 0.0025) / 0.005);
    mv *= coh;
    float mv_len = length(mv);
    if (mv_len > 0.012) {
        mv *= (0.012 / mv_len);
    }
    float3 c0 = prev_tex.SampleLevel(lin, saturate(v.uv - mv * t), 0).rgb;
    float3 c1 = curr_tex.SampleLevel(lin, saturate(v.uv + mv * (1.0 - t)), 0).rgb;
    float3 warped = lerp(c0, c1, t);
    float diff = dot(abs(c0 - c1), float3(0.3333, 0.3334, 0.3333));
    float fallback_w = max(1.0 - coh, saturate((diff - 0.035) / 0.045));
    if (fallback_w > 0.001) {
        float3 p0 = prev_tex.SampleLevel(lin, v.uv, 0).rgb;
        float3 c_now = curr_tex.SampleLevel(lin, v.uv, 0).rgb;
        warped = lerp(warped, lerp(p0, c_now, t), fallback_w);
    }
    return float4(warped, 1.0);
}
"#;

fn compile_hlsl(source: &str, name: PCSTR, entry: PCSTR, target: PCSTR) -> windows::core::Result<ID3DBlob> {
    let mut code: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    // SAFETY: static ASCII HLSL source, valid out pointers.
    let res = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            name,
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            Some(&mut err),
        )
    };
    if let Err(e) = res {
        if let Some(blob) = err {
            // SAFETY: valid D3D error blob.
            let msg = unsafe {
                let s = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
                String::from_utf8_lossy(s).into_owned()
            };
            tracing::warn!(shader = %msg.trim(), "iGPU FG HLSL compile error");
        }
        return Err(e);
    }
    code.ok_or_else(windows::core::Error::empty)
}

struct ReadbackSlot {
    buf: ID3D12Resource,
    mapped: NonNull<u8>,
    fence_val: u64,
    in_use: bool,
}

// SAFETY: only accessed cleanly via synchronization between presenter and handoff thread.
unsafe impl Send for ReadbackSlot {}

struct FramePacket {
    width: u32,
    height: u32,
    row_pitch: u32,
    format: DXGI_FORMAT,
    hud_rect: [u32; 4],
    bytes: Vec<u8>,
}

struct SharedState {
    latest: Option<FramePacket>,
    recycle: Option<Vec<u8>>,
    resize: Option<(u32, u32, DXGI_FORMAT)>,
    stopped: bool,
}

struct HandoffJob {
    slot_idx: usize,
    fence_val: u64,
    width: u32,
    height: u32,
    row_pitch: u32,
    format: DXGI_FORMAT,
    hud_rect: [u32; 4],
    mapped_ptr: usize,
}

struct HandoffInner {
    jobs: Vec<HandoffJob>,
    busy: bool,
    stopped: bool,
}

struct HandoffQueue {
    inner: Mutex<HandoffInner>,
    cv: Condvar,
    idle_cv: Condvar,
}

/// Primary-GPU bridge that asynchronously feeds finished frames to the Intel iGPU presenter thread.
pub(crate) struct IgpuBridge {
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    row_pitch: u32,
    pub(crate) target: ID3D12Resource,
    slots: Vec<ReadbackSlot>,
    next_slot: usize,
    rx_fence: ID3D12Fence,
    pace_event: HANDLE,
    seq: u64,
    handoff_q: Arc<HandoffQueue>,
    completed_slots: Arc<Mutex<[bool; READBACK_SLOTS]>>,
    shared: Arc<(Mutex<SharedState>, Condvar)>,
    handoff_thread: Option<JoinHandle<()>>,
    igpu_thread: Option<JoinHandle<()>>,
    multiplier: u32,
}

// SAFETY: D3D12 resources are free-threaded; slot access is strictly ordered by fence + completed flags.
unsafe impl Send for IgpuBridge {}

fn make_rx_target(device: &ID3D12Device, width: u32, height: u32, format: DXGI_FORMAT) -> windows::core::Result<ID3D12Resource> {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(width),
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
        ..Default::default()
    };
    let mut res: Option<ID3D12Resource> = None;
    // SAFETY: valid device & resource description.
    unsafe {
        device.CreateCommittedResource(
            &heap,
            D3D12_HEAP_FLAG_NONE,
            &desc,
            D3D12_RESOURCE_STATE_COMMON,
            None,
            &mut res,
        )?;
    }
    res.ok_or_else(windows::core::Error::empty)
}

fn make_readback_slots(device: &ID3D12Device, width: u32, height: u32) -> windows::core::Result<(u32, Vec<ReadbackSlot>)> {
    let row_pitch = (width * 4).next_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
    let size = u64::from(row_pitch) * u64::from(height);
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut slots = Vec::with_capacity(READBACK_SLOTS);
    for _ in 0..READBACK_SLOTS {
        let mut res: Option<ID3D12Resource> = None;
        // SAFETY: valid READBACK buffer creation + persistent Map.
        unsafe {
            device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut res,
            )?;
            let buf = res.ok_or_else(windows::core::Error::empty)?;
            let mut ptr: *mut c_void = std::ptr::null_mut();
            buf.Map(0, None, Some(&mut ptr))?;
            let mapped = NonNull::new(ptr.cast::<u8>()).ok_or_else(windows::core::Error::empty)?;
            slots.push(ReadbackSlot { buf, mapped, fence_val: 0, in_use: false });
        }
    }
    Ok((row_pitch, slots))
}

fn select_secondary_adapter(primary_luid: LUID) -> Option<(IDXGIAdapter1, String, u32)> {
    let filter = std::env::var("VICTORY_IGPU_ADAPTER")
        .ok()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());
    // SAFETY: plain DXGI enumeration.
    unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).ok()?;
        let mut best: Option<(u32, IDXGIAdapter1, String, u32)> = None;
        let mut i = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(i) {
            i += 1;
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                continue;
            }
            if desc.AdapterLuid.LowPart == primary_luid.LowPart
                && desc.AdapterLuid.HighPart == primary_luid.HighPart
            {
                continue;
            }
            let name = String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .to_owned();
            if let Some(sub) = &filter
                && !name.to_ascii_lowercase().contains(sub)
            {
                continue;
            }
            let priority = if desc.VendorId == 0x8086 { 2 } else { 1 };
            if best.as_ref().is_none_or(|(p, ..)| priority > *p) {
                best = Some((priority, adapter, name, desc.VendorId));
            }
        }
        best.map(|(_, a, n, v)| (a, n, v))
    }
}

impl IgpuBridge {
    /// Initializes secondary-GPU Frame Generation for `hwnd` (`multiplier` is `2` or `3`).
    pub(crate) fn new(
        host: &Host,
        hwnd: HWND,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
    ) -> anyhow::Result<Self> {
        let multiplier = requested_multiplier();
        anyhow::ensure!(multiplier >= 2, "VICTORY_IGPU_FG is off");
        anyhow::ensure!(
            format_supported(format),
            "format {} is unsupported by dual-GPU iGPU FG",
            format.0
        );
        // SAFETY: valid primary D3D12 device.
        let primary_luid = unsafe { host.device.GetAdapterLuid() };
        let Some((adapter, adapter_name, vendor_id)) = select_secondary_adapter(primary_luid) else {
            anyhow::bail!("no secondary hardware GPU (Intel iGPU) found");
        };

        let target = make_rx_target(&host.device, width, height, format)?;
        let (row_pitch, slots) = make_readback_slots(&host.device, width, height)?;
        // SAFETY: valid primary device and event creation.
        let rx_fence: ID3D12Fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? };
        let rx_event = unsafe { CreateEventW(None, false, false, None)? };
        let pace_event = unsafe { CreateEventW(None, false, false, None)? };

        let shared = Arc::new((
            Mutex::new(SharedState {
                latest: None,
                recycle: None,
                resize: None,
                stopped: false,
            }),
            Condvar::new(),
        ));
        let completed_slots = Arc::new(Mutex::new([false; READBACK_SLOTS]));
        let handoff_q = Arc::new(HandoffQueue {
            inner: Mutex::new(HandoffInner {
                jobs: Vec::new(),
                busy: false,
                stopped: false,
            }),
            cv: Condvar::new(),
            idle_cv: Condvar::new(),
        });

        DISPLAY_FPS_X10.store(0, Ordering::Relaxed);
        let (init_tx, init_rx) = std::sync::mpsc::sync_channel::<anyhow::Result<()>>(1);
        let hwnd_raw = hwnd.0 as usize;
        let adapter_ptr = adapter.into_raw() as usize;
        let shared_igpu = shared.clone();
        let igpu_thread = std::thread::Builder::new()
            .name("victory-igpu-fg".into())
            .spawn(move || {
                // SAFETY: transferring raw COM adapter handle from parent setup into worker thread.
                let adapter: IDXGIAdapter1 = unsafe { IDXGIAdapter1::from_raw(adapter_ptr as *mut c_void) };
                let hwnd = HWND(hwnd_raw as *mut c_void);
                match IgpuWorker::new(adapter, hwnd, width, height, format, multiplier) {
                    Ok(mut worker) => {
                        let _ = init_tx.send(Ok(()));
                        worker.run(shared_igpu);
                    }
                    Err(e) => {
                        let _ = init_tx.send(Err(e));
                    }
                }
            })?;

        match init_rx.recv() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                let _ = igpu_thread.join();
                return Err(e);
            }
            Err(_) => {
                let _ = igpu_thread.join();
                anyhow::bail!("iGPU presenter thread failed during initialization");
            }
        }

        let rx_fence_clone = rx_fence.clone();
        let rx_event_raw = rx_event.0 as usize;
        let handoff_q_c = handoff_q.clone();
        let completed_c = completed_slots.clone();
        let shared_c = shared.clone();
        let handoff_thread = std::thread::Builder::new()
            .name("victory-igpu-handoff".into())
            .spawn(move || {
                let event = HANDLE(rx_event_raw as *mut c_void);
                loop {
                    let job = {
                        let mut st = handoff_q_c.inner.lock().unwrap_or_else(|e| e.into_inner());
                        while st.jobs.is_empty() {
                            if st.stopped {
                                st.busy = false;
                                handoff_q_c.idle_cv.notify_all();
                                return;
                            }
                            st = handoff_q_c.cv.wait(st).unwrap_or_else(|e| e.into_inner());
                        }
                        st.busy = true;
                        st.jobs.remove(0)
                    };
                    // SAFETY: waiting on RX 580 copy completion before reading mapped READBACK slot.
                    unsafe {
                        if rx_fence_clone.GetCompletedValue() < job.fence_val
                            && rx_fence_clone.SetEventOnCompletion(job.fence_val, event).is_ok()
                        {
                            let _ = WaitForSingleObject(event, INFINITE);
                        }
                    }
                    let byte_len = job.row_pitch as usize * job.height as usize;
                    let mut buf = {
                        let mut st = shared_c.0.lock().unwrap_or_else(|e| e.into_inner());
                        st.recycle.take().unwrap_or_else(|| Vec::with_capacity(byte_len))
                    };
                    buf.resize(byte_len, 0);
                    // SAFETY: fence completed; slot remains untouched until `completed_slots[idx] = true`.
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            job.mapped_ptr as *const u8,
                            buf.as_mut_ptr(),
                            byte_len,
                        );
                    }
                    {
                        let mut flags = completed_c.lock().unwrap_or_else(|e| e.into_inner());
                        flags[job.slot_idx] = true;
                    }
                    {
                        let mut st = handoff_q_c.inner.lock().unwrap_or_else(|e| e.into_inner());
                        st.busy = false;
                        if st.jobs.is_empty() {
                            handoff_q_c.idle_cv.notify_all();
                        }
                    }
                    let (mtx, cv) = &*shared_c;
                    let mut st = mtx.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(old) = st.latest.take() {
                        st.recycle = Some(old.bytes);
                    }
                    st.latest = Some(FramePacket {
                        width: job.width,
                        height: job.height,
                        row_pitch: job.row_pitch,
                        format: job.format,
                        hud_rect: job.hud_rect,
                        bytes: buf,
                    });
                    cv.notify_one();
                }
            })?;

        ACTIVE_MULTIPLIER.store(multiplier, Ordering::Relaxed);
        tracing::info!(
            adapter = %adapter_name,
            vendor = format_args!("{:#06x}", vendor_id),
            multiplier,
            width,
            height,
            "dual-GPU iGPU Frame Generation active"
        );
        Ok(IgpuBridge {
            width,
            height,
            format,
            row_pitch,
            target,
            slots,
            next_slot: 0,
            rx_fence,
            pace_event,
            seq: 0,
            handoff_q,
            completed_slots,
            shared,
            handoff_thread: Some(handoff_thread),
            igpu_thread: Some(igpu_thread),
            multiplier,
        })
    }

    pub(crate) fn resize(
        &mut self,
        host: &Host,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(format_supported(format), "unsupported format {}", format.0);
        // Drain pending readbacks cleanly before replacing slots.
        if self.seq > 0 {
            // SAFETY: fence wait ensures all RX readback slots are idle.
            unsafe {
                if self.rx_fence.GetCompletedValue() < self.seq {
                    let ev = CreateEventW(None, false, false, None)?;
                    if self.rx_fence.SetEventOnCompletion(self.seq, ev).is_ok() {
                        let _ = WaitForSingleObject(ev, INFINITE);
                    }
                    let _ = windows::Win32::Foundation::CloseHandle(ev);
                }
            }
        }
        {
            let mut st = self.handoff_q.inner.lock().unwrap_or_else(|e| e.into_inner());
            while !st.jobs.is_empty() || st.busy {
                st = self.handoff_q.idle_cv.wait(st).unwrap_or_else(|e| e.into_inner());
            }
        }
        self.target = make_rx_target(&host.device, width, height, format)?;
        let (row_pitch, slots) = make_readback_slots(&host.device, width, height)?;
        self.width = width;
        self.height = height;
        self.format = format;
        self.row_pitch = row_pitch;
        self.slots = slots;
        self.next_slot = 0;
        {
            let mut flags = self.completed_slots.lock().unwrap_or_else(|e| e.into_inner());
            *flags = [false; READBACK_SLOTS];
        }
        let (mtx, cv) = &*self.shared;
        let mut st = mtx.lock().unwrap_or_else(|e| e.into_inner());
        st.latest = None;
        st.recycle = None;
        st.resize = Some((width, height, format));
        cv.notify_one();
        Ok(())
    }

    /// Reclaims completed slots and records a non-blocking copy from `target` (`COPY_DEST` -> `COPY_SOURCE` -> `COMMON`)
    /// into a free `READBACK` slot. Returns `Some(slot_idx)` if a slot was queued.
    pub(crate) fn record_readback(&mut self, list: &ID3D12GraphicsCommandList) -> Option<usize> {
        {
            let mut flags = self.completed_slots.lock().unwrap_or_else(|e| e.into_inner());
            for (idx, done) in flags.iter_mut().enumerate() {
                if *done {
                    self.slots[idx].in_use = false;
                    *done = false;
                }
            }
        }
        let mut chosen = None;
        for off in 0..READBACK_SLOTS {
            let idx = (self.next_slot + off) % READBACK_SLOTS;
            if !self.slots[idx].in_use {
                chosen = Some(idx);
                break;
            }
        }
        let idx = chosen?;
        self.next_slot = (idx + 1) % READBACK_SLOTS;
        self.slots[idx].in_use = true;
        // SAFETY: valid target and readback buffer; caller puts `target` in `COPY_DEST`.
        unsafe {
            list.ResourceBarrier(&[transition(
                &self.target,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            let dst = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&self.slots[idx].buf),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: self.format,
                            Width: self.width,
                            Height: self.height,
                            Depth: 1,
                            RowPitch: self.row_pitch,
                        },
                    },
                },
            };
            let src = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&self.target),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
            list.ResourceBarrier(&[transition(
                &self.target,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
                D3D12_RESOURCE_STATE_COMMON,
            )]);
        }
        Some(idx)
    }

    /// Transitions `target` back to `COMMON` without a readback copy (used when all 3 slots are still busy).
    pub(crate) fn finish_without_readback(&self, list: &ID3D12GraphicsCommandList) {
        // SAFETY: `target` is in `COPY_DEST`.
        unsafe {
            list.ResourceBarrier(&[transition(
                &self.target,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_COMMON,
            )]);
        }
    }

    /// Signals `rx_fence` on `host.queue` and hands the queued slot to the background copy thread.
    pub(crate) fn notify_submitted(&mut self, host: &Host, slot_idx: usize, hud_rect: [u32; 4]) {
        self.seq += 1;
        let fence_val = self.seq;
        self.slots[slot_idx].fence_val = fence_val;
        // SAFETY: `host.queue()` and `self.rx_fence` belong to `host.device`.
        unsafe {
            let _ = host.queue().Signal(&self.rx_fence, fence_val);
        }
        let mut st = self.handoff_q.inner.lock().unwrap_or_else(|e| e.into_inner());
        st.jobs.push(HandoffJob {
            slot_idx,
            fence_val,
            width: self.width,
            height: self.height,
            row_pitch: self.row_pitch,
            format: self.format,
            hud_rect,
            mapped_ptr: self.slots[slot_idx].mapped.as_ptr() as usize,
        });
        self.handoff_q.cv.notify_one();
    }

    /// Enforces 2-frame GPU backpressure matching DXGI `BUFFERS = 2` swap-chain Present pacing,
    /// preventing descriptor-heap exhaustion and dropped draws when the primary GPU is saturated.
    pub(crate) fn pace_frame(&self) {
        if self.seq <= 1 {
            return;
        }
        let target = self.seq - 1;
        // SAFETY: `rx_fence` and `pace_event` belong to this bridge; called from presenter lock.
        unsafe {
            if self.rx_fence.GetCompletedValue() < target
                && self.rx_fence.SetEventOnCompletion(target, self.pace_event).is_ok()
            {
                let _ = WaitForSingleObject(self.pace_event, INFINITE);
            }
        }
    }
}

impl Drop for IgpuBridge {
    fn drop(&mut self) {
        ACTIVE_MULTIPLIER.store(0, Ordering::Relaxed);
        DISPLAY_FPS_X10.store(0, Ordering::Relaxed);
        {
            let mut st = self.handoff_q.inner.lock().unwrap_or_else(|e| e.into_inner());
            st.stopped = true;
        }
        self.handoff_q.cv.notify_all();
        {
            let (mtx, cv) = &*self.shared;
            mtx.lock().unwrap_or_else(|e| e.into_inner()).stopped = true;
            cv.notify_all();
        }
        if let Some(h) = self.handoff_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.igpu_thread.take() {
            let _ = h.join();
        }
        // SAFETY: `pace_event` is no longer waited on after joining threads.
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.pace_event);
        }
    }
}

struct IgpuResources {
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    row_pitch: u32,
    upload: ID3D12Resource,
    upload_ptr: *mut u8,
    tex_a: ID3D12Resource,
    tex_b: ID3D12Resource,
    flow_tex: ID3D12Resource,
    flow_w: u32,
    flow_h: u32,
    srv_heap: ID3D12DescriptorHeap,
    rtv_heap: ID3D12DescriptorHeap,
    backs: Vec<ID3D12Resource>,
}

struct IgpuWorker {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    swap_chain: IDXGISwapChain3,
    alloc: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    fence_val: u64,
    event: HANDLE,
    flow_root: ID3D12RootSignature,
    flow_pso: ID3D12PipelineState,
    warp_root: ID3D12RootSignature,
    warp_pso: ID3D12PipelineState,
    srv_step: usize,
    rtv_step: usize,
    res: IgpuResources,
    multiplier: u32,
    parity: usize,
    has_prev: bool,
    disp_since: Instant,
    disp_frames: u32,
}

fn create_pso_pair(
    device: &ID3D12Device,
    source: &str,
    name: PCSTR,
    ps_entry: PCSTR,
    rtv_format: DXGI_FORMAT,
) -> windows::core::Result<(ID3D12RootSignature, ID3D12PipelineState)> {
    let vs = compile_hlsl(source, name, s!("vs"), s!("vs_5_1"))?;
    let ps = compile_hlsl(source, name, ps_entry, s!("ps_5_1"))?;
    // SAFETY: valid compiled DXBC blobs and device.
    unsafe {
        let bytes = |b: &ID3DBlob| {
            std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize())
        };
        let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes(&vs))?;
        let code = |b: &ID3DBlob| D3D12_SHADER_BYTECODE {
            pShaderBytecode: b.GetBufferPointer(),
            BytecodeLength: b.GetBufferSize(),
        };
        let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            VS: code(&vs),
            PS: code(&ps),
            SampleMask: u32::MAX,
            RasterizerState: D3D12_RASTERIZER_DESC {
                FillMode: D3D12_FILL_MODE_SOLID,
                CullMode: D3D12_CULL_MODE_NONE,
                ..Default::default()
            },
            PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
            NumRenderTargets: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        desc.RTVFormats[0] = rtv_format;
        desc.BlendState.RenderTarget[0].RenderTargetWriteMask =
            D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
        let pso: ID3D12PipelineState = device.CreateGraphicsPipelineState(&desc)?;
        Ok((root, pso))
    }
}

fn build_igpu_resources(
    device: &ID3D12Device,
    swap_chain: &IDXGISwapChain3,
    srv_step: usize,
    rtv_step: usize,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
) -> anyhow::Result<IgpuResources> {
    let row_pitch = (width * 4).next_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
    let upload_bytes = u64::from(row_pitch) * u64::from(height);
    let flow_w = (width / FLOW_DIV).max(1);
    let flow_h = (height / FLOW_DIV).max(1);

    // SAFETY: valid D3D12 resource/heap creation on Intel device.
    unsafe {
        let up_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() };
        let up_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: upload_bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut up_opt: Option<ID3D12Resource> = None;
        device.CreateCommittedResource(
            &up_heap,
            D3D12_HEAP_FLAG_NONE,
            &up_desc,
            D3D12_RESOURCE_STATE_GENERIC_READ,
            None,
            &mut up_opt,
        )?;
        let upload = up_opt.ok_or_else(|| anyhow::anyhow!("missing upload buf"))?;
        let mut ptr: *mut c_void = std::ptr::null_mut();
        upload.Map(0, None, Some(&mut ptr))?;

        let def_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let make_tex = |w: u32, h: u32, fmt: DXGI_FORMAT, flags: D3D12_RESOURCE_FLAGS, init: D3D12_RESOURCE_STATES| -> anyhow::Result<ID3D12Resource> {
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: u64::from(w),
                Height: h,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: fmt,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: flags,
                ..Default::default()
            };
            let mut r: Option<ID3D12Resource> = None;
            device.CreateCommittedResource(&def_heap, D3D12_HEAP_FLAG_NONE, &desc, init, None, &mut r)?;
            Ok(r.ok_or_else(|| anyhow::anyhow!("missing texture"))?)
        };

        let tex_a = make_tex(width, height, format, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)?;
        let tex_b = make_tex(width, height, format, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)?;
        let flow_tex = make_tex(flow_w, flow_h, DXGI_FORMAT_R16G16_FLOAT, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)?;

        let srv_heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: 6,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        })?;
        let rtv_heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
            NumDescriptors: 1 + BUFFERS,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
            NodeMask: 0,
        })?;

        let srv_cpu = srv_heap.GetCPUDescriptorHandleForHeapStart();
        let make_srv = |slot: usize, res: &ID3D12Resource, fmt: DXGI_FORMAT| {
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: fmt,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                },
            };
            let handle = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: srv_cpu.ptr + slot * srv_step };
            device.CreateShaderResourceView(Some(res), Some(&desc), handle);
        };
        // Parity 0: prev=A, curr=B, flow=flow_tex
        make_srv(0, &tex_a, format);
        make_srv(1, &tex_b, format);
        make_srv(2, &flow_tex, DXGI_FORMAT_R16G16_FLOAT);
        // Parity 1: prev=B, curr=A, flow=flow_tex
        make_srv(3, &tex_b, format);
        make_srv(4, &tex_a, format);
        make_srv(5, &flow_tex, DXGI_FORMAT_R16G16_FLOAT);

        let rtv_cpu = rtv_heap.GetCPUDescriptorHandleForHeapStart();
        device.CreateRenderTargetView(Some(&flow_tex), None, rtv_cpu);
        let mut backs = Vec::with_capacity(BUFFERS as usize);
        for bi in 0..BUFFERS {
            let back: ID3D12Resource = swap_chain.GetBuffer(bi)?;
            let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: rtv_cpu.ptr + (1 + bi as usize) * rtv_step };
            device.CreateRenderTargetView(Some(&back), None, at);
            backs.push(back);
        }

        Ok(IgpuResources {
            width,
            height,
            format,
            row_pitch,
            upload,
            upload_ptr: ptr.cast(),
            tex_a,
            tex_b,
            flow_tex,
            flow_w,
            flow_h,
            srv_heap,
            rtv_heap,
            backs,
        })
    }
}

impl IgpuWorker {
    fn new(
        adapter: IDXGIAdapter1,
        hwnd: HWND,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
        multiplier: u32,
    ) -> anyhow::Result<Self> {
        // SAFETY: valid DXGI adapter, HWND, and D3D12 device initialization.
        unsafe {
            let mut dev_opt: Option<ID3D12Device> = None;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut dev_opt)?;
            let device = dev_opt.ok_or_else(|| anyhow::anyhow!("D3D12CreateDevice returned None"))?;
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })?;
            let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: BUFFERS,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                ..Default::default()
            };
            let swap_chain = factory
                .CreateSwapChainForHwnd(&queue, hwnd, &sc_desc, None, None)?
                .cast::<IDXGISwapChain3>()?;

            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, None)?;
            list.Close()?;
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            let event = CreateEventW(None, false, false, None)?;
            let (flow_root, flow_pso) = create_pso_pair(&device, FLOW_HLSL, s!("igpu_flow"), s!("flow_ps"), DXGI_FORMAT_R16G16_FLOAT)?;
            let (warp_root, warp_pso) = create_pso_pair(&device, WARP_HLSL, s!("igpu_warp"), s!("warp_ps"), format)?;
            let srv_step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            let rtv_step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
            let res = build_igpu_resources(&device, &swap_chain, srv_step, rtv_step, width, height, format)?;

            Ok(IgpuWorker {
                device,
                queue,
                swap_chain,
                alloc,
                list,
                fence,
                fence_val: 0,
                event,
                flow_root,
                flow_pso,
                warp_root,
                warp_pso,
                srv_step,
                rtv_step,
                res,
                multiplier,
                parity: 0,
                has_prev: false,
                disp_since: Instant::now(),
                disp_frames: 0,
            })
        }
    }

    fn execute_and_wait(&mut self) {
        // SAFETY: command list was recorded on this thread.
        unsafe {
            let _ = self.list.Close();
            self.queue.ExecuteCommandLists(&[Some(self.list.cast::<ID3D12CommandList>().unwrap())]);
            self.fence_val += 1;
            let _ = self.queue.Signal(&self.fence, self.fence_val);
            if self.fence.GetCompletedValue() < self.fence_val
                && self.fence.SetEventOnCompletion(self.fence_val, self.event).is_ok()
            {
                let _ = WaitForSingleObject(self.event, INFINITE);
            }
        }
    }

    fn handle_resize(&mut self, width: u32, height: u32, format: DXGI_FORMAT) -> anyhow::Result<()> {
        if (self.res.width, self.res.height, self.res.format) == (width, height, format) {
            return Ok(());
        }
        self.res.backs.clear();
        // SAFETY: all prior work waited before ResizeBuffers.
        unsafe {
            self.swap_chain.ResizeBuffers(BUFFERS, width, height, format, DXGI_SWAP_CHAIN_FLAG(0))?;
            if self.res.format != format {
                let (wr, wp) = create_pso_pair(&self.device, WARP_HLSL, s!("igpu_warp"), s!("warp_ps"), format)?;
                self.warp_root = wr;
                self.warp_pso = wp;
            }
        }
        self.res = build_igpu_resources(
            &self.device,
            &self.swap_chain,
            self.srv_step,
            self.rtv_step,
            width,
            height,
            format,
        )?;
        self.has_prev = false;
        Ok(())
    }

    fn upload_and_estimate_flow(&mut self, pkt: &FramePacket) {
        let len = (pkt.row_pitch as usize * pkt.height as usize).min(self.res.row_pitch as usize * self.res.height as usize);
        // SAFETY: mapped upload buffer fits frame size cleanly.
        unsafe {
            std::ptr::copy_nonoverlapping(pkt.bytes.as_ptr(), self.res.upload_ptr, len);
            let _ = self.alloc.Reset();
            let _ = self.list.Reset(&self.alloc, None);
            // Flip parity so `curr` becomes previous and the newly uploaded slot becomes `curr`.
            self.parity ^= 1;
            let curr_tex = if self.parity == 0 { &self.res.tex_b } else { &self.res.tex_a };

            self.list.ResourceBarrier(&[transition(
                curr_tex,
                D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_COPY_DEST,
            )]);
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&self.res.upload),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: self.res.format,
                            Width: self.res.width,
                            Height: self.res.height,
                            Depth: 1,
                            RowPitch: self.res.row_pitch,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(curr_tex),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            self.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);

            if self.has_prev {
                self.list.ResourceBarrier(&[
                    transition(curr_tex, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE),
                    transition(&self.res.flow_tex, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET),
                ]);
                let rtv = self.res.rtv_heap.GetCPUDescriptorHandleForHeapStart();
                self.list.OMSetRenderTargets(1, Some(&rtv), false, None);
                self.list.SetDescriptorHeaps(&[Some(self.res.srv_heap.clone())]);
                self.list.SetGraphicsRootSignature(&self.flow_root);
                self.list.SetPipelineState(&self.flow_pso);
                let c = [1.0f32 / self.res.width as f32, 1.0f32 / self.res.height as f32, 0.0, 0.0];
                self.list.SetGraphicsRoot32BitConstants(0, 4, c.as_ptr().cast(), 0);
                let mut srv_gpu = self.res.srv_heap.GetGPUDescriptorHandleForHeapStart();
                srv_gpu.ptr += (self.parity * 3 * self.srv_step) as u64;
                self.list.SetGraphicsRootDescriptorTable(1, srv_gpu);
                self.list.IASetPrimitiveTopology(
                    windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
                );
                self.list.RSSetViewports(&[D3D12_VIEWPORT {
                    Width: self.res.flow_w as f32,
                    Height: self.res.flow_h as f32,
                    MaxDepth: 1.0,
                    ..Default::default()
                }]);
                self.list.RSSetScissorRects(&[RECT {
                    left: 0,
                    top: 0,
                    right: self.res.flow_w as i32,
                    bottom: self.res.flow_h as i32,
                }]);
                self.list.DrawInstanced(3, 1, 0, 0);
                self.list.ResourceBarrier(&[transition(
                    &self.res.flow_tex,
                    D3D12_RESOURCE_STATE_RENDER_TARGET,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                )]);
            } else {
                self.list.ResourceBarrier(&[transition(
                    curr_tex,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                )]);
            }
        }
        self.execute_and_wait();
    }

    fn present_frame(&mut self, t: f32, hud_rect: [u32; 4]) {
        // SAFETY: valid iGPU swapchain backbuffer and warp pipeline.
        unsafe {
            let idx = self.swap_chain.GetCurrentBackBufferIndex() as usize;
            let back = &self.res.backs[idx];
            let _ = self.alloc.Reset();
            let _ = self.list.Reset(&self.alloc, None);
            self.list.ResourceBarrier(&[transition(
                back,
                D3D12_RESOURCE_STATE_PRESENT,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
            )]);
            let mut rtv = self.res.rtv_heap.GetCPUDescriptorHandleForHeapStart();
            rtv.ptr += (1 + idx) * self.rtv_step;
            self.list.OMSetRenderTargets(1, Some(&rtv), false, None);
            self.list.SetDescriptorHeaps(&[Some(self.res.srv_heap.clone())]);
            self.list.SetGraphicsRootSignature(&self.warp_root);
            self.list.SetPipelineState(&self.warp_pso);
            let hud_x1 = if hud_rect[2] > 0 {
                (hud_rect[2] + 4) as f32 / self.res.width as f32
            } else {
                0.0
            };
            let hud_y1 = if hud_rect[3] > 0 {
                (hud_rect[3] + 4) as f32 / self.res.height as f32
            } else {
                0.0
            };
            let c = [t, hud_x1, hud_y1, 1.0f32 / self.res.flow_w as f32];
            self.list.SetGraphicsRoot32BitConstants(0, 4, c.as_ptr().cast(), 0);
            let mut srv_gpu = self.res.srv_heap.GetGPUDescriptorHandleForHeapStart();
            srv_gpu.ptr += (self.parity * 3 * self.srv_step) as u64;
            self.list.SetGraphicsRootDescriptorTable(1, srv_gpu);
            self.list.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            );
            self.list.RSSetViewports(&[D3D12_VIEWPORT {
                Width: self.res.width as f32,
                Height: self.res.height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]);
            self.list.RSSetScissorRects(&[RECT {
                left: 0,
                top: 0,
                right: self.res.width as i32,
                bottom: self.res.height as i32,
            }]);
            self.list.DrawInstanced(3, 1, 0, 0);
            self.list.ResourceBarrier(&[transition(
                back,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_PRESENT,
            )]);
        }
        self.execute_and_wait();
        // SAFETY: valid DXGI swapchain.
        unsafe {
            if self.swap_chain.Present(0, DXGI_PRESENT(0)).is_ok() {
                self.disp_frames += 1;
                let elapsed = self.disp_since.elapsed();
                if elapsed >= Duration::from_millis(450) {
                    let fps = f64::from(self.disp_frames) / elapsed.as_secs_f64();
                    DISPLAY_FPS_X10.store(
                        (fps * 10.0).round().clamp(1.0, 9999.0) as u32,
                        Ordering::Relaxed,
                    );
                    self.disp_since = Instant::now();
                    self.disp_frames = 0;
                }
            }
        }
    }

    fn run(&mut self, shared: Arc<(Mutex<SharedState>, Condvar)>) {
        let mut ewma_dt = Duration::from_millis(140);
        let mut last_arrival: Option<Instant> = None;
        loop {
            let (pkt, resize, stopped) = {
                let (mtx, cv) = &*shared;
                let mut st = mtx.lock().unwrap_or_else(|e| e.into_inner());
                while st.latest.is_none() && st.resize.is_none() && !st.stopped {
                    st = cv.wait(st).unwrap_or_else(|e| e.into_inner());
                }
                (st.latest.take(), st.resize.take(), st.stopped)
            };
            if stopped {
                break;
            }
            if let Some((w, h, f)) = resize {
                if let Err(e) = self.handle_resize(w, h, f) {
                    tracing::warn!(%e, "iGPU swap chain resize failed");
                }
            }
            let Some(pkt) = pkt else { continue };
            if (pkt.width, pkt.height, pkt.format) != (self.res.width, self.res.height, self.res.format) {
                if let Err(e) = self.handle_resize(pkt.width, pkt.height, pkt.format) {
                    tracing::warn!(%e, "iGPU swap chain match-resize failed");
                    let mut st = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                    st.recycle = Some(pkt.bytes);
                    continue;
                }
            }

            let now = Instant::now();
            if let Some(prev) = last_arrival {
                let dt = now.duration_since(prev).clamp(Duration::from_millis(16), Duration::from_millis(300));
                ewma_dt = Duration::from_secs_f64(ewma_dt.as_secs_f64() * 0.7 + dt.as_secs_f64() * 0.3);
            }
            last_arrival = Some(now);

            let hud_rect = pkt.hud_rect;
            self.upload_and_estimate_flow(&pkt);
            {
                let mut st = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                st.recycle = Some(pkt.bytes);
            }

            if !self.has_prev {
                self.present_frame(1.0, hud_rect);
                self.has_prev = true;
                continue;
            }

            let step_wait = (ewma_dt / self.multiplier).min(Duration::from_millis(140));
            for step in 1..self.multiplier {
                let t = step as f32 / self.multiplier as f32;
                self.present_frame(t, hud_rect);
                let (mtx, cv) = &*shared;
                let st = mtx.lock().unwrap_or_else(|e| e.into_inner());
                if st.latest.is_some() || st.stopped {
                    break;
                }
                let (guard, _) = cv.wait_timeout(st, step_wait).unwrap_or_else(|e| e.into_inner());
                if guard.latest.is_some() || guard.stopped {
                    break;
                }
            }
            self.present_frame(1.0, hud_rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn igpu_fg_switch_parses_and_clamps() {
        assert_eq!(parse_multiplier(None), 0);
        assert_eq!(parse_multiplier(Some("0")), 0);
        assert_eq!(parse_multiplier(Some("1")), 0);
        assert_eq!(parse_multiplier(Some("2")), 2);
        assert_eq!(parse_multiplier(Some(" 3 ")), 3);
        assert_eq!(parse_multiplier(Some("6")), 3);
    }

    #[test]
    fn flow_and_warp_shaders_compile() {
        compile_hlsl(FLOW_HLSL, s!("igpu_flow"), s!("vs"), s!("vs_5_1")).unwrap();
        compile_hlsl(FLOW_HLSL, s!("igpu_flow"), s!("flow_ps"), s!("ps_5_1")).unwrap();
        compile_hlsl(WARP_HLSL, s!("igpu_warp"), s!("vs"), s!("vs_5_1")).unwrap();
        compile_hlsl(WARP_HLSL, s!("igpu_warp"), s!("warp_ps"), s!("ps_5_1")).unwrap();
    }
}
