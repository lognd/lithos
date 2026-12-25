+++
id = "01MA5DM1P1M94ECBXEB1P3DTNK"
title = "galena 6.3 state: FSM others row, zero-width counter, debounce and mem init bounds (audit B RG1, N14-L700..N14-L702)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAGJJYZH1G1E3HJ7D7DYQ"
reporter = "logandapp"
created = "2026-12-18T20:31:13Z"
updated = "2026-12-25T06:45:42Z"
labels = ["creates:conformance/galena/G22305_debounce_time_nonpositive/**", "creates:conformance/galena/G60303_mem_init_length_mismatch/**", "creates:conformance/galena/G60303_mem_init_length_mismatch__*/**", "creates:conformance/galena/G60304_mem_init_value_out_of_range/**", "creates:conformance/galena/reports/fsm_*/**", "creates:conformance/galena/reports/debounce_*/**", "creates:changelog.d/01MA5DM1P1M94ECBXEB1P3DTNK.changed.md", "creates:conformance/galena/G60304_mem_init_value_out_of_range__*/**"]
scope = ["docs/spec/galena/6_3_module_inst_state_protocols.md", "conformance/galena/G22305_debounce_time_nonpositive/**", "conformance/galena/G60303_mem_init_length_mismatch/**", "conformance/galena/G60303_mem_init_length_mismatch__*/**", "conformance/galena/G60304_mem_init_value_out_of_range/**", "conformance/galena/reports/fsm_*/**", "conformance/galena/reports/debounce_*/**", "changelog.d/01MA5DM1P1M94ECBXEB1P3DTNK.changed.md", "conformance/galena/G60304_mem_init_value_out_of_range__*/**"]

[[acceptance]]
text = "6.3 states the others-to-reset rule for every encoding, the zero-width counter and positive debounce time (G22305 debounce_time_nonpositive), and the mem init length and range refusals (G60303, G60304); corpus cases written; codes_lint, codes_index, link, ascii, keywords, gates and grammar gates pass; conformance_lint fails only on unregistered_code G22305, G60303, G60304 until RF registers them"
bound = true
+++
