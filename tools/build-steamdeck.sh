#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${dollar}{BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
RUNTIME_DIR="${dollar}{OLDWOLF_RUNTIME_DIR:-$HOME/Downloads/OldWolf-rx580-simo (2)/simo}"
OUT="$ROOT/target/x86_64-pc-windows-msvc/release/victory.exe"
DEST="$RUNTIME_DIR/victory.exe"
[[ -d .git ]] || { echo "ERROR: $ROOT is not a Git checkout." >&2; exit 1; }
ORIGIN="$(git remote get-url origin 2>/dev/null || true)"
case "$ORIGIN" in
  https://github.com/AbilityDEX/victory-rx580-Linux-test-.git|git@github.com:AbilityDEX/victory-rx580-Linux-test-.git) ;;
  *) echo "ERROR: unexpected Git origin: $ORIGIN" >&2; exit 1 ;;
esac
[[ "$(git branch --show-current)" == main ]] || { echo "ERROR: switch source checkout to main first." >&2; exit 1; }
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"
command -v cargo >/dev/null
cargo xwin --version >/dev/null 2>&1 || { echo "Install cargo-xwin in home: cargo install cargo-xwin" >&2; exit 1; }
git fetch origin main
git pull --ff-only origin main
cargo xwin build --release --locked -p victory --target x86_64-pc-windows-msvc
[[ -s "$OUT" ]] || { echo "Build output missing: $OUT" >&2; exit 1; }
[[ -d "$RUNTIME_DIR" ]] || { echo "Runtime folder missing: $RUNTIME_DIR" >&2; exit 1; }
[[ -f "$RUNTIME_DIR/../OldWolf.exe" ]] || { echo "OldWolf.exe not found beside simo/: $RUNTIME_DIR/../OldWolf.exe" >&2; exit 1; }
TMP="$DEST.new"
install -m 755 "$OUT" "$TMP"
if [[ -s "$DEST" ]]; then cp -p "$DEST" "$DEST.before-$(date -u +%Y%m%dT%H%M%SZ)"; fi
mv -f "$TMP" "$DEST"
echo "BUILD AND DEPLOY SUCCESS"
echo "Updated runtime: $DEST"
echo "Preserved launcher: $RUNTIME_DIR/../OldWolf.exe"
sha256sum "$OUT" "$DEST"
ls -lh "$DEST"
