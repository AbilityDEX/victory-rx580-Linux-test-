# FPS Wave Log (`fps-wave` branch, base `62adfb0d` = v0.2.7)

Target hardware: RX 580 8 GB (GCN/Polaris, wave64 native, no mesh shaders, no ReBAR) + i5-9600K (6c/6t).
Goal: 1-3k draws -> 33 ms/frame (30 fps), 6k+ draws -> <66 ms/frame (15 fps). Picture stays GTA 6. Every switch defaults OFF.

## Baseline (v0.2.7, `62adfb0d`, RX 580 + i5-9600K)
- 1-3k draws: 78-88 ms/frame (preparing 43 ms, copies 10-11 ms, copying back ~10 ms)
- 3-4.5k draws: 97-107 ms/frame (preparing 47 ms, copies 13-14 ms, copying back ~10 ms)
- 6k+ draws: 147-153 ms/frame (preparing 45-50 ms, copies 14-19 ms, copying back ~9 ms)

## Disproved Approaches (from deVIant `HANDOFF.md` & `reloaded` commit logs — DO NOT REPEAT)
- **Shared depth-normal tile in `ambient::raise`** (deVIant): 101.70 -> 103.15 ms/frame (regression).
- **Passing packed mesh instance count as `ExecuteIndirect` count** (deVIant): 101.70 -> 105.20 ms/frame (regression).
- **Keeping pending mesh wave open across `BarrierNeed::None`** (deVIant): 104.75 ms + 88.9% near-white pixel corruption.
- **Same-list staged constant snapshots** (deVIant): bright sky block artifacts in exterior frames.
- **Moving ALL Victory helper threads to E-cores** (reloaded `d9232207`): +5 ms/frame (heap-sync and wide refresh helpers become slower on E-cores; only `victory-list` benefits on hybrid CPUs).
- **Re-planning card_steps after global remap refusal** (`VICTORY_REDIRECT_RETRY`, reloaded `378c1cba`): took as long as waiting for flights; instead, check range overlap (`VICTORY_REDIRECT_RANGES`).
- **Bindless host descriptor tables / L2-sized mesh batches / cheaper `v_mul_legacy`** (Wazowsky RX 5700 XT): +4.7 ms / worse barriers / 0 ms.
- **`VICTORY_SEND_BAR=1`** (already in main, off): CPU writes over PCIe BAR took 8-9 ms vs 3 ms on system RAM.

## Ideas & Commits

### Task 10: `VICTORY_PREP_PARTS=1` (env, default OFF)
- **What**: Cheap QPC + per-thread accumulator breakdown emitted 1 line/sec in `run.log`:
  `rec (state, drawIdx, disp, ind, meshEmu) | prep (watch, copies, texUp, heapSync, sweep) | waits (fence, heap, present) | ecl`.
- **Expected**: Identifies the dominant ms slice of `preparing` (43-50 ms) with near-zero overhead when on and zero when off.
- **Measured**: Pending Claude test run.


### Task 11: VIctory-reloaded ports (Biskwit, GPL-3)
- `3f74e50d` **Live switch table (`switch.rs`)**: `@<name>=0|1` in `skip.txt` parsed alongside skip rules.
- `501eca5b` **`VICTORY_TAKE_UNLOCKED` / `@take_unlocked=1`** (LIVE, default OFF): `card_take` skips `CARD_WORK` mutex when `card_ready()`, `card_record` snapshots `befores` once.
- `1a18d539` **`VICTORY_WIDE_WAKE` / `@wide_wake=1`** (LIVE, default OFF): `notify_one` per shareable job in `shadow.rs` instead of `notify_all` thundering herd.
- `85939d35` **`VICTORY_PAGE_MAP_ASIDE` / `@page_map_aside=1`** (LIVE, default OFF): defers `CopyPageMappingsBatchX` behind a page-only queue wait instead of blocking the calling title thread.
- `9f5d9f06` **`VICTORY_PLACE_APART` / `@place_apart=1`**, **`VICTORY_PLACE_LANE` / `@place_lane=1`** (LIVE, default OFF), **`VICTORY_TITLE_AFFINITY=0`** (env): hybrid core pinning (`victory-list` to E-cores, lane to P-core, lift Xbox 6-core affinity mask).

### Task 12: deVIant GPU-side batching & precise barriers (DanShag/deVIant, GPL-3)
- `3b8f54be` **`VICTORY_PLACED_MIRROR` / `@placed_mirror=1`** (LIVE, default OFF): same-list fills after GPU placed copies read the submission-time source through the preamble (`MOST` 12288 -> 32768).
- `a942ccbb` **`VICTORY_PRECISE_BARRIERS` / `@precise_barriers=1`** (LIVE, default OFF): `BarrierNeed::{None, RawOrWaw, WarOrUnknown}` + `uav_dirty`/`work_dirty` tracking (with `HANDOFF.md` `flush_emu_batch` safety guard).
- `f6e369fc` **`VICTORY_INDIRECT_BATCH8` / `@indirect_batch8=1`** (LIVE, default OFF): 8-source 256-thread (`numthreads(256,1,1)` = 4 native GCN wave64s) indirect clamp pass.
- `4569a242` **`VICTORY_MESH_PACKED` / `@mesh_packed=1`** (LIVE, default OFF): `Record::MeshPacked` GPU bump allocator packing up to 192 indirect mesh draws into `out_buf`/`slots[0]` with 1 UAV->SRV transition per wave.

### Task 11 Follow-up (Claude priority request)
- `050071b1` **Main OFF-by-default switches exposed LIVE**: `@port_guard=1` (`VICTORY_PORT_GUARD`, verified RwLock/VIEWS live-safe), `@port_journal=1` (`VICTORY_PORT_JOURNAL`), `@ask_noreset=1` (`VICTORY_ASK_NORESET`), `@ask_spread=1` (`VICTORY_ASK_SPREAD`). Confirmed `OFF_LINE`, `UNDER_MASKS`, `CARD_NEAR`, `PRESENT_OFF_LINE`, `ONE_WALK`, `PRELUDE_OFF_LINE`, `PLAN_ONCE`, `REFRESH_STAMPS`, and `Ahead` index are already ON by default in `main`.
- `0d9a7305` **`VICTORY_PRELUDE_OFFLINE_BATCH` / `@prelude_offline_batch=1`** (LIVE, default OFF): unifies `VICTORY_PRELUDE_BATCH=1` + `VICTORY_PRELUDE_OFF_LINE`, recording pooled batched preludes (including texture uploads & prefill buffers) on `victory-send` instead of blocking the submitting thread.


### Task 13: d4gb/lowend copy ports + CPU-count thread profile
- `237e02e9` **`VICTORY_WATCH_WORDS` / `@watch_words=1`** (LIVE, default OFF): 64-block word-at-a-time clean check (`Blocks::all`) in `watch.rs::guard`.
- `7d391b2d` **`VICTORY_REFRESH_BATCH` / `@refresh_batch=1`** (LIVE, default OFF): amortized `JournalRead` + `pending_any`/`ranged_any` atomic empty flags + pre-`ask_ahead` batched no-op refresh filtering via `wide_chunks` (with deferred `stamp_register` outside the read lock).
- `620f9a69` **`VICTORY_PLACED_TITLE` / `@placed_title=1`** (LIVE, default OFF; optional `VICTORY_PLACED_UNDECLARED=0`): small <=64 KiB title-owned placed copies write title memory at submission without stalling CPU readers for every flight.
- `282adfdc` **`VICTORY_HELPER_PRIORITY` / `@helper_priority=1`** (LIVE, default OFF): raises `victory-heap-sync`, `victory-aside`, `land` pools, and `victory-wide` to `THREAD_PRIORITY_ABOVE_NORMAL` (lowend measured 8.6 -> 9.6 fps & -5.5 ms refreshes on 6-core CPU).
- `ce0821db` **`VICTORY_CLAMP_POOL=1`** (env, default OFF), **`VICTORY_CARD_COPY_TRIM=1`** (env, default OFF), **`VICTORY_POOL_TIGHT` / `@pool_tight=1`** (LIVE, default OFF): 56 KiB pooled clamp/indirect buffers + 65,280 B small card copies (avoids AMD 64 KiB -> 256 KiB VRAM cliff, saving ~1.5 GB VRAM) + tightest-hole texture allocation + in-place `join_ranges`.
- `4ed3c338` **`VICTORY_CPU_PROFILE=1`** (env, default OFF): auto-scales `THIN_THREADS`, `LAND_THREADS`, `MAP_THREADS`, `WIDE_THREADS`, `UNDER_THREADS`, `VIEW_THREADS`, and `DSTORAGE_WORKERS` from logical CPU count (4/6/8/12/16/24+ tiers) when individual env vars are unset.


### Task 15: Project-Echidna (Kachow) CPU-side ports (fauxn9/Project-Echidna, GPL-3)
- `3c02090f` **`VICTORY_GUARD_BATCH` / `@guard_batch=1`** (LIVE, default OFF): guards all view-memory refresh ranges in a submission in one `watch::guard_ahead` batch right after `ask_once` (using `AskingMany`, unstamping `VICTORY_REFRESH_STAMPS` via `j.note`, compatible with `PORT_GUARD` + `PORT_JOURNAL` + `REFRESH_BATCH`).
- `f5bd7392` **`VICTORY_HEAP_PASS_LITE` / `@heap_pass_lite=1`** (LIVE, default OFF): incremental per-copy `SweepRanges` (eliminates 72k-slot full HashMap rebuild every pass!), bitmask `Slots::take_with` (`buffer_slots_to_sweep`), and single-lock `HostList::defer_refreshes` (1 lock instead of ~4,200).
- `e1e34776` **`VICTORY_LAZY_LISTS` / `@lazy_lists=1`** (LIVE, default OFF): submitted command lists release their host list (`None`) until their next `Reset` (Echidna measured median RAM 18,232 -> 17,596 MB, peak 19,636 -> 18,581 MB on 16 GB PC).
- `74dd99a5` **`VICTORY_STAGING_RAM_RESERVE_MB=<MB>`** (env, default `0`): refuses speculative texture staging growth when free physical RAM (`GlobalMemoryStatusEx::ullAvailPhys`) falls below reserve (works standalone even without `VICTORY_RESIDENCY=1`).
- `b888d0a8` **`VICTORY_SECTION_MB=<MB>`** (env, default `0`): splits `XMemAllocatePhysicalPages` into bounded sections (e.g. 16 MiB) + converts `inplace.rs` `sections`/`whole` from `Vec` to `BTreeMap` for O(log N) lookup. **Bonus**: keeps allocations <= 256 MiB single-section when `VICTORY_PORT_CONSTANTS=1` so Renderer Port #1 and `VICTORY_SECTION_MB=16` work together!
- `3dbef091` **`@late_wait_lists=<N>`** (LIVE integer override for `VICTORY_LATE_WAIT_LISTS`, default `256`, clamped `1..=4096`).

### Task 14: NO LIMITS (original optimizations for RX 580 + i5-9600K)
- `0d9a7305` (14a, shipped in Task 11 follow-up) **`VICTORY_PRELUDE_OFFLINE_BATCH` / `@prelude_offline_batch=1`** (LIVE, default OFF): unifies `PRELUDE_BATCH` + `PRELUDE_OFF_LINE` on `victory-send`.
- `5c29362b` (14b) **`VICTORY_SIMD_COPYBACK` / `@simd_copy_back=1`** (LIVE, default OFF): runtime-dispatched 256-bit AVX2 diff/merge/xor (`first_difference_avx2`, `last_difference_avx2`, `merge_piece_avx2`, `card_merge_loop_avx2`, `xor_bytes_avx2`, `back_piece_merge_avx2`) + reusable `thread_local! WAS_SCRATCH` in `shadow.rs` (eliminates heap allocs and accelerates the ~9-10 ms/frame CPU copy-back path by 4-8x on i5-9600K AVX2; verified bit-exact vs scalar via `simd_copy_back_matches_scalar`).
- `70a8f496` (14c) **`VICTORY_STATE_CACHE` / `@state_cache=1`** (LIVE, default OFF): lock-free per-`draw::State` `HostStateCache` caching graphics & compute root slots (CBV/SRV/UAV/descriptor table/root constants up to 32 params, O(1) epoch invalidation), `IASetVertexBuffers`, and `IASetIndexBuffer` with strict invalidation at `reset`, `replay`, `external_compute`, `SetDescriptorHeaps`, root-signature changes, direct emulated mesh root sets, and `rectangles()`.
- `1393fcd7` (14d) **`VICTORY_PORT_ALL_HEAPS=1|2`** (env, default OFF; optional `VICTORY_PORT_MAX_MB`, default `1024`): extends Renderer Port #1 (`OpenExistingHeapFromAddress1` zero-copy) beyond 4 GiB to non-tile-mapped 64-bit section stretches, tracking `CopyPageMappingsBatchX` virtual spans in `port::TILED_RANGES` to strictly exclude tile-mapped ranges (and `title_memory_freeing` any overlap before mapping). Mode `1` keeps large `>= 16 MiB` card buffers in GDDR5 VRAM while putting `< 16 MiB` buffers and all loose windows in place; mode `2` ports `>= 16 MiB` 64-bit buffers too. Also enables `xmem::port_on()` automatically.
- `ad502171` (14e) **`VICTORY_SUBMIT_COALESCE` / `@submit_coalesce=1`** (LIVE, default OFF): exposes upstream submission coalescing (`VICTORY_JOIN_PARTS=8`, up to 8 ready submissions / 48 lists per `Host::submit`) as a live switch.
- `6047f4d0` (unit-test fix) `watch.rs`: made `Blocks::all(a, b)` vacuously true on empty ranges `[a, a)` (caught by `watch::blocks_all_tests`; all 12 targeted `victory-gpu` unit tests pass).

### Task 14 Round 2: NO LIMITS (recording, lookup, descriptor batching, and parallel gather)
- `19af64fb` (R2-1) **`VICTORY_KEEP_DEDUP` / `@keep_dedup=1`** (LIVE, default OFF): deduplicates `HostList::keep()` by raw COM pointer in `Deferred::kept_seen` before `QueryInterface`/`AddRef`/`Vec::push`/`Release`, plus single-lock `HostList::keep_emu_mesh()` (replaces 7 separate locks & QI/AddRef calls per emulated mesh draw).
- `cdca062a` (R2-2) **`VICTORY_SHADOW_MRU` / `@shadow_mru=1`** (LIVE, default OFF): 8-slot span-aware thread-local MRU cache (`(k_start, next_start, e_end)`) in `shadow.rs::lookup()` (replaces exact-`(address, len)` cache misses across the 174 MiB constant ring, VB/IB mega-buffers, and indirect arg buffers without touching the global `BUFFERS` RwLock; verified via `span_mru_tests`).
- `3e1b5205` (R2-3) **`VICTORY_EMU_ARENA` / `@emu_arena=1`** (LIVE, default OFF): reusable flat binding & root-constant arenas (`emu_flat_binds`, `emu_flat_consts`, `emu_batch_scratch`) on `draw::State`, eliminating 10,000+ per-draw `Vec` allocations/frees per frame on RX 580 batched emulated-mesh draws.
- `71e29798` (R2-4) **`VICTORY_DESC_COPY_BATCH` / `@desc_copy_batch=1`** (LIVE, default OFF): stack-buffered `DescCopyBatch` (`[Handle; 64]`) flushing up to 64 `make_listed` descriptor copies in one `ID3D12Device::CopyDescriptors` call per table instead of 1 `CopyDescriptorsSimple(1)` per slot.
- `18422258` (R2-5) **`VICTORY_PARALLEL_GATHER` / `@parallel_gather=1`** (LIVE, default OFF): parallelizes `Batch::gather()` across `runs` on `victory-wide` threads when `runs.len() >= 2` and total steps >= 512 (closes the gap where `one_walk()` bypassed parallel `list_front`, especially strong with `@submit_coalesce=1`).

### Run 1-3 Findings & Diagnostics + GPU Group Fixes
- **Run 1-3 measured (RX 580 + i5-9600K 6c/6t, ~3.5k draws)**: CPU group reliably slashed `preparing` (`48.2 -> 27.9-30.7 ms`), `heap wait` (`17.9 -> 1.2-1.5 ms`), and `heapSync` (`30.8 -> 17.3-18.6 ms`) with 0 visual issues. All 6 CPU cores at 100%, GPU 57 ms (72% busy), frame ~74-79 ms. `VICTORY_CPU_PROFILE=1` rejected (more jitter).
- `6c95dc73` **GPU group safety fixes**: added missing `mark_uav_dirty()` on `ClearUnorderedAccessViewFloat` and `mark_gpu_work()` on `CopyTextureRegion` for `@precise_barriers=1`; clamped `MESH_PACKED_KIND` (`kind == 12`) single-draw `record[0]` to `hdr.w / gblocks` in `SOURCE_8` so single large draws aren't silently dropped.
- `b412c819` **`VICTORY_RESET_REUSE` / `@reset_reuse=1`** (LIVE, default OFF): reuses `draw::State` and `host::Deferred` `Vec`/`HashMap`/`HashSet` heap capacities in place across command list resets.
- **`VICTORY_THREAD_CPU=1`** (env, default OFF) + **`rec_cpu` vs `rec_wait` split** in `VICTORY_PREP_PARTS=1`: 1 line/sec OS per-thread CPU accounting (`GetThreadTimes` + `GetThreadDescription` + `Win32StartAddress` module lookup across `title`, `list`, `submit`, `helpers`, `heapSync`, `pipe`, `drv`, `other` + top 6 threads) and exact OS CPU vs wait/preemption split for `rec`.

### Task 17 — Newest Forks Mine (`forks1202`: Hydra, Drumroll, ReVIctory, VIctory-Fast, Neo, Dark-Victory, AMD-UM, SandBar)
All ports are behind **DEFAULT-OFF** switches (0 shader-cache prefix changes, 0 visual cuts):
- `d0468f78` — **`VICTORY_PATCH_SSE4A=1`** (env, default OFF; Hydra `8321f5f`): 5-byte atomic `cmpxchg16b` SSE2 inline patching for SSE4a `extrq`/`insertq`, multi-region stub allocator, and Intel `zero_through_fault` fallback for `clzero` on write-watch guarded pages. Targets title-thread VEH exception elimination on Intel i5-9600K.
- `f13f23d2` — **`VICTORY_UNWATCHED_CPU=1`** (env, default OFF; Drumroll `5033598`): omits `MEM_WRITE_WATCH` on CPU-only `XMemVirtualAlloc` (`XMEM_CPU` without `PAGE_GRAPHICS_*` bits), reducing kernel write-watch page tracking overhead on title threads.
- `d3582b29` — **`VICTORY_FLIGHT_DEDUP=1`** (env, default OFF; Hydra `68ab149`): per-key in-flight conversion gate in `victory-pipeline::cache` deduplicating concurrent cache misses on the same shader/pipeline key.
- `54a5881a` — **`@lockfree_pools=1`** (`VICTORY_LOCKFREE_POOLS=1`, live, default OFF; ReVIctory `3e5cb1d` + Hydra PR #21): lock-free atomic work-stealing `land::Pool` (epoch + `AtomicUsize`) and atomic `Latch` + early-return `wide_each` in `shadow::Workers`.
- `54a5881a` — **`@shadow_fast_locks=1`** (`VICTORY_SHADOW_FAST_LOCKS=1`, live, default OFF; ReVIctory `3e5cb1d` + Hydra PR #21): moves D3D12 `Shadow` resource creation outside `BUFFERS.write()` in `lookup()`, adds 64-way striped `Shadow::merging` (`MergeLock::Striped`), and expands TLS `FOUND_LARGE` to 4096 slots.
- `72d401fa` — **`@views_fast_key=1`** (`VICTORY_VIEWS_FAST_KEY=1`, live, default OFF; Hydra PR #23): lock-free `kept_raw`/`keep_ref` on single-owner dynamic descriptor slots (skipping per-slot mutex & COM `AddRef`/`Release`), packed `u64` single-lookup `ListViews`, and `RwLock<HashMap<..., AddressHash>>` fast read-lock `PLACED_TEXTURES` (bypassing `Mutex<BTreeMap>` + release-unused `PLACED_RAW` BTreeSet lock/scan).
- `8f3bcb1a` — **`@pso_fast_wait=1`** (`VICTORY_PSO_FAST_WAIT=1`, live, default OFF + env caps `VICTORY_RASTER_WAIT_MS=4`, `VICTORY_COMPUTE_LIVE_WAIT_MS=12`, `VICTORY_SCREEN_LIVE_WAIT_MS=24`, `VICTORY_PIPELINE_BOOT_FRAMES=180`; Hydra `94d147a`): caps mid-gameplay PSO compile stalls after boot frames while preserving full budget for ambient/probe scene-input shaders.
- `630aed23` — **`@drop_noop_refresh=1`** (`VICTORY_DROP_NOOP_REFRESH=1`, live, default OFF; Dark-Victory `4ecf4d9`) + `AddressHash` in `HostList::plan_prelude`: filters unchanged refresh spans in parallel before `ask_ahead()` / `GetWriteWatch`.
- `630aed23` — **`@depth_twin_uav=1`** (`VICTORY_DEPTH_TWIN_UAV=1`, live, default OFF; VIctory-Neo `d533ce6d`): depth-stencil texture UAV barriers wait for both plane twins (`twin_resource` + `twin_plane_resource`), fixing tiled-lighting dark wall block artifacts.

### Run 4 Findings & Task 18 — Accounting Fixes + Structural Recording Optimizations
- **Run 4 measured (RX 580 + i5-9600K 6c/6t, 720p, `victory_simo_145801`)**: All Task 17 + GPU switches visually clean (`@precise_barriers=1` verified clean), 52.8-58.8 ms/frame (17-19 fps at 2.5-3.5k draws; GPU 85-94% busy at 2.2k draws, CPU 89-95% busy across all 6 cores). Found two accounting bugs distorting Run 4 numbers:
  1. **`THREAD_CPU` classifier bug**: `OpenThread(THREAD_QUERY_LIMITED_INFORMATION)` lacked `THREAD_QUERY_INFORMATION`, causing `NtQueryInformationThread(ThreadQuerySetWin32StartAddress = 9)` to fail with `STATUS_ACCESS_DENIED` on every thread (`start = 0`, `module = ""` -> all unnamed title & AMD driver threads landed in `other`, `drv = 0.0`). Also `dstorage N` workers fell into `title` instead of `helpers`.
  2. **`RecState` double-counting bug**: `list::close()` called `prep_parts::flush_local()` before `thin::Recording::run()` computed `rec_sub_ticks()`, zeroing `LOCAL[]` on ~76% of chunks (every chunk ending with `CLOSE`) so `chunk_ticks - 0` double-counted `drawIdx + disp + ind + meshEmu` into `RecState` (true `state` in Run 4 was ~25-27 ms wall, not 57-105 ms).
- **Fixed `VICTORY_THREAD_CPU=1`** (`thread_cpu.rs`): opens threads with `THREAD_QUERY_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION`, expands driver/system DLL matching, classifies `dstorage *` under `helpers`, and appends `helpers=[...]` (top 6 helper roles aggregated by pool: `views`, `records`, `aside`, `wide`, `land`, `under`, `dstorage`, `map`, `uploads`, `meter`) + `drv=[...]` (top 3 driver DLLs).
- **Fixed `VICTORY_PREP_PARTS=1`** (`prep_parts.rs`, `list/thin.rs`, `host.rs`, `draw.rs`): monotonic per-thread `SUB_MONOTONIC` counter prevents mid-chunk `flush_local()` double-counting, plus new `rec parts per frame` line splitting true `state` (`reset`, `closeWait`, `close`, `targets`, `barriers`, `copies`, `other`) and orthogonal draw/bind sub-parts (`tables`, `bindOther`, `emuFlush`, `emuClamp`, `earlyTex`).
- **`@cbv_dedup=1`** (`VICTORY_CBV_DEDUP=1`, LIVE, default OFF): per-list epoch-guarded CBV scratch & descriptor deduplication via thread-local `LIST_CBVS` staging heap + `DescCopyBatch` + `card_steps` alias-slot propagation (`Deferred::cbv_aliases`). Eliminates duplicate `scratch_held`, `Step::Fill` memcpys on `victory-submit`, `CreateConstantBufferView`, `CreateShaderResourceView`, and `CopyDescriptorsSimple(1)` for shared scene/pass CBVs across draws in the same list epoch.
- **`@mesh_multi_ei=1`** (`VICTORY_MESH_MULTI_EI=1`, LIVE, default OFF): defers packed emulated-mesh CS dispatches into `flush_emu_batch` and coalesces consecutive identical-binding packed draws into stride-64 `ExecuteIndirect(N)` on BOTH CS and GFX (with `bounded_limit` bounds guard and `run_len == 1` fallback to stride-20/24), plus per-`State` local dedup for `bind_pipeline`/`keep_emu_mesh` and `state_cache` caching of `cs_ctrl_param`/`cs_meta_uav_param`, with 1-line/sec `draws -> CS/GFX EIs / same-PSO runs` telemetry.

### Run 5 Findings & Task 19 — Deep Dive on `State::tables()`
- **Run 5 measured (RX 580 + i5-9600K 6c/6t, 720p, ~3.5k draws, `victory_simo_155945`)**:
  - `off`: 72.6 ms (13.8 fps) -> `base`: 68.2 ms -> `+cbv_dedup`: **65.4 ms** (prep 38.2 -> **32.4 ms**, submit CPU 42 -> **36 ms**, `tables` 84.6 -> **73.8 ms**, steady-state **60-62.5% hit rate**, **~4,750 hits / 7,600-7,900 total**, **~2.18-2.29 MB/frame** scratch+fill saved, visually clean) -> `+mesh_packed`: **147.2 ms** (GPU wait 0 -> 111 ms, hard regression — **PARKED** on RX 580) -> `+packed+multiEI`: 134.3 ms (CS `1.00 draws/EI`, GFX `1.48 draws/EI`) -> `off again`: 60.8 ms (12 ms warm-up drift — Run 6 requires a 2-min warm hold before Step 1).
  - `THREAD_CPU` is 100% honest (`other = 0.0` every second): `title ~120 ms/f`, `list 90-100`, `helpers ~50` (`views 11.7, aside 9.1, records 9.1, wide 7.8, meter 3.9, dstorage 1.3`), `submit ~40`, `drv 0.0`, `other 0.0`.
  - `rec parts per frame` pinpointed **`tables` (74-110 ms/f summed across list workers)** as the dominant recording cost (`bindOther` 15.6-23.9, `closeWait` 13.1-23.5, `earlyTex` 11.5-23.9, `copies` 10.1-18.3, `other` 3.5-4.8, `reset` 2.7-3.7, `emuClamp` 2.3-4.3, `emuFlush` 2.0-3.4, `close` 0.7-1.3, `targets` 0.4-0.8, `barriers` 0.4-0.6).
- **`tables parts per frame`** (`prep_parts.rs`, `draw.rs`, `descriptor/host.rs`): splits `State::tables()` into 8 disjoint sub-buckets (`direct`, `hash`, `alloc`, `listedHit`, `listedMiss`, `cbv`, `makeAt`, `copyFlush`) plus per-frame counts (`freshHit`, `freshMiss`, `slots`, `listedHit`, `listedMiss`).
- **Upgraded `@cbv_dedup=1` (`HostList::title_epoch`)** (`host.rs`, `host/place.rs`, `draw.rs`): tracks a dedicated `title_epoch` bumped only on title-memory writes (`defer_copy`, `defer`, `place_copy`, `forget`), eliminating false mid-list CBV cache invalidations on texture state transitions/twins (`list.epoch()`).
- **`@frame_view_cache=1`** (`VICTORY_FRAME_VIEW_CACHE=1`, LIVE, default OFF; `descriptor/host.rs`, `descriptor.rs`, `shadow.rs`, `texture.rs`, `tiles.rs`, `host.rs`, `draw.rs`): persists thread-local `ListViews` non-shader-visible staging descriptors (expanded to 16,384 slots) across command lists within the same frame, automatically clearing on frame flip (0 VRAM leak) and on any resource release, late host-copy creation, tiled `first_shown` change, prefill update, in-place shadow release, or idle sweep (`VIEW_CACHE_EPOCH`). Tags `Listed::ready` and `Listed::tabled` with `recording` so every new list still runs `readable()` and `mirror_after()` cleanly.
- **`@table_content_dedup=1`** (`VICTORY_TABLE_CONTENT_DEDUP=1`, LIVE, default OFF; `draw.rs`): content-addressed per-list descriptor-table cache keyed by `(heap_ptr, n, h0, h1, cbv_epoch)` using an upgraded 128-bit `RecordHash` and `title_epoch` guard for CBV tables, reusing dynamic slot ranges and CBV uploads across transient linear ring addresses holding identical descriptors; emits `table_content_dedup per frame` hit-rate telemetry.
- **`THREAD_CPU` driver inventory** (`thread_cpu.rs`): expands `is_driver_or_system_dll` (`amdihk`, `atiu9p`, `atig6`, `dxcore`, `dcomp`, `dwmapi`, `msvcrt`, `msvcp`) and logs a one-time 60-second inventory of all process threads (including 0-tick threads) by `group:module` to prove driver thread presence.

### Task 19 Addendum — v0.2.8 Default-ON Pack + Master Kill Switch
- **v0.2.8 Defaults Pack (36 switches ON by default)** (`switch.rs`, `watch.rs`, `host.rs`, `victory-loader/src/console_insn.rs`, `victory-hle/src/modules/xmem.rs`, `victory-pipeline/src/cache.rs`):
  - **Live CPU group (28):** `page_map_aside`, `take_unlocked`, `port_guard`, `wide_wake`, `place_apart`, `place_lane`, `refresh_batch`, `watch_words`, `guard_batch`, `heap_pass_lite`, `lazy_lists`, `prelude_offline_batch`, `simd_copy_back`, `state_cache`, `submit_coalesce`, `reset_reuse`, `keep_dedup`, `shadow_mru`, `emu_arena`, `desc_copy_batch`, `parallel_gather`, `lockfree_pools`, `shadow_fast_locks`, `views_fast_key`, `pso_fast_wait`, `drop_noop_refresh`, `depth_twin_uav`, `cbv_dedup`.
  - **Live GPU group (5):** `precise_barriers`, `indirect_batch8`, `placed_mirror`, `pool_tight`, `placed_title`.
  - **Startup env (3):** `VICTORY_PATCH_SSE4A`, `VICTORY_UNWATCHED_CPU`, `VICTORY_FLIGHT_DEDUP`.
  - **Stay OFF:** `mesh_packed`, `mesh_multi_ei`, `helper_priority`, `frame_view_cache`, `table_content_dedup` (pending Run 6), `VICTORY_CPU_PROFILE`, `VICTORY_PORT_ALL_HEAPS`, telemetry (`VICTORY_PREP_PARTS`, `VICTORY_THREAD_CPU`).
- **Master kill switch (`VICTORY_FPS_WAVE=0` / live `@fps_wave=0`)**: reverts all 36 defaults to v0.2.7 behaviour in one step while preserving per-flag overrides (`@name=0|1` > `VICTORY_<NAME>=0|1` > `@fps_wave=0|1` > `VICTORY_FPS_WAVE=0` > v0.2.8 default). Startup logs `fps-wave defaults ON (VICTORY_FPS_WAVE=0 to turn off): ...` (or `OFF` when disabled) once in `Host::create()`.
- **Stability fix caught by unit tests (`watch.rs`)**: `title_memory_remapped()` now calls `forget_views()` matching `title_memory_unmapping()` / `title_memory_freed()`, preventing stale `VIEWS` bitmap entries under `port_guard=1` if a remapped address range is later reused as `MEM_WRITE_WATCH`.
