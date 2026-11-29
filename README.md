# victory-rx580: simo-rx580 branch

This branch is **Simo's (@Nharzallah) fork of VIctory** (SimLauncher source, as received 2026-11-28) with RX 580 changes on top. The main work is Simo's. VIctory itself is by Marvisak and contributors. License: GPL-3.0-or-later.

**Not stable yet.** Tested on one PC only (RX 580 8 GB, i5-9600K, 32 GB RAM, Windows 10):

- The GPU can hang (Windows driver reset) after 5 to 22 minutes, often in fights and shootings. One run froze the whole PC and needed a reboot. Save your work before you start it.
- Freezes of 5 to 7 seconds were seen in the last test, cause not known yet.
- Textures can be missing, and there are stutters when new areas load.
- About 20 GB of RAM in use.

No game files are included and none will be. You need your own copy.

## Stretched meshes near NPCs

Fixed here by settings, no code change (2026-11-29):

| Settings | Meshes near NPCs | Card busy | Frame time |
|---|---|---|---|
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=2` | stretched | 96% | 156 ms (720p) |
| `VICTORY_RELAY=1` | clean | 62 to 65% | 206 ms (720p) |
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=0` | clean | 64% | 226 ms (720p) |
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=0 VICTORY_FILL_TITLE=1` | clean | 86% | 202 ms (1080p) |
| **`VICTORY_RELAY=2 VICTORY_CARD_STEPS=2 VICTORY_FILL_TITLE=1`** | clean so far | 95% | 175 ms (1080p) |

Medians at 3,800 to 4,400 draws, one RX 580, one session each, scenes not identical, some sessions were being recorded: take the numbers as rough. The cause is the constant fills done on the card (`VICTORY_CARD_STEPS`): about 3,300 of them a frame, with `VICTORY_FILL_TITLE=1` only 0 to 220 are left. "Clean so far" is one session of 9 minutes.

## Running it

`rx580/run_rx580.ps1` has all the settings used in the last test (PowerShell, not as administrator). Build first, put `D3D12Core.dll` in a `D3D12` folder next to `victory.exe`, then:

```powershell
.\rx580\run_rx580.ps1 -GameDir D:\path\to\game
```

That is the configuration behind the last row above (5 to 9 fps at 1080p output, 2/3 render scale). It turns sun shadows, sound decoding and many quality settings off; see the switches at the top of the file. The quality patches follow ToLIManl/VIctory-Hydra's engine.rs.

## What is on top of Simo's source

| Change | Switch |
|---|---|
| Emulated mesh draws go through the batched indirect clamp | `VICTORY_MESH_CLAMP_BATCH=0` to turn off |
| Skip intro movies, audio decoding off | `VICTORY_SKIP_MOVIES=1`, `VICTORY_AUDIO=off` |
| Barrier and flag fixes meant against GPU hangs (hangs still happen) | `VICTORY_COPY_DEST_FIX`, `VICTORY_CARD_STEPS_SRV`, `VICTORY_MESH_BATCH_SYNC` |
| One-frame draw breakdown | `VICTORY_DRAW_MAP=<file>` |
| Intel iGPU frame generation experiment, tears at low fps, not continued | `VICTORY_IGPU_FG`, `VICTORY_IGPU_FG_FLOW` |
| Agility SDK exports and in-memory byte patches (from LilBigJP/ztrx-ps5-save-import) | `VICTORY_PATCH` |

Some parts are ported from other VIctory forks; see the commit messages and code comments.

`SimLauncher.ps1.ref` is Simo's launcher script, kept as a reference. It is not a runnable package in this branch.

---

# SimLauncher Core (Source Code)

Rust workspace for `SimLauncherCore.exe`, licensed under **GNU GPL-3.0-or-later** (see [LICENSE](LICENSE)).

## Build Requirements

- Windows 10/11 (x86_64)
- Rust toolchain specified in [rust-toolchain.toml](rust-toolchain.toml) (`stable`, edition 2024)
- MSVC C++ build tools (`link.exe`)

## Build Release Binary

```powershell
cargo build --release
Copy-Item .\target\release\victory.exe ..\bin\SimLauncherCore.exe -Force
```

## Run Tests

```powershell
cargo test -p victory-loader --lib resolution
cargo test -p victory-gpu --lib igpu_fg::tests
cargo test -p victory-gpu --lib panel::tests
cargo test -p victory-hle --lib lifecycle
```
