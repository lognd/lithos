+++
id = "01MAP4ZQJNCRQTQ8FAANQQA7JE"
title = "A regulator that cannot make its output from its input is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:25Z"
updated = "2026-12-25T08:27:25Z"
idempotency_key = "plan-1-0-U-057"
aliases = ["plan U-057"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/regulator.rs"]
scope = ["conformance/cuprite/C53116_regulator_envelope/**", "examples/*/pkgs/*/facets.cupp", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/regulator.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6FQP981D508JG67W2EY"

[[acceptance]]
text = "A 3.3 V linear part with 250 mV dropout on a 3.0 V cell, a 12 V buck on a 10 V input and a boost with its input above its output are C53116 with the numbers; tps63001drcr on 3.0..=4.2 V passes as `buck_boost`; a written output capacitance below the stated minimum is refused, an unwritten one is an open row."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 7.10; 7.3b regulator.

Red test: conformance/cuprite/C53116_regulator_envelope.

Codes: C53116.

Rulings: U-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Kinds: linear, buck, boost, buck_boost; respell `kind: switching` in the part files. The text tests a dropout for every kind (defect 10) and reads `load below i_max` as `the supply comes up` (defect 11): claim neither.
