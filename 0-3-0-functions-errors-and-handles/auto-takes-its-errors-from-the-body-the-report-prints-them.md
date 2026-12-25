+++
id = "01MAP532T3TFTZY8C2ZWQNX441"
title = "`!auto` takes its errors from the body, the report prints them, and a public function writes its set"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:14Z"
updated = "2026-12-25T08:29:14Z"
idempotency_key = "plan-1-0-E-035"
aliases = ["plan E-035"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/outcome/sets.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-front/tests/error_sets.rs", "conformance/quartzite/Q25811*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP525JJDPYNYFBDCG1R7XTN"

[[links]]
kind = "blocked-by"
target = "01MAP52658TYZZZ3SVS03B5E47"

[[acceptance]]
text = "`fn read_cfg(b: u8) -> u8!auto` that passes on Crc and Timeout is printed `read_cfg -> u8!(Crc | Timeout) [inferred]`; on a `public fn` it is Q25811 with the written set as the edit; the case is full."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 23.1; 15.5.

Red test: conformance/quartzite/Q25811_error_set_inferred_at_boundary.

Codes: Q25811.

A union over the calls, from the leaves up; a cycle of calls is refused before. An inferred set is fine as long as the compiler says what it found. It is refused at a boundary from the first release on, because 1.x could not refuse what 1.0 accepts.
