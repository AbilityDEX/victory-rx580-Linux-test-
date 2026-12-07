#!/usr/bin/env bash
# Wrap the existing OldWolf.exe launch; no duplicate Steam entry is needed.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="${OLDWOLF_CONFIG:-$HOME/.config/oldwolf-test/config}"
[[ -f "$CONFIG" ]] || { echo "Run $ROOT/tools/setup-steamdeck.sh first." >&2; exit 2; }
# shellcheck disable=SC1090
source "$CONFIG"
PACKAGE="${OLDWOLF_RUNTIME_DIR:-$HOME/Downloads/OldWolf-rx580-simo (2)}"
OLDWOLF_EXE="$PACKAGE/OldWolf.exe"
PROTON="${OLDWOLF_PROTON:-$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/proton}"
STEAM_ROOT="${STEAM_COMPAT_CLIENT_INSTALL_PATH:-$HOME/.local/share/Steam}"
COMPAT="${OLDWOLF_COMPAT:-$HOME/.local/share/Steam/steamapps/compatdata/2422988101}"
[[ -x "$PROTON" ]] || { echo "Proton Experimental not found: $PROTON" >&2; exit 2; }
[[ -s "$OLDWOLF_EXE" ]] || { echo "Existing OldWolf.exe not found: $OLDWOLF_EXE" >&2; exit 2; }
[[ -s "$PACKAGE/simo/victory.exe" ]] || { echo "Packaged simo/victory.exe missing. Build first." >&2; exit 2; }
mkdir -p "$COMPAT"
export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="$COMPAT"
export OLDWOLF_COMPAT="$COMPAT"
export OLDWOLF_RUNTIME_EXE="$PACKAGE/simo/victory.exe"
export OLDWOLF_TEST_LABEL="${OLDWOLF_TEST_LABEL:-existing-steam-entry}"
cd "$PACKAGE"
exec "$ROOT/tools/steamdeck-test-upload.sh" -- "$PROTON" run "$OLDWOLF_EXE"
