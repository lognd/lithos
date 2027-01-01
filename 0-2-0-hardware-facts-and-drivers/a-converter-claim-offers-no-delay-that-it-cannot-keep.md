+++
id = "01MAP5WREAF99AHP1P66RZXY3N"
title = "A converter claim offers no delay that it cannot keep"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:16Z"
updated = "2027-01-01T04:22:59Z"
idempotency_key = "plan-1-0-H-154"
aliases = ["plan H-154"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "examples/bldc_esc/**", "examples/apogee_fc/**", "examples/grow_node/**", "conformance/lithos/R25001_narrowing_without_mode__pid_error_too_wide/accept/src/main.qz", "conformance/lithos/R25001_narrowing_without_mode__pid_error_too_wide/refuse/src/main.qz", "conformance/lithos/T50405_fidelity_requirement_unmet/accept/firmware/esc.qz", "conformance/lithos/T50405_fidelity_requirement_unmet/refuse/firmware/esc.qz", "conformance/lithos/T50407_b2b_mismatch/accept/firmware/esc.qz", "conformance/lithos/T50407_b2b_mismatch/refuse/firmware/esc.qz", "conformance/lithos/T50805_lowering_field_missing/accept/firmware/esc.qz", "conformance/lithos/T50805_lowering_field_missing/refuse/firmware/esc.qz", "conformance/lithos/differential/qz_g1_noclaims/a/firmware/esc.qz", "conformance/lithos/differential/qz_g1_noclaims/b/firmware/esc.qz", "conformance/lithos/differential/qz_g1_rename/a/firmware/esc.qz", "conformance/lithos/differential/qz_g1_rename/b/firmware/esc.qz", "conformance/quartzite/Q03301_route_none__adc_trigger_no_route/accept/src/main.qz", "conformance/quartzite/Q03301_route_none__adc_trigger_no_route/card.md", "conformance/quartzite/Q03301_route_none__adc_trigger_no_route/refuse/src/main.qz", "conformance/quartzite/Q03306_vector_unknown__adc_trigger_event_unknown/accept/src/main.qz", "conformance/quartzite/Q03306_vector_unknown__adc_trigger_event_unknown/card.md", "conformance/quartzite/Q03306_vector_unknown__adc_trigger_event_unknown/refuse/src/main.qz", "conformance/quartzite/Q43018_sample_time_not_in_facet/accept/src/main.qz", "conformance/quartzite/Q43018_sample_time_not_in_facet/card.md", "conformance/quartzite/Q43018_sample_time_not_in_facet/refuse/src/main.qz", "conformance/quartzite/_examples/valid/app_g_112.qz", "conformance/quartzite/_examples/valid/s05_025.qz", "crates/quartzite/quartzite-front/tests/diag.rs", "docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md", "docs/spec/quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md", "docs/spec/quartzite/08_appendices/app_a_sugar_cheat_sheet.md", "docs/spec/quartzite/08_appendices/app_g_worked_examples.md", "docs/spec/quartzite/cards/CARDS.md", "conformance/quartzite/Q43018_sample_time_not_in_facet/expect.toml"]

[[acceptance]]
text = "`offset:` is gone from the claim, and a program that writes it is refused at the key with the sentence that a sample starts at its trigger; bldc_esc, apogee_fc and grow_node lose `offset: 0ns` and keep their images."
bound = true
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 5.1a rule 8.

Red test: quartzite-front::pwm::an_offset_on_a_converter_claim_is_refused.

Rulings: H-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

`offset: 200ns` is accepted today, stands in the report and changes no byte of the image. A sample at another instant is a compare channel as trigger, which no reference program needs.
