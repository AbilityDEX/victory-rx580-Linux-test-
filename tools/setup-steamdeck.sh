#!/usr/bin/env bash
# Configure paths and prepare the Steam-launchable OldWolf test wrapper.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG_DIR="$HOME/.config/oldwolf-test"
CONFIG="$CONFIG_DIR/config"
mkdir -p "$CONFIG_DIR" "$HOME/.local/share/applications" "$ROOT/tools"
DEFAULT_GAME="$HOME/gta/GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe"
DEFAULT_PROTON="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton"
DEFAULT_COMPAT="$HOME/.local/share/Steam/steamapps/compatdata/2422988101"

echo "OldWolf Steam Deck test setup"
echo "Repository: $ROOT"
GAME="$DEFAULT_GAME"
if [[ ! -f "$GAME" ]]; then
  GAME=""
fi
if [[ -z "$GAME" ]]; then
  read -r -p "Full path to your game_scarlett_master.exe: " GAME
fi
[[ -f "$GAME" ]] || { echo "ERROR: game executable not found: $GAME" >&2; exit 1; }

PROTON="$DEFAULT_PROTON"
if [[ ! -x "$PROTON" ]]; then
  read -r -p "Full path to Proton Experimental's proton script: " PROTON
fi
[[ -x "$PROTON" ]] || { echo "ERROR: Proton executable not found: $PROTON" >&2; exit 1; }

COMPAT="$DEFAULT_COMPAT"
# Prefer the known OldWolf compatdata if it exists; otherwise look for an
# existing prefix containing OldWolf logs and use the most recently touched.
if [[ ! -d "$COMPAT" ]]; then
  FOUND=""
  for d in "$HOME"/.local/share/Steam/steamapps/compatdata/*; do
    [[ -d "$d/pfx/drive_c/users/steamuser/AppData/Local/OldWolf/logs" ]] || continue
    FOUND="$d"
  done
  [[ -n "$FOUND" ]] && COMPAT="$FOUND"
fi
mkdir -p "$COMPAT"
umask 077
{
  printf 'OLDWOLF_GAME_EXE=%q\n' "$GAME"
  printf 'OLDWOLF_PROTON=%q\n' "$PROTON"
  printf 'OLDWOLF_COMPAT=%q\n' "$COMPAT"
} > "$CONFIG"
chmod 600 "$CONFIG"

for f in "$ROOT/tools/build-steamdeck.sh" "$ROOT/tools/steamdeck-test-upload.sh" "$ROOT/tools/steamdeck-play.sh" "$ROOT/tools/setup-steamdeck.sh"; do
  [[ -f "$f" ]] && chmod +x "$f"
done

DESKTOP="$HOME/.local/share/applications/oldwolf-steamdeck-test.desktop"
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=OldWolf (automatic test + GitHub logs)
Comment=Run OldWolf through Proton Experimental and upload diagnostics on exit
Exec=/usr/bin/bash "$ROOT/tools/steamdeck-play.sh"
Path=$ROOT
Terminal=true
Categories=Game;
EOF
chmod 644 "$DESKTOP"

echo
echo "SETUP COMPLETE"
echo "Game:    $GAME"
echo "Proton:  $PROTON"
echo "Prefix:  $COMPAT"
echo "Config:  $CONFIG (private, mode 600)"
echo
echo "Next: add this launcher to Steam once:"
echo "  $DESKTOP"
echo "In Desktop Mode open Steam > Games > Add a Non-Steam Game > Browse."
echo "If the file picker hides .desktop files, add /usr/bin/bash as the program,"
echo "then set Launch Options to: $ROOT/tools/steamdeck-play.sh"
echo "Set Start In to: $ROOT"
echo "After adding it, rename the Steam entry to 'OldWolf - Test'."
echo
echo "Build with: $ROOT/tools/build-steamdeck.sh"
echo "Then press Play on 'OldWolf - Test'. Closing the game triggers log capture"
echo "and an upload attempt. Failed/offline uploads remain queued for the next run."
