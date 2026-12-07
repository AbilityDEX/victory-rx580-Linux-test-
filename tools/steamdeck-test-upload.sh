#!/usr/bin/env bash
# Capture a test, retain it locally, and retry all pending GitHub uploads.
# Usage: steamdeck-test-upload.sh -- COMMAND [ARG ...]
set -Eeuo pipefail
REPO_URL="${OLDWOLF_REPO_URL:-git@github.com:AbilityDEX/victory-rx580-Linux-test-.git}"
COMPAT="${OLDWOLF_COMPAT:-$HOME/.local/share/Steam/steamapps/compatdata/2422988101}"
LABEL="${OLDWOLF_TEST_LABEL:-manual}"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
ID="$STAMP-$(cat /proc/sys/kernel/random/uuid | cut -c1-8)"
ROOT="$HOME/OldWolf-test-reports"
REPORT="$ROOT/$ID"
CLONE="$HOME/.cache/oldwolf-log-uploader/repo"
SCRIPT_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$REPORT" "$ROOT" "$(dirname "$CLONE")"

if [[ "${1:-}" != "--" || "$#" -lt 2 ]]; then
  echo "Usage: $0 -- COMMAND [ARG ...]" >&2
  exit 2
fi
shift
START_EPOCH="$(date +%s)"
echo "OldWolf test $ID started. Close the game normally to collect and upload diagnostics."
set +e
"$@" 2>&1 | tee "$REPORT/test-console.log"
TEST_EXIT=${PIPESTATUS[0]}
set -e
FINISH_EPOCH="$(date +%s)"

{
  echo "test_id=$ID"
  echo "label=$LABEL"
  echo "started_utc=$STAMP"
  echo "finished_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "duration_seconds=$((FINISH_EPOCH - START_EPOCH))"
  echo "exit_code=$TEST_EXIT"
  echo "source_commit=$(git -C "$SCRIPT_ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
  echo "kernel=$(uname -srmo)"
  grep -E '^(NAME|VERSION|PRETTY_NAME)=' /etc/os-release 2>/dev/null || true
  echo
  free -h
  echo
  swapon --show
  echo
  df -h "$HOME"
  echo
  lspci -nnk 2>/dev/null | grep -A4 -Ei 'VGA|3D|Display' || true
} > "$REPORT/system-summary.txt" 2>&1
RUNTIME_EXE="${OLDWOLF_RUNTIME_EXE:-$HOME/Downloads/OldWolf-rx580-simo (2)/simo/victory.exe}"
if [[ -s "$RUNTIME_EXE" ]]; then
  { echo "runtime_executable=$RUNTIME_EXE"; sha256sum "$RUNTIME_EXE"; } > "$REPORT/victory-exe-sha256.txt" 2>&1 || true
else
  echo "Runtime executable not found: $RUNTIME_EXE" > "$REPORT/victory-exe-sha256.txt"
fi

if [[ -d "$COMPAT" ]]; then
  mkdir -p "$REPORT/oldwolf-logs"
  find "$COMPAT" -type f -newermt "@$START_EPOCH" \( -iname 'run.log' -o -iname 'crashes.log' -o -iname '*.crash.log' -o -iname 'steam-*.log' -o -iname 'victory*.log' \) -size -20M -printf '%T@ %p\n' 2>/dev/null |
    sort -nr | head -n 40 | while read -r _ file; do
      [[ -f "$file" ]] || continue
      relative="${file#"$COMPAT"/}"
      safe="$(printf '%s' "$relative" | sed 's#[^A-Za-z0-9._/-]#_#g')"
      mkdir -p "$REPORT/oldwolf-logs/$(dirname "$safe")"
      cp -- "$file" "$REPORT/oldwolf-logs/$safe"
    done
else
  printf 'Compatdata directory not found: %s\n' "$COMPAT" > "$REPORT/compatdata-not-found.txt"
fi

journalctl -k -b --no-pager -n 500 2>/dev/null |
  grep -Ei 'amdgpu|gpu|vulkan|vkd3d|oom|out of memory|killed process|hang|reset|fault' |
  tail -n 250 > "$REPORT/kernel-gpu-events.txt" || true
HOME_SED="$(printf '%s' "$HOME" | sed 's/[&|]/\\&/g')"
find "$REPORT" -type f \( -name '*.log' -o -name '*.txt' \) -print0 |
  while IFS= read -r -d '' file; do
    sed -i "s|$HOME_SED|\$HOME|g" "$file" 2>/dev/null || true
  done
find "$REPORT" -type f -size +20M -delete
touch "$REPORT/.upload-ready"
touch "$REPORT/.upload-ready"
echo "Report saved locally: $REPORT"

# Serialise uploads so simultaneous launches cannot corrupt the shared clone.
exec 9>"$ROOT/.upload.lock"
flock 9
if [[ ! -d "$CLONE/.git" ]]; then
  rm -rf "$CLONE"
  if ! git clone --depth 1 "$REPO_URL" "$CLONE"; then
    echo "GitHub unavailable/authentication not configured; report queued locally." >&2
    exit "$TEST_EXIT"
  fi
fi
git -C "$CLONE" remote set-url origin "$REPO_URL"
if ! git -C "$CLONE" fetch origin main; then
  echo "GitHub unavailable; report queued for the next launch." >&2
  exit "$TEST_EXIT"
fi
git -C "$CLONE" checkout -B main origin/main

PENDING=()
while IFS= read -r -d '' dir; do
  id="${dir##*/}"
  [[ -f "$dir/.upload-ready" ]] || continue
  [[ -f "$ROOT/.uploaded-$id" ]] && continue
  [[ -f "$dir/.upload-ready" ]] || continue
  PENDING+=("$dir")
done < <(find "$ROOT" -mindepth 1 -maxdepth 1 -type d -print0 | sort -z)

if (("${#PENDING[@]}" == 0)); then
  echo "No queued reports to upload."
  exit "$TEST_EXIT"
fi
for dir in "${PENDING[@]}"; do
  id="${dir##*/}"
  dest="$CLONE/test-results/$id"
  mkdir -p "$dest"
  cp -a "$dir/." "$dest/"
done
git -C "$CLONE" add test-results
if git -C "$CLONE" diff --cached --quiet; then
  echo "No new report content to commit."
else
  if ! git -C "$CLONE" -c user.name="Steam Deck Test Uploader" -c user.email="actions@users.noreply.github.com" commit -m "Add Steam Deck test report batch"; then
    echo "Could not commit reports; they remain queued locally." >&2
    exit "$TEST_EXIT"
  fi
fi
if git -C "$CLONE" push origin HEAD:main; then
  for dir in "${PENDING[@]}"; do
    id="${dir##*/}"
    : > "$ROOT/.uploaded-$id"
    echo "Uploaded: https://github.com/AbilityDEX/victory-rx580-Linux-test-/tree/main/test-results/$id"
  done
else
  echo "Upload failed; all reports remain queued for the next launch." >&2
fi
exit "$TEST_EXIT"
