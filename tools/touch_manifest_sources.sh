#!/bin/sh
# tools/touch_manifest_sources.sh [ROOT] -- touch (mtime only) every crates/**/tests/*.rs and
# crates/**/src/*.rs that contains CARGO_MANIFEST_DIR; print the touched paths, one per line.
# Why: env!("CARGO_MANIFEST_DIR") is baked at compile time but cargo's fingerprint ignores the
# path, so a test binary built in another (removed) worktree is reused from the shared target dir.
set -eu
ROOT=${1:-.}
cd "$ROOT"
[ -d crates ] || exit 0
grep -rl --include='*.rs' CARGO_MANIFEST_DIR crates 2>/dev/null | sort | while read -r f; do
  case "$f" in
    */tests/*.rs|*/src/*.rs) touch "$f"; printf '%s\n' "$f" ;;
  esac
done
exit 0
