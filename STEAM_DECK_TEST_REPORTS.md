# Steam Deck OldWolf build, remote play, and automatic test reports

The source checkout and packaged runtime are separate:

- Source checkout: `~/OldWolf-fresh` (Git repository and Rust source)
- Runtime folder: `~/Downloads/OldWolf-rx580-simo (2)/simo/`
- Runtime executable: `~/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe`
- Runtime support files such as `D3D12/` stay alongside that executable.

The build helper compiles from `OldWolf-fresh`, backs up the existing runtime executable, then deploys the new build into the Downloads runtime folder. The Steam launcher runs that deployed copy from its runtime directory.

## One-time setup

```sh
cd ~/OldWolf-fresh
git switch main
git pull --ff-only origin main
chmod +x tools/*.sh
./tools/setup-steamdeck.sh
```

Setup records the game, Proton Experimental, runtime and compatdata paths in `~/.config/oldwolf-test/config` with private permissions. It creates `~/.local/share/applications/oldwolf-steamdeck-test.desktop`.

In Desktop Mode, add that desktop launcher to Steam using **Games → Add a Non-Steam Game → Browse**. If necessary, add `/usr/bin/bash` and set Launch Options to the full path to `~/OldWolf-fresh/tools/steamdeck-play.sh`, Start In to `~/OldWolf-fresh`. Rename it **OldWolf - Test**. This Steam UI step is one-time.

Steam Link can then control the Deck remotely while it is powered on, awake, online, and Remote Play is enabled.

## Normal cycle

Build, update and deploy with:

```sh
~/OldWolf-fresh/tools/build-steamdeck.sh
```

Then press Play on **OldWolf - Test**. The launcher runs `~/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe` through Proton Experimental with the working directory set to `simo/`. When the game exits, logs and system/GPU diagnostics are collected and uploaded to `test-results/<test-id>/` on GitHub. Offline reports stay in `~/OldWolf-test-reports/` and are retried on a later launch.

Git push permission must already be configured. No token is stored. Uploaded reports are public, so review any custom logs before sharing.

## Key paths

- Source: `~/OldWolf-fresh`
- Build output: `~/OldWolf-fresh/target/x86_64-pc-windows-msvc/release/victory.exe`
- Deployed executable: `~/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe`
- Proton Experimental: `~/.local/share/Steam/steamapps/common/Proton - Experimental/proton`
- Known OldWolf compatdata: `~/.local/share/Steam/steamapps/compatdata/2422988101`
