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
