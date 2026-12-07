# Steam Deck OldWolf build, existing Steam entry, and automatic reports

## Preserve the existing Downloads package

The Rust source checkout and Steam runtime package are separate:

- Source checkout: `~/OldWolf-fresh`
- Existing package: `~/Downloads/OldWolf-rx580-simo (2)/`
- Existing Steam launcher: `~/Downloads/OldWolf-rx580-simo (2)/OldWolf.exe`
- Runtime executable replaced by each build: `~/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe`
- Runtime support files (including `simo/D3D12/`) remain in place.

The build script compiles the current OldWolf source and atomically deploys the result to the existing package's `simo/victory.exe`. It makes a timestamped backup of the previous `victory.exe`. It does not replace `OldWolf.exe`, remove support files, or create another Steam library entry.

## One-time setup

From the existing source checkout:

```sh
cd ~/OldWolf-fresh
git switch main
git pull --ff-only origin main
chmod +x tools/*.sh
./tools/setup-steamdeck.sh
```

The setup script checks the existing package, Proton Experimental, game path, and known Steam compatdata AppID `2422988101`. It stores these local paths in `~/.config/oldwolf-test/config` with private permissions. It does not create a new Steam shortcut.

## Automatic reporting from the existing Steam library entry

To capture the game automatically without creating a duplicate entry, make a one-time adjustment to the **existing OldWolf Steam entry**:

- Target: `/usr/bin/bash`
- Launch Options: full path to `~/OldWolf-fresh/tools/steamdeck-play.sh` (use `/home/deck/OldWolf-fresh/tools/steamdeck-play.sh` if Steam does not expand `~`)
- Start In: `/home/deck/OldWolf-fresh`

Keep the same Steam library entry and its existing AppID/compatdata (`2422988101`). The wrapper then launches the original `OldWolf.exe` from the Downloads package through Proton Experimental and waits for it to exit. The packaged launcher and its UI remain the actual application being run; the wrapper only surrounds the launch to collect diagnostics.

Steam Link continues to control that same Steam entry remotely. The Deck must be powered on, awake, online, and available for Remote Play.

## Normal cycle

After I push source changes, run:

```sh
~/OldWolf-fresh/tools/build-steamdeck.sh
```

This fast-forwards source `main`, builds with `cargo xwin`, backs up the current packaged `simo/victory.exe`, and deploys the new executable to the Downloads package.

Then press Play on the **existing OldWolf entry** (including through Steam Link). When OldWolf exits, the wrapper collects the console output, relevant OldWolf/Victory text logs, system memory/swap/disk details, GPU adapter summary, filtered kernel GPU/OOM events, source revision, and executable hash. It attempts to upload the report to `test-results/<test-id>/` on this repository's `main`.

Reports are also retained locally in `~/OldWolf-test-reports/`. If offline or GitHub push authentication is unavailable, reports remain queued and are retried on the next captured launch.

## Known paths

- Source checkout: `~/OldWolf-fresh`
- Build output: `~/OldWolf-fresh/target/x86_64-pc-windows-msvc/release/victory.exe`
- Existing Steam package: `~/Downloads/OldWolf-rx580-simo (2)`
- Packaged executable: `~/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe`
- Packaged launcher: `~/Downloads/OldWolf-rx580-simo (2)/OldWolf.exe`
- Proton Experimental: `~/.local/share/Steam/steamapps/common/Proton - Experimental/proton`
- Existing Steam compatdata: `~/.local/share/Steam/steamapps/compatdata/2422988101`

## GitHub authentication and report privacy

The uploader uses existing Git credentials and does not store or request a token. Git push permission must already be configured. Reports uploaded to this public repository are public; review custom log content before sharing. The collector does not upload game files, save files, environment dumps, or binary crash dumps.
