+++
id = "01MAP5WM9RYRZVCDS1JWCEPXJ1"
title = "A converter without a trigger converts when it is read"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:11Z"
updated = "2026-12-25T08:43:11Z"
idempotency_key = "plan-1-0-H-153"
aliases = ["plan H-153"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/src/items/sense.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/quartzite-mid/src/body/sense.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "examples/adc_batt/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WKNYN6P3C5W93VEP40FG"

[[links]]
kind = "blocked-by"
target = "01MAP5WKZQEHH2XMM95VQW3Z7M"

[[acceptance]]
text = "`board.adc1.claim(min_sample_time: 0.5us)` in adc_batt starts one conversion at each `batt.read()`, waits for its end and gives the reading; a conversion that does not end in its longest time gives `none`; two channels that are read in turn do not disturb each other; the longest time stands in the driver record."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 5.1a rule 8; 12.1.

Red test: qz::pwm_cases::a_read_starts_one_conversion_and_waits_for_its_end.

Rulings: H-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: SQR1, SMPR1, CR.ADSTART, ISR.EOC, DR. The wait is a loop of under 2 us with a limit, no suspension. ~YZVHDJD (U-074) needs this form: 500 kohm with 100 nF allow one sample in 20.7 ms, a free-running converter takes a million a second.
