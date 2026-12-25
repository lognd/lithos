+++
id = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"
title = "Regulator, diode, transistor, ADC, amplifier and leakage facts of a part are read as numbers"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:05Z"
updated = "2026-12-25T08:27:05Z"
idempotency_key = "plan-1-0-U-013"
aliases = ["plan U-013"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/facts.rs", "creates:crates/cuprite/cuprite-board/tests/facts.rs"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/transfer.rs", "crates/cuprite/cuprite-board/src/one_shot_solve.rs", "crates/cuprite/cuprite-board/src/facts.rs", "crates/cuprite/cuprite-board/tests/facts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z0TA1Z1SV94VQ56HYW44"

[[acceptance]]
text = "tps63001drcr gives 3.220..=3.366 V, 800 mA and eta 0.85..=0.95; led_green_0603 gives 1.8..=2.1 V at 1 mA; fet_40v_2m5 gives 62 nC and a threshold of 1.2..=2.2 V; the `adc` row of the G474 gives 12 bits and 5 pF; an unknown key of these sections is refused with its name and place, not skipped."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3b regulator, models, switching, adc, csa.

Red test: cuprite-board::facts::the_regulator_led_fet_and_adc_of_the_examples_read_as_numbers.

transfer.rs already takes `adc` and `csa` apart (adc_row, csa_row) and one_shot_solve.rs takes `switching` apart by searching text (values_of): move both here, do not write a third reader.
