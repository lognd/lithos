+++
id = "01MAP55RPFTSDQVQ9J5YAG6XJQ"
title = "A fault of the tool is one sentence without a code, and no code of this area that was cut is left"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:42Z"
updated = "2026-12-25T08:30:42Z"
idempotency_key = "plan-1-0-B-133"
aliases = ["plan B-133"]
labels = ["1.0", "area-b"]
scope = ["docs/spec/CODES.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/**", "crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/qz/src/report.rs", "conformance/quartzite/Q82*/**", "conformance/quartzite/Q84*/**", "conformance/quartzite/Q88*/**", "conformance/quartzite/Q89*/**", "conformance/quartzite/Q92*/**", "conformance/quartzite/Q94*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP53CAVF0HR41SWCX3MRT37"

[[links]]
kind = "blocked-by"
target = "01MAP548ESWKEW2XRXVWRK92HC"

[[links]]
kind = "blocked-by"
target = "01MAP54TTMB18SMYAP3MJWZ5CB"

[[links]]
kind = "blocked-by"
target = "01MAP54V49CJ3WFHPWWRMHA02N"

[[acceptance]]
text = "A broken image, object or record ends with `defect of the tool`, what was found, where to send it, and exit 3. The 28 codes of this area that are not in 1.0 have their tier in CODES.md, stand in no crate and have no stub case; what they checked is a test of the crates."
bound = false
+++

Part of: The back end is frozen with nothing left over.

Rules: 32; lithos 10.1.

Red test: qz::cli::a_defect_of_the_tool_has_no_code.

Rulings: B-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

QZ_TEST_INJECT=corrupt_image makes one. The linker raises Q84424 for its own faults and Q88007 for code in a memory that does not run it. N14-L522 says that a failed self check prints no code. The list is CODES_1_0.tsv of area B.
