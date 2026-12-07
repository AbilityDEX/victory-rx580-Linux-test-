#!/usr/bin/env bash
# Update OldWolf main and build the Windows executable with cargo-xwin.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
REPO_URL="https://github.com/AbilityDEX/victory-rx580-Linux-test-"

if [[ ! -d .git ]]; then
  echo "ERROR: $ROOT is not a Git checkout." >&2
  exit 1
fi
ORIGIN="$(git remote get-url origin 2>/dev/null || true)"
case "$ORIGIN" in
  https://github.com/AbilityDEX/victory-rx580-Linux-test-.git|git@github.com:AbilityDEX/victory-rx580-Linux-test-.git) ;;
  *) echo "ERROR: origin is not the expected OldWolf repository: $ORIGIN" >&2; exit 1 ;;
esac
BRANCH="$(git branch --show-current)"
if [[ "$BRANCH" != main ]]; then
  echo "ERROR: switch this checkout to main before building (currently: $BRANCH)." >&2
  exit 1
fi
if [[ -f "$HOME/.cargo/env" ]]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi
command -v cargo >/dev/null || { echo "ERROR: Rust/Cargo is not installed." >&2; exit 1; }
cargo xwin --version >/dev/null 2>&1 || {
  echo "ERROR: cargo-xwin is missing. Install it in your home directory with: cargo install cargo-xwin" >&2
  exit 1
}
echo "== Updating OldWolf main =="
git fetch origin main
git pull --ff-only origin main
echo "== Building victory.exe for Windows/Proton =="
cargo xwin build --release --locked -p victory --target x86_64-pc-windows-msvc
OUT="$ROOT/target/x86_64-pc-windows-msvc/release/victory.exe"
test -s "$OUT" || { echo "ERROR: build finished without the expected executable: $OUT" >&2; exit 1; }
echo
echo "BUILD SUCCESS"
echo "$OUT"
ls -lh "$OUT"
