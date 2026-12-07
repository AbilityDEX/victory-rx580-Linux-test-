# Steam Deck: build, play remotely, and upload test reports

This workflow is for the OldWolf `main` branch. It uses the Deck's existing **Proton Experimental** installation and does not install packages into SteamOS rootfs or require `victory-proton`.

## What is automated

1. `tools/build-steamdeck.sh` fast-forwards the local `main` checkout and builds the Windows `victory.exe` with `cargo xwin`.
2. `tools/steamdeck-play.sh` launches that executable through Proton Experimental.
3. The test wrapper records the process output, game/OldWolf logs, memory/swap, disk space, GPU adapter, kernel GPU/OOM events, source revision, and executable hash.
4. Reports are stored locally in `~/OldWolf-test-reports/`.
5. Every launch retries all reports not yet marked uploaded. If offline or GitHub push authentication fails, reports stay queued locally and are retried on a later launch.

The uploader never stores or requests a GitHub token. Git must already have permission to push to this public repository. Uploaded reports are public.

## One-time setup on the Deck

From the existing checkout at `~/OldWolf-fresh`, run:

```sh
cd ~/OldWolf-fresh
git switch main
git pull --ff-only origin main
chmod +x tools/*.sh
./tools/setup-steamdeck.sh
```

The setup script uses the previously configured game path and Proton Experimental path when they exist. If either is different, it asks for the correct full path. It writes paths to `~/.config/oldwolf-test/config` with private file permissions; no game files or credentials are copied to GitHub.

### Add the Play entry to Steam once

In Desktop Mode, use **Steam → Games → Add a Non-Steam Game → Browse** and add the generated launcher:

`~/.local/share/applications/oldwolf-steamdeck-test.desktop`

If the picker does not accept the desktop file, add `/usr/bin/bash` as the program, set Launch Options to the full path `~/OldWolf-fresh/tools/steamdeck-play.sh` (replace `~` with your actual home path if Steam does not expand it), and set **Start In** to `~/OldWolf-fresh`. Rename the Steam entry **OldWolf - Test**. This is a one-time Steam UI step; Steam's shortcut database is not edited automatically.

Enable Steam Remote Play/Steam Link as usual. The Deck must remain powered on and connected to the internet for remote access. You can launch and test while away using Steam Link.

## Normal test cycle

Build after each source update:

```sh
~/OldWolf-fresh/tools/build-steamdeck.sh
```

Then press **Play** on **OldWolf - Test** in Steam (including through Steam Link). Wait for the game to exit. The wrapper collects the report and attempts to push it to `main` under `test-results/<test-id>/`. No separate upload command is needed.

If you are offline during a test, the report remains on the Deck. On a later launch with connectivity, the uploader retries all pending reports automatically.

## Compatibility paths

The setup configures the game executable, Proton Experimental script, and compatdata directory. Defaults reflect the paths used during earlier OldWolf tests:

- Game: `~/gta/GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe`
- Build: `~/OldWolf-fresh/target/x86_64-pc-windows-msvc/release/victory.exe`
- Proton: `~/.local/share/Steam/steamapps/common/Proton - Experimental/proton`
- Compatdata: `~/.local/share/Steam/steamapps/compatdata/2422988101`

Change them by editing `~/.config/oldwolf-test/config`, or rerun `tools/setup-steamdeck.sh`.

## Report contents and privacy

- Test console output and exit status/duration
- OS/kernel, RAM, swap, home filesystem space, and graphics adapter summary
- Up to 40 recent OldWolf/Victory text logs under the selected compatdata directory (each under 20 MB)
- Filtered kernel GPU/driver/OOM events
- Source commit and SHA-256 of the built executable

The collector excludes environment-variable dumps, credentials, game files, save files, and binary crash dumps. It normalises the home directory in captured text logs where possible. Because the repository is public, **every uploaded report is public**; inspect custom logs before sharing if they may contain private information.

## Troubleshooting

- **Build says cargo-xwin is missing:** install it in your home directory with `cargo install cargo-xwin`; no root access is required.
- **Build says wrong branch/origin:** use the `~/OldWolf-fresh` checkout, ensure its origin is this repository, and switch to `main`.
- **Game does not start:** check the game, Proton, and compatdata paths in `~/.config/oldwolf-test/config`.
- **No report appears on GitHub:** check `~/OldWolf-test-reports/`. Reports remain there until a later launch can push them. Git push authentication must already be configured.
- **Steam Link cannot connect:** Steam Link requires the Deck to be powered on, signed in, online, and available for Remote Play. This is separate from the report uploader.
