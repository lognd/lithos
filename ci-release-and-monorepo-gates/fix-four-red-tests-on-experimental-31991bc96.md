+++
id = "01MA67MTXENVHH3X640DN1R9V6"
title = "Fix four red tests on experimental 31991bc96"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
class = "expedite"
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-19T04:06:02Z"
updated = "2026-12-25T06:46:50Z"
scope = ["crates/quartzite/quartzite-front/tests/diag.rs", "crates/regolith/regolith-diag/src/registry.rs", "conformance/cuprite/C53120_refdes_conflict__declared_accept/**", "conformance/quartzite/_fixtures/sensor_board_b/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "crates/quartzite/qz/tests/wp_r_findings.rs"]

[[acceptance]]
text = "quartzite-front diag every_user_diagnostic test passes (R25009, Q25511 literal type names)"
bound = true

[[acceptance]]
text = "cuprite-board corpus C53120 declared_accept expects the true column"
bound = true

[[acceptance]]
text = "sensor_board_b carry resealed with the current facets.cupp hash"
bound = true

[[acceptance]]
text = "regolith-diag messages_carry_no_internal_notes passes (Q25505 decision links stripped)"
bound = true

[[acceptance]]
text = "full nextest workspace green"
bound = true
+++
