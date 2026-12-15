+++
id = "01M9W2PWK6ECGSYSQZYEZ5QADW"
title = "W3: adc1 take, ADC-released task, D5 clock from facet state run, D8 SenseChain structure"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01M9VS89NNTMV1SQWRPCZ5VG5N"
reporter = "logandapp"
created = "2026-12-15T05:27:22Z"
updated = "2026-12-15T10:06:08Z"
scope = ["crates/quartzite/**", "crates/cuprite/**", "conformance/**", "examples/bldc_esc/**", "docs/spec/**"]

[[links]]
kind = "blocked-by"
target = "01M9VVKJ66C04KTJBVD6698J3F"

[[acceptance]]
text = "Given the shipped bldc_esc, when qz build runs, then it passes the adc1 take and stops at the next unbuilt construct"
bound = true
+++
