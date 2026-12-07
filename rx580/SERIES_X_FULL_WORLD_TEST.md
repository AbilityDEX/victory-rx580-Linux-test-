# Series X full-world comparison (Linux / Steam Deck)

This is a diagnostic launch profile for comparing the OldWolf-derived runtime
against the working Victory-Lite Series X world-render path.

## What it changes

- Selects `series-x` instead of the RX 580 launcher's `series-s`.
- Does not set `VICTORY_SKIP_FILE` or `VICTORY_SKIP_PIPELINES`, so the RX 580
  shader/pass skip lists are not loaded by this profile.
- Does not set `VICTORY_PATCH`, so the Windows RX 580 executable byte patches
  are not applied.
- Keeps the in-runtime performance panel enabled with `VICTORY_PANEL=1`.
- Uses a conservative 1280x800 output by default, configurable through
  `VICTORY_OUTPUT`.

This does not port Victory-Lite's renderer into OldWolf. It tests whether the
existing OldWolf-derived runtime can render the full Series X scene when its
Series S console selection, pass skips, and executable patches are removed.
The renderer implementation remains the one in this repository.

## Setup

Install and configure `victory-proton` as described in [LINUX_GUIDE.md](../LINUX_GUIDE.md),
then register this fork/branch as a profile:

```sh
victory-proton profile add https://github.com/AbilityDEX/victory-rx580-Linux-test-/tree/feature/victory-lite-world-render-test abilitydex-test
victory-proton profile abilitydex-test
victory-proton victory warm
```

Run:

```sh
chmod +x rx580/run_series_x_full_world.sh
./rx580/run_series_x_full_world.sh
```

Optional output override:

```sh
VICTORY_OUTPUT=1280x720 ./rx580/run_series_x_full_world.sh
```

## Important

- This is a controlled diagnostic profile, not a performance preset.
- Full rendering may be slower or use more memory than the RX 580 skip-list
  configuration. Close other memory-heavy applications and save work first.
- The old launcher’s Windows Forms trainer is not launched on Linux by this
  script. The runtime's built-in D3D12 panel is enabled.
- The script does not modify game files, caches, or persistent settings.
- A successful start does not prove visual correctness; inspect the world,
  log, frame pacing, and stability before drawing conclusions.
