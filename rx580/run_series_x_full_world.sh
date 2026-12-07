#!/usr/bin/env bash
# Clean Series X world-render comparison profile for SteamOS / Proton.
#
# This intentionally does NOT apply the RX 580 memory patches, quality patches,
# or shader skip lists. It keeps the OldWolf runtime and its built-in panel,
# but asks it to render the Series X path with the full scene enabled.
#
# Prerequisites:
#   victory-proton profile add https://github.com/AbilityDEX/victory-rx580-Linux-test-/tree/feature/victory-lite-world-render-test abilitydex-test
#   victory-proton profile abilitydex-test
#   victory-proton victory warm
#
# Usage:
#   ./rx580/run_series_x_full_world.sh
#   VICTORY_OUTPUT=1280x800 ./rx580/run_series_x_full_world.sh
#
set -euo pipefail

if ! command -v victory-proton >/dev/null 2>&1; then
  echo "ERROR: victory-proton is not installed or not on PATH." >&2
  exit 127
fi

# Do not inherit stale tuning from a previous Steam launch or shell.
unset VICTORY_SKIP_FILE VICTORY_SKIP_PIPELINES VICTORY_PATCH
unset VICTORY_MESH_BATCH VICTORY_RELAY VICTORY_CARD_STEPS
unset VICTORY_FILL_TITLE VICTORY_INDIRECT_BATCH VICTORY_MESH_CLAMP_BATCH
unset VICTORY_TITLE_HIGHEST VICTORY_TITLE_PRIORITIES

# Keep this first comparison deliberately conservative. The HUD remains
# enabled, while shader/pass skipping and RX580-specific code patches are off.
export VICTORY_OUTPUT="${VICTORY_OUTPUT:-1280x800}"
export VICTORY_PANEL=1
export VICTORY_AUDIO=off
export VICTORY_PROCESS_PRIORITY=normal

echo "Launching OldWolf-derived runtime in Series X mode."
echo "Full-world comparison: skip lists OFF; byte patches OFF."
echo "Output: ${VICTORY_OUTPUT}"
exec victory-proton run -n --console series-x "$@"
