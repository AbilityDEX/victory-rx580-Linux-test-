#!/usr/bin/env bash
# Add this script to Steam as a Non-Steam Game. It launches OldWolf through
# Proton Experimental and wraps the run in the report/queue uploader.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="${OLDWOLF_CONFIG:-$HOME/.config/oldwolf-test/config}"
if [[ ! -f "$CONFIG" ]]; then
  echo "OldWolf test config not found: $CONFIG" >&2
  echo "Run: $ROOT/tools/setup-steamdeck.sh" >&2
  exit 2
fi
# shellcheck disable=SC1090
source "$CONFIG"
VICTORY_EXE="$ROOT/target/x86_64-pc-windows-msvc/release/victory.exe"
PROTON="${OLDWOLF_PROTON:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton}"
STEAM_ROOT="${STEAM_COMPAT_CLIENT_INSTALL_PATH:-$HOME/.local/share/Steam}"
COMPAT="${OLDWOLF_COMPAT:-$HOME/.local/share/Steam/steamapps/compatdata/2422988101}"
GAME_EXE="${OLDWOLF_GAME_EXE:-}"
[[ -x "$PROTON" ]] || { echo "Proton Experimental not found: $PROTON" >&2; exit 2; }
[[ -s "$VICTORY_EXE" ]] || { echo "victory.exe not found. Build first: $ROOT/tools/build-steamdeck.sh" >&2; exit 2; }
[[ -f "$GAME_EXE" ]] || { echo "Game executable not found: $GAME_EXE" >&2; exit 2; }
mkdir -p "$COMPAT"
export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="$COMPAT"
export OLDWOLF_COMPAT="$COMPAT"
export OLDWOLF_TEST_LABEL="${OLDWOLF_TEST_LABEL:-steam-play}"
exec "$ROOT/tools/steamdeck-test-upload.sh" -- \
  "$PROTON" run "$VICTORY_EXE" run "$GAME_EXE" --console series-x --execute
