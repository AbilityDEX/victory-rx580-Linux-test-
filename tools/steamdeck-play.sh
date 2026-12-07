#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "\${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="\${OLDWOLF_CONFIG:-$HOME/.config/oldwolf-test/config}"
[[ -f "$CONFIG" ]] || { echo "Run $ROOT/tools/setup-steamdeck.sh first." >&2; exit 2; }
source "$CONFIG"
RUNTIME_DIR="\${OLDWOLF_RUNTIME_DIR:-$HOME/Downloads/OldWolf-rx580-simo (2)/simo}"
VICTORY_EXE="$RUNTIME_DIR/victory.exe"
PROTON="\${OLDWOLF_PROTON:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton}"
STEAM_ROOT="\${STEAM_COMPAT_CLIENT_INSTALL_PATH:-$HOME/.local/share/Steam}"
COMPAT="\${OLDWOLF_COMPAT:-$HOME/.local/share/Steam/steamapps/compatdata/2422988101}"
GAME_EXE="\${OLDWOLF_GAME_EXE:-}"
[[ -x "$PROTON" ]] || { echo "Proton Experimental not found: $PROTON" >&2; exit 2; }
[[ -s "$VICTORY_EXE" ]] || { echo "Runtime victory.exe missing; build first." >&2; exit 2; }
[[ -f "$GAME_EXE" ]] || { echo "Game executable not found: $GAME_EXE" >&2; exit 2; }
[[ -d "$RUNTIME_DIR/D3D12" ]] || echo "WARNING: D3D12 support directory not found in $RUNTIME_DIR" >&2
mkdir -p "$COMPAT"
export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="$COMPAT"
export OLDWOLF_COMPAT="$COMPAT"
export OLDWOLF_RUNTIME_EXE="$VICTORY_EXE"
export OLDWOLF_TEST_LABEL="\${OLDWOLF_TEST_LABEL:-steam-play}"
cd "$RUNTIME_DIR"
exec "$ROOT/tools/steamdeck-test-upload.sh" -- "$PROTON" run "$VICTORY_EXE" run "$GAME_EXE" --console series-x --execute
