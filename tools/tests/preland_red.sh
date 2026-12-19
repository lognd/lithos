#!/bin/sh
# Red tests: preland.sh must fail closed. Usage: sh tools/tests/preland_red.sh [--e2e]
set -u
ROOT=$(cd "$(dirname "$0")/../.." && pwd); cd "$ROOT" || exit 2
T=$(mktemp -d "${TMPDIR:-/tmp}/preland_red.XXXXXX"); bad=0
expect() { # name, want_rc_nonzero(1), grep-pattern, file
  if [ "$2" -eq 0 ]; then echo "RED-FAIL $1: script exited 0"; bad=1
  elif ! grep -q "$3" "$4"; then echo "RED-FAIL $1: pattern '$3' absent"; bad=1
  else echo "red-ok   $1"; fi
}
# 1. a planned step that never ran must not yield PASS
PRELAND_SELFTEST_DROP=links sh tools/preland.sh --fast >"$T/o1" 2>&1; rc=$?
expect dropped_step $rc 'PRELAND FAIL .*not_run=1' "$T/o1"
# 2. a failing cargo fmt must show FAIL fmt and exit nonzero (shim first on PATH)
mkdir "$T/shim"; printf '#!/bin/sh\n[ "$1" = fmt ] && exit 1\nexec "$REAL_CARGO" "$@"\n' >"$T/shim/cargo"
chmod +x "$T/shim/cargo"; REAL_CARGO=$(command -v cargo)
REAL_CARGO=$REAL_CARGO PATH="$T/shim:$PATH" sh tools/preland.sh --fast >"$T/o2" 2>&1; rc=$?
expect failing_fmt $rc '^FAIL fmt ' "$T/o2"
# 3. a missing python is a FAIL, not a skip
PATH_NOPY=$(printf '%s' "$PATH" | tr ':' '\n' | grep -vi python | paste -sd: -)
PATH="$PATH_NOPY" sh tools/preland.sh --fast >"$T/o3" 2>&1; rc=$?
expect missing_tool $rc 'tool_missing python' "$T/o3"
# 4. (slow, --e2e) the real E26 failure: example drifts from the conformance fixture
if [ "${1:-}" = --e2e ]; then
  F=examples/bldc_esc/pkgs/lib.example/facets.cupp
  sh tools/preland.sh >"$T/g0" 2>&1 || { echo "RED-FAIL baseline is not green; fix first"; bad=1; }
  cp "$F" "$T/facets.bak"; trap 'cp "$T/facets.bak" "$ROOT/$F"' EXIT
  printf '\n// drift\n' >>"$F"
  sh tools/preland.sh >"$T/o4" 2>&1; rc=$?
  cp "$T/facets.bak" "$F"; git diff --quiet -- "$F" || { echo "RED-FAIL restore"; bad=1; }
  expect fixture_drift $rc '^FAIL nextest ' "$T/o4"
  grep -q 'the_esc_packages_equal_the_conformance_fixtures' "$T/o4" \
    || { echo "RED-FAIL drift not named by the byte-equality test"; bad=1; }
  grep -q '^PASS clippy ' "$T/o4" || { echo "RED-FAIL clippy line missing (steps must keep going)"; bad=1; }
fi
[ "$bad" -eq 0 ] && echo "preland red tests: all failed closed as required" || exit 1
