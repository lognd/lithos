+++
id = "01MAP555K874RNC06ZGSP6KRM8"
title = "The folded codes are gone, and their cases run under R10213 and R10214"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:23Z"
updated = "2026-12-25T08:30:23Z"
idempotency_key = "plan-1-0-F-080"
aliases = ["plan F-080"]
labels = ["1.0", "area-f"]
scope = ["docs/spec/CODES.md", "docs/spec/lithos/registry/RENUMBER.md", "docs/spec/lithos/03_syntax/3_a_retired_spellings.md", "docs/spec/quartzite/01_core_language", "conformance/quartzite"]

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[links]]
kind = "blocked-by"
target = "01MAP515S0KYSV9J5BQ194DGCT"

[[links]]
kind = "blocked-by"
target = "01MAP5175GXCSH53BK3QR30KY0"

[[links]]
kind = "blocked-by"
target = "01MAP517EC8MTMR8B1YPSG9V6R"

[[acceptance]]
text = "docs/spec/quartzite/1.0/CODES_1_0.tsv lists the 62 numbers as retired, CODES.md says so in their rows, their cases run under R10213 and R10214 and give the same verdicts as before, and no crate knows one of the 62 any more."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: N14-L358; quartzite 2.6; lithos 3.A.

Red test: tools/tests::test_codes_lint::no_active_spelling_code_is_left.

Rulings: F-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Best as one script that reads CODES_1_0.tsv. The order: rows of the table first, then the case files, then CODES.md, then the text.
