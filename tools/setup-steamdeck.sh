#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "\${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG_DIR="$HOME/.config/oldwolf-test"
CONFIG="$CONFIG_DIR/config"
mkdir -p "$CONFIG_DIR" "$HOME/.local/share/applications"
GAME="$HOME/gta/GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe"
PROTON="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton"
RUNTIME="$HOME/Downloads/OldWolf-rx580-simo (2)/simo"
COMPAT="$HOME/.local/share/Steam/steamapps/compatdata/2422988101"
[[ -f "$GAME" ]] || { read -r -p "Full path to game_scarlett_master.exe: " GAME; }
[[ -f "$GAME" ]] || { echo "Game executable not found: $GAME" >&2; exit 1; }
[[ -x "$PROTON" ]] || { read -r -p "Full path to Proton Experimental proton script: " PROTON; }
[[ -x "$PROTON" ]] || { echo "Proton not found: $PROTON" >&2; exit 1; }
[[ -d "$RUNTIME" ]] || { read -r -p "Full path to OldWolf simo runtime directory: " RUNTIME; }
[[ -s "$RUNTIME/victory.exe" ]] || { echo "Runtime directory must contain victory.exe: $RUNTIME" >&2; exit 1; }
if [[ ! -d "$COMPAT" ]]; then
 FOUND=""
 for d in "$HOME"/.local/share/Steam/steamapps/compatdata/*; do
  [[ -d "$d/pfx/drive_c/users/steamuser/AppData/Local/OldWolf/logs" ]] && FOUND="$d"
 done
 [[ -n "$FOUND" ]] && COMPAT="$FOUND"
fi
mkdir -p "$COMPAT"
umask 077
{
 printf 'OLDWOLF_GAME_EXE=%q\n' "$GAME"
 printf 'OLDWOLF_PROTON=%q\n' "$PROTON"
 printf 'OLDWOLF_RUNTIME_DIR=%q\n' "$RUNTIME"
 printf 'OLDWOLF_COMPAT=%q\n' "$COMPAT"
} > "$CONFIG"
chmod 600 "$CONFIG"
for f in "$ROOT"/tools/*.sh; do [[ -f "$f" ]] && chmod +x "$f"; done
DESKTOP="$HOME/.local/share/applications/oldwolf-steamdeck-test.desktop"
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=OldWolf (automatic test + GitHub logs)
Comment=Launch the Downloads OldWolf runtime and upload diagnostics
Exec=/usr/bin/bash "$ROOT/tools/steamdeck-play.sh"
Path=$ROOT
Terminal=true
Categories=Game;
EOF
chmod 644 "$DESKTOP"
echo "Setup complete."
echo "Source checkout: $ROOT"
echo "Runtime executable: $RUNTIME/victory.exe"
echo "Steam launcher: $DESKTOP"
echo "Add the launcher to Steam once in Desktop Mode; rename it OldWolf - Test."
echo "Build and deploy with: $ROOT/tools/build-steamdeck.sh"
