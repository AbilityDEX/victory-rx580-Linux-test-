#!/usr/bin/env bash
# Configure paths for the user's existing OldWolf package and Steam AppID.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${d}{BASH_SOURCE[0]}")/.." && pwd)"
CONFIG_DIR="$HOME/.config/oldwolf-test"
CONFIG="$CONFIG_DIR/config"
GAME="$HOME/gta/GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe"
PROTON="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton"
PACKAGE="$HOME/Downloads/OldWolf-rx580-simo (2)"
COMPAT="$HOME/.local/share/Steam/steamapps/compatdata/2422988101"

[[ -f "$PACKAGE/OldWolf.exe" ]] || { echo "Existing package launcher not found: $PACKAGE/OldWolf.exe" >&2; exit 1; }
[[ -s "$PACKAGE/simo/victory.exe" ]] || { echo "Packaged executable not found: $PACKAGE/simo/victory.exe" >&2; exit 1; }
[[ -f "$GAME" ]] || { read -r -p "Full path to game_scarlett_master.exe: " GAME; }
[[ -f "$GAME" ]] || { echo "Game executable not found: $GAME" >&2; exit 1; }
[[ -x "$PROTON" ]] || { read -r -p "Full path to Proton Experimental's proton script: " PROTON; }
[[ -x "$PROTON" ]] || { echo "Proton not found: $PROTON" >&2; exit 1; }
mkdir -p "$COMPAT" "$CONFIG_DIR"
umask 077
{
  printf 'OLDWOLF_GAME_EXE=%q\n' "$GAME"
  printf 'OLDWOLF_PROTON=%q\n' "$PROTON"
  printf 'OLDWOLF_RUNTIME_DIR=%q\n' "$PACKAGE"
  printf 'OLDWOLF_COMPAT=%q\n' "$COMPAT"
} > "$CONFIG"
chmod 600 "$CONFIG"
for f in "$ROOT"/tools/*.sh; do [[ -f "$f" ]] && chmod +x "$f"; done
echo "Configuration saved: $CONFIG"
echo "Existing Steam AppID compatdata: $COMPAT"
echo "Existing launcher preserved: $PACKAGE/OldWolf.exe"
echo "Build deploys to: $PACKAGE/simo/victory.exe"
echo
echo "No new Steam shortcut is created."
echo "To enable automatic reports from your EXISTING Steam library entry, change"
echo "that entry's Target to /usr/bin/bash and Launch Options to:"
echo "$ROOT/tools/steamdeck-play.sh"
echo "Set Start In to: $ROOT"
echo "The wrapper launches the same packaged OldWolf.exe with Proton Experimental."
