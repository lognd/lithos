#!/bin/sh
# tools/preland.sh -- run what CI runs (.github/workflows/ci.yml), in CI order, fail closed.
#   sh tools/preland.sh [--fast | --full] [--stop-first] [--all-gates]
#   --fast   spec-only change: msrv, python gates, fmt
#   (none)   fast + clippy, doc, nextest (full workspace), conformance lint
#   --full   default + workflows, typos, reference, deny, shear (every blocking CI step except coverage)
# One PASS/FAIL line per step. Exit 0 only when every planned step ran and passed. A missing
# tool is a FAIL, never a skip. NA is used only for the grammar gate (see grammar_applies).
# Keep the command lines identical to ci.yml; tools/tests/test_preland_matches_ci.py checks it.
set -u

MODE=default
STOP=0
ALLGATES=0
for a in "$@"; do
  case "$a" in
    --fast) MODE=fast ;;
    --full) MODE=full ;;
    --stop-first) STOP=1 ;;
    --all-gates) ALLGATES=1 ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
    *) echo "preland: unknown argument $a" >&2; exit 2 ;;
  esac
done

DONE=0
LOCKED=0
LOCK=
LOGD=
on_exit() {
  if [ "$LOCKED" = 1 ] && [ -n "$LOCK" ]; then rm -rf "$LOCK" 2>/dev/null; fi
  if [ "$DONE" != 1 ]; then
    echo "PRELAND FAIL incomplete: aborted before a verdict (mode=$MODE)" >&2
    exit 1
  fi
}
trap on_exit EXIT
trap 'exit 130' INT TERM HUP

die() { echo "PRELAND FAIL $*" >&2; exit 1; }

# ---- workspace root: the checkout that holds this script (worktree-safe) ----
is_root() {
  [ -f "$1/rust-toolchain.toml" ] && [ -f "$1/frob.toml" ] && [ -f "$1/Cargo.toml" ] \
    && grep -q '^\[workspace\]' "$1/Cargo.toml"
}
ROOT=$(cd "$(dirname "$0")/.." 2>/dev/null && pwd)
if ! is_root "$ROOT"; then
  ROOT=$(git rev-parse --show-toplevel 2>/dev/null || true)
  while [ -n "$ROOT" ] && [ "$ROOT" != / ] && ! is_root "$ROOT"; do ROOT=$(dirname "$ROOT"); done
fi
[ -n "$ROOT" ] && is_root "$ROOT" || die "no workspace root (need rust-toolchain.toml, frob.toml, [workspace])"
cd "$ROOT" || die "cannot cd to $ROOT"

# ---- env block (project instructions, native Windows ARM64) ----
CHANNEL=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)
[ -n "$CHANNEL" ] || die "no channel in rust-toolchain.toml"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) WIN=1 ;; *) WIN=0 ;; esac
ARCH=${PROCESSOR_ARCHITEW6432:-${PROCESSOR_ARCHITECTURE:-}}
unset RUSTFLAGS RUSTC_WRAPPER CARGO_INCREMENTAL
if [ "$WIN" = 1 ] && [ "$ARCH" = ARM64 ]; then
  export CARGO_BUILD_JOBS=2
  export RUSTUP_TOOLCHAIN="$CHANNEL-aarch64-pc-windows-msvc"
  export CARGO_TARGET_DIR=C:/lt_arm64
  export CARGO_PROFILE_DEV_DEBUG=line-tables-only
  ENVNOTE="native arm64 block"
elif [ "$WIN" = 1 ]; then
  ENVNOTE="NOTE windows $ARCH is not a gate host; env block not applied"
else
  export CARGO_INCREMENTAL=0
  ENVNOTE="linux, toolchain from rust-toolchain.toml"
fi

# ---- python >= 3.11 (the Windows python3 Store stub fails this probe and is skipped over) ----
PY=
for c in python3 python; do
  if "$c" -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else 1)' >/dev/null 2>&1; then PY=$c; break; fi
done

LOGD=$(mktemp -d "${TMPDIR:-/tmp}/preland.XXXXXX") || die "no temp dir"
PLAN=$LOGD/plan
RES=$LOGD/results
: >"$PLAN"; : >"$RES"
NAS=0

add() { printf '%s %s\n' "$1" "$2" >>"$PLAN"; }
need_py() { [ -n "$PY" ] || { echo "tool_missing python>=3.11 (python3 may be the Store stub)"; exit 1; }; }
need_cargo_tool() {  # $1 = subcommand (nextest, deny, shear)
  cargo "$1" --version >/dev/null 2>&1 || { echo "tool_missing cargo-$1 (cargo install cargo-$1 --locked)"; exit 1; }
}
need_uvx() { command -v uvx >/dev/null 2>&1 || { echo "tool_missing uvx (install uv)"; exit 1; }; }

# ---- step bodies; each runs in a subshell with set -e, cwd = $ROOT ----
s_env() {
  echo "root=$ROOT"; echo "env: $ENVNOTE"
  command -v cargo >/dev/null 2>&1 || { echo "tool_missing cargo"; exit 1; }
  rv=$(rustc -V 2>&1) || { echo "rustc not runnable (toolchain missing?): $rv"; exit 1; }
  echo "rustc: $rv"
  case "$rv" in *"rustc $CHANNEL "*) ;; *) echo "rustc is not the pinned $CHANNEL"; exit 1 ;; esac
  case "${RUSTUP_TOOLCHAIN:-}" in
    *x86_64*) if [ "$ARCH" = ARM64 ]; then echo "x86_64 toolchain on ARM64 (never mix artifacts)"; exit 1; fi ;;
  esac
  echo "target_dir=${CARGO_TARGET_DIR:-<default>}"
}
s_msrv() {
  channel=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)
  msrv=$(sed -n 's/^rust-version *= *"\(.*\)"/\1/p' Cargo.toml)
  case "$channel" in
    "$msrv"|"$msrv".*) ;;
    *) echo "rust-version $msrv differs from toolchain $channel; add an MSRV job" >&2; exit 1 ;;
  esac
}
s_codes() { need_py; "$PY" -I tools/codes_lint.py docs/spec; "$PY" -I tools/codes_index.py check docs/spec; }
s_ascii_keywords() { need_py; "$PY" -I tools/ascii_check.py docs/spec; "$PY" -I tools/keywords_check.py docs/spec; }
s_links() { need_py; "$PY" -I tools/link_check.py docs/spec; }
s_reference_grammar() { need_py; "$PY" -I tools/reference_grammar.py docs/spec; }
s_reference() { need_py; "$PY" -I tools/reference_checks.py docs/spec; }
s_layer_lint() { need_py; "$PY" -I tools/layer_lint.py; "$PY" -I tools/layer_lint.py --model design/model.grmb; }
s_gpl_root_lock() { if grep -n 'lithos-sim-simavr' Cargo.lock; then exit 1; fi; }
s_tool_tests() {
  need_py
  "$PY" -I -m unittest discover -s "$PWD/tools/tests"
  "$PY" -I -m unittest discover -s "$PWD/tools/grammar/tests"
}
s_corpus_lint() { need_py; "$PY" -I tools/gates.py docs/spec --conformance conformance --allow-missing -v; }
s_grammar_gate() {
  need_py
  "$PY" -I tools/grammar/check_grammar.py docs/spec --corpus conformance \
    --baseline tools/grammar/baseline.tsv --quiet
}
s_fmt() { cargo fmt --all --check; }
s_clippy() { cargo clippy --workspace --all-targets --locked -- -D warnings; }
s_doc() { RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked; }
s_nextest() {
  need_cargo_tool nextest
  # mtime only: drop stale baked CARGO_MANIFEST_DIR paths (binaries from other worktrees)
  sh tools/touch_manifest_sources.sh .
  cargo nextest run --profile ci --workspace --locked
}
s_deny() { need_cargo_tool deny; cargo deny --locked check; }
s_shear() { need_cargo_tool shear; cargo shear; }
s_conformance_lint() {
  if [ -d conformance ]; then cargo run --locked -q -p lithos-conformance -- lint conformance; fi
}
s_workflows() {
  need_uvx
  uvx --from actionlint-py==1.7.12.25 actionlint
  uvx zizmor==1.33.1 --offline .github
}
s_typos() { need_uvx; uvx typos==1.50.3; }

# ---- grammar gate applicability; any doubt means it applies ----
grammar_applies() {
  [ "$ALLGATES" = 1 ] && return 0
  base=$(git merge-base HEAD experimental 2>/dev/null) \
    || base=$(git merge-base HEAD origin/experimental 2>/dev/null) || return 0
  changed=$( { git diff --name-only "$base" && git ls-files --others --exclude-standard; } 2>/dev/null) || return 0
  printf '%s\n' "$changed" | grep -E '^(docs/spec/|conformance/|tools/grammar/)' >/dev/null
}

# ---- plan (CI order: workflows, docs, spec, rust) ----
add env s_env
[ "$MODE" = full ] && { add workflows s_workflows; add typos s_typos; }
add msrv s_msrv
add codes s_codes
add ascii_keywords s_ascii_keywords
add links s_links
add reference_grammar s_reference_grammar
add layer_lint s_layer_lint
add gpl_root_lock s_gpl_root_lock
add tool_tests s_tool_tests
add corpus_lint s_corpus_lint
if grammar_applies; then
  add grammar_gate s_grammar_gate
else
  NAS=1
  printf 'NA   %-22s no change under docs/spec, conformance or tools/grammar vs experimental\n' grammar_gate
fi
[ "$MODE" = full ] && add reference s_reference
add fmt s_fmt
if [ "$MODE" != fast ]; then
  add clippy s_clippy
  add doc s_doc
  add nextest s_nextest
  [ "$MODE" = full ] && { add deny s_deny; add shear s_shear; }
  add conformance_lint s_conformance_lint
fi

# ---- one cargo process at a time (shared target dir) ----
LOCK="${CARGO_TARGET_DIR:-$ROOT/target}.preland.lock"
waited=0
until mkdir "$LOCK" 2>/dev/null; do
  holder=$(cat "$LOCK/pid" 2>/dev/null || true)
  if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$LOCK"; continue; fi
  [ "$waited" -ge "${PRELAND_LOCK_WAIT:-900}" ] && die "build lock $LOCK held by pid ${holder:-?} for ${waited}s"
  [ "$waited" -eq 0 ] && echo "waiting for build lock $LOCK (pid ${holder:-?})"
  sleep 5; waited=$((waited + 5))
done
LOCKED=1
echo $$ >"$LOCK/pid"

# ---- run ----
run_step() {
  name=$1; fn=$2; log=$LOGD/$name.log
  t0=$(date +%s)
  ( set -e; cd "$ROOT"; "$fn" ) >"$log" 2>&1
  rc=$?
  el=$(( $(date +%s) - t0 ))
  if [ "$rc" -eq 0 ]; then st=PASS; else st=FAIL; fi
  printf '%s %s\n' "$name" "$st" >>"$RES"
  printf '%-4s %-22s %5ss\n' "$st" "$name" "$el"
  if [ "$rc" -ne 0 ]; then
    echo "---- $name rc=$rc, last 40 lines (full log $log)"
    tail -n 40 "$log"
    echo "----"
  fi
  return "$rc"
}

echo "preland mode=$MODE root=$ROOT"
while read -r name fn; do
  # Test hook for the red tests only: pretend a planned step was lost. Its absence from results
  # must make the verdict FAIL.
  [ "${PRELAND_SELFTEST_DROP:-}" = "$name" ] && continue
  if ! run_step "$name" "$fn" && [ "$STOP" = 1 ]; then break; fi
done <"$PLAN"

# ---- verdict: success needs every planned step run and passed ----
planned=$(grep -c . "$PLAN")
ran=$(grep -c . "$RES")
pass=$(grep -c ' PASS$' "$RES")
fail=$(grep -c ' FAIL$' "$RES")
DONE=1
if [ "$fail" -eq 0 ] && [ "$ran" -eq "$planned" ] && [ "$pass" -eq "$planned" ] && [ "$planned" -gt 0 ]; then
  echo "PRELAND PASS mode=$MODE steps=$pass/$planned na=$NAS logs=$LOGD"
  exit 0
fi
echo "PRELAND FAIL mode=$MODE passed=$pass failed=$fail not_run=$((planned - ran)) planned=$planned na=$NAS logs=$LOGD"
exit 1
