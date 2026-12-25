+++
id = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"
title = "The limits and supply currents of a part are numbers a rule can compare"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:02Z"
updated = "2026-12-25T08:27:02Z"
idempotency_key = "plan-1-0-U-012"
aliases = ["plan U-012"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/facts.rs", "creates:crates/cuprite/cuprite-board/tests/facts.rs"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "conformance/cuprite/C53123_facet_value_nonpositive/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/facts.rs", "crates/cuprite/cuprite-board/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z0TA1Z1SV94VQ56HYW44"

[[acceptance]]
text = "`operating`, `abs_max` and `i_max` of a pin, of a pair (`pins: [d, s]`) and of a two-terminal part (`v`, `v_r`, `i_f`, `p`), the supply groups and the current of each supply pin in each power state are read for all parts of the ten examples; an `i_max`, `r` or `c` whose upper end is not above zero is C53123 at the value; an unknown key is listed as `unread_key:<part>.<key>`."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3b; 7.3 ratings.

Red test: conformance/cuprite/C53123_facet_value_nonpositive.

Codes: C53123.

Today these sections live only in Facet.text. The stub of C53123 names `theta_jp`, which no rule of 1.0 reads: write the case on `i_max`. A limit may hang on a supply (`hi_from: vdd`): keep the name of that pin.
