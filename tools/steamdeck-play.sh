#!/usr/bin/env bash
# Steam target wrapper: captures the existing OldWolf.exe launch without
# creating a second Steam library entry. The packaged OldWolf.exe remains intact.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${d}{BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="${d}{OLDWOLF_CONFIG:-$HOME/.config/oldwolf-test/config}"
[[ -f "$CONFIG" ]] || { echo "Run $ROOT/tools/setup-steamdeck.sh first." >&2; exit 2; }
# shellcheck disable=SC1090
source "$CONFIG"
RUNTIME_DIR="${d}{OLDWOLF_RUNTIME_DIR:-$HOME/Downloads/OldWolf-rx580-simo (2)}"
OLDWOLF_EXE="$RUNTIME_DIR/OldWolf.exe"
PROTON="${d}{OLDWOLF_PROTON:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton}"
STEAM_ROOT="${d}{STEAM_COMPAT_CLIENT_INSTALL_PATH:-$HOME/.local/share/Steam}"
COMPAT="${d}{OLDWOLF_COMPAT:-$HOME/.local/share/Steam/steamapps/compatdata/2422988101}"
[[ -x "$PROTON" ]] || { echo "Proton Experimental not found: $PROTON" >&2; exit 2; }
[[ -s "$OLDWOLF_EXE" ]] || { echo "Existing OldWolf.exe not found: $OLDWOLF_EXE" >&2; exit 2; }
[[ -s "$RUNTIME_DIR/simo/victory.exe" ]] || { echo "Packaged simo/victory.exe missing. Build first." >&2; exit 2; }
mkdir -p "$COMPAT"
export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="$COMPAT"
export OLDWOLF_COMPAT="$COMPAT"
export OLDWOLF_RUNTIME_EXE="$RUNTIME_DIR/simo/victory.exe"
export OLDWOLF_TEST_LABEL="${d}{OLDWOLF_TEST_LABEL:-existing-steam-entry}"
cd "$RUNTIME_DIR"
exec "$ROOT/tools/steamdeck-test-upload.sh" -- "$PROTON" run "$OLDWOLF_EXE"
