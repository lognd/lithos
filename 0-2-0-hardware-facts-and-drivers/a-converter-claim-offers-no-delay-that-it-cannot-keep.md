+++
id = "01MAP5WREAF99AHP1P66RZXY3N"
title = "A converter claim offers no delay that it cannot keep"
type = "bug"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:16Z"
updated = "2027-01-01T03:47:20Z"
idempotency_key = "plan-1-0-H-154"
aliases = ["plan H-154"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "examples/bldc_esc/**", "examples/apogee_fc/**", "examples/grow_node/**"]

[[acceptance]]
text = "`offset:` is gone from the claim, and a program that writes it is refused at the key with the sentence that a sample starts at its trigger; bldc_esc, apogee_fc and grow_node lose `offset: 0ns` and keep their images."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 5.1a rule 8.

Red test: quartzite-front::pwm::an_offset_on_a_converter_claim_is_refused.

Rulings: H-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

`offset: 200ns` is accepted today, stands in the report and changes no byte of the image. A sample at another instant is a compare channel as trigger, which no reference program needs.
