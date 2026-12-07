# Steam Deck automatic test reports

Run a test through `tools/steamdeck-test-upload.sh`. The wrapper captures terminal output, system/memory information, a bounded selection of OldWolf compatibility logs, and filtered kernel GPU/OOM events. It commits one timestamped report under `test-results/` on `main`.

## One-time setup

```sh
chmod +x tools/steamdeck-test-upload.sh
```

Ensure Git can push to this repository using your existing Git credential helper. The script does not request, store, or upload a GitHub token. If your OldWolf compatibility ID differs from `2422988101`, set `OLDWOLF_COMPAT` to its directory.

## Run a test

Example using Proton Experimental and previously used OldWolf/game paths (adjust if yours differ):

```sh
OLDWOLF_TEST_LABEL=baseline ./tools/steamdeck-test-upload.sh -- \
  "$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton" run \
  "$HOME/OldWolf-fresh/target/x86_64-pc-windows-msvc/release/victory.exe" \
  run "$HOME/gta/GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe" \
  --console series-x --execute
```

The wrapper waits for the game command to exit and uploads even after a crash/non-zero exit. Each run gets its own folder.

## Report contents and privacy

- Captured test console output
- OS/kernel, RAM, swap, home filesystem space, and graphics adapter summary
- Up to 30 recent OldWolf/Victory text logs under the configured compatdata directory (each under 20 MB)
- Filtered kernel GPU/driver/OOM events

It excludes full environment variables, passwords, tokens, game files, save files, and crash dump binaries. Local home paths are normalised in text logs where possible. **This repository is public, so uploaded reports are public too.** Review custom logs before sharing if they may contain private information.

If GitHub authentication or network access fails, the report remains locally in `~/OldWolf-test-reports/`. The script uses existing Bash/Git/system utilities and installs nothing into SteamOS rootfs.
