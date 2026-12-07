#!/usr/bin/env bash
# Run a Steam Deck test command, collect diagnostics, and commit the report to main.
# Usage: ./tools/steamdeck-test-upload.sh -- COMMAND [ARG ...]
set -Eeuo pipefail
REPO_URL="$(printenv OLDWOLF_REPO_URL || printf '%s' 'https://github.com/AbilityDEX/victory-rx580-Linux-test-.git')"
COMPAT="$(printenv OLDWOLF_COMPAT || printf '%s' "$HOME/.local/share/Steam/steamapps/compatdata/2422988101")"
LABEL="$(printenv OLDWOLF_TEST_LABEL || printf '%s' manual)"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
ID="$STAMP-$(cat /proc/sys/kernel/random/uuid | cut -c1-8)"
ROOT="$HOME/OldWolf-test-reports"
REPORT="$ROOT/$ID"
CLONE="$HOME/.cache/oldwolf-log-uploader/repo"
mkdir -p "$REPORT" "$(dirname "$CLONE")"
if [[ "$(printf '%s' "${1:-}")" != "--" || "$#" -lt 2 ]]; then
  echo "Usage: $0 -- COMMAND [ARG ...]" >&2
  exit 2
fi
shift
set +e
"$@" 2>&1 | tee "$REPORT/test-console.log"
TEST_EXIT=${PIPESTATUS[0]}
set -e
{
  echo "test_id=$ID"
  echo "label=$LABEL"
  echo "started_utc=$STAMP"
  echo "finished_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "exit_code=$TEST_EXIT"
  echo "kernel=$(uname -srmo)"
  grep -E '^(NAME|VERSION|PRETTY_NAME)=' /etc/os-release 2>/dev/null
  echo
  free -h
  echo
  swapon --show
  echo
  df -h "$HOME"
  echo
  lspci -nnk 2>/dev/null | grep -A4 -Ei 'VGA|3D|Display' || true
} > "$REPORT/system-summary.txt" 2>&1
if [[ -d "$COMPAT" ]]; then
  mkdir -p "$REPORT/oldwolf-logs"
  find "$COMPAT" -type f \( -iname 'run.log' -o -iname 'crashes.log' -o -iname '*.crash.log' -o -iname 'steam-*.log' -o -iname 'victory*.log' \) -size -20M -printf '%T@ %p\n' 2>/dev/null |
    sort -nr | head -n 30 | while read -r _ file; do
      [[ -f "$file" ]] || continue
      safe="$(printf '%s' "$file" | sed 's#^.*/compatdata/#compatdata/#; s#[^A-Za-z0-9._/-]#_#g')"
      mkdir -p "$REPORT/oldwolf-logs/$(dirname "$safe")"
      cp -- "$file" "$REPORT/oldwolf-logs/$safe"
    done
else
  printf 'Compatdata directory not found: %s\n' "$COMPAT" > "$REPORT/compatdata-not-found.txt"
fi
journalctl -k -b --no-pager -n 300 2>/dev/null |
  grep -Ei 'amdgpu|gpu|vulkan|vkd3d|oom|out of memory|killed process|hang|reset|fault' |
  tail -n 200 > "$REPORT/kernel-gpu-events.txt" || true
find "$REPORT" -type f \( -name '*.log' -o -name '*.txt' \) -print0 |
  while IFS= read -r -d '' file; do
    sed -i "s|$HOME|\$HOME|g" "$file" 2>/dev/null || true
  done
find "$REPORT" -type f -size +20M -delete
if [[ ! -d "$CLONE/.git" ]]; then
  rm -rf "$CLONE"
  git clone --depth 1 "$REPO_URL" "$CLONE" || {
    echo "GitHub clone failed. Configure Git push authentication first." >&2
    exit "$TEST_EXIT"
  }
fi
git -C "$CLONE" fetch origin main
git -C "$CLONE" checkout -B main origin/main
DEST="$CLONE/test-results/$ID"
mkdir -p "$DEST"
cp -a "$REPORT/." "$DEST/"
git -C "$CLONE" add "test-results/$ID"
if git -C "$CLONE" -c user.name="Steam Deck Test Uploader" -c user.email="actions@users.noreply.github.com" commit -m "Add Steam Deck test report $ID"; then
  if git -C "$CLONE" push origin HEAD:main; then
    echo "Uploaded: https://github.com/AbilityDEX/victory-rx580-Linux-test-/tree/main/test-results/$ID"
  else
    echo "Upload failed; report remains at $REPORT" >&2
  fi
fi
exit "$TEST_EXIT"
