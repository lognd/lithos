+++
id = "01MA44X3AR1HHFG93CJR892N2C"
title = "LC1: corpus a/ b/ golden.txt for qz_g1_rename and qz_g1_noclaims"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-18T08:39:38Z"
updated = "2026-12-25T06:44:11Z"
scope = ["conformance/lithos/differential/qz_g1_rename/**", "conformance/lithos/differential/qz_g1_noclaims/**", "crates/lithos/lithos-conformance/tests/differential.rs", "docs/notes/LC1_GAPS.md", "changelog.d/01MA44X3AR1HHFG93CJR892N2C.added.md", "tools/conformance_lint.py", "tools/tests/test_conformance_lint.py", "design/caps/lithos.grmb"]

[[acceptance]]
text = "Given the qz_g1_rename and qz_g1_noclaims case dirs, when lithos-conformance tests run, then both load a plan from a/ and b/ with a golden.txt line per member, a fake lithos exiting 3 fails each case, and the real stub lithos reports them as a failed check not a skip; status stays stub"
bound = true
+++

LC1 of docs/notes/LITHOS_CHECK_TICKET_BRIEFS.md. G.1 workspace decision in docs/notes/LC1_GAPS.md.
