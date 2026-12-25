+++
id = "01MAP5WKNYN6P3C5W93VEP40FG"
title = "`min_sample_time:` takes the shortest time of the converter that is not below it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:11Z"
updated = "2026-12-25T08:43:11Z"
idempotency_key = "plan-1-0-H-152"
aliases = ["plan H-152"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "conformance/quartzite/Q43018*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WFZ2F6KD06ZWNNTG934S"

[[acceptance]]
text = "`min_sample_time: 0.5us` at 42.5 MHz takes 24.5 clocks, at least 570 ns, and the report prints it; 16 us is Q43018 and names 14.9 us as the longest; the shortest time between two samples of one channel is a number of the record; channels 10 to 18 are read as well; both cases of Q43018 and its stub variant run."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 5.1a rule 8.

Red test: conformance/quartzite/Q43018_sample_time_not_in_facet__facet_and_sample_record.

Codes: Q43018.

Rulings: H-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The key `sample_time` of today (items/adc.rs) asks for equality, which no real clock can meet. The guarantee is the charge on the capacitor, so a longer time is right: compare at the fast end of the clock band. ~YZVHDJD (U-074) reads both numbers.
