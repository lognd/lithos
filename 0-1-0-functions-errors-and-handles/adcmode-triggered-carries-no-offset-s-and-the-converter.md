+++
id = "01MB7R6QN3Q6VR64831F9AE935"
title = "AdcMode::Triggered carries no offset_s and the converter report prints no offset line"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2027-01-01T04:30:22Z"
updated = "2027-01-01T17:19:01Z"
scope = ["crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/qz/tests/pwm_cases.rs"]

[[acceptance]]
text = "Given a triggered converter claim, when qz reports it, then no offset field exists in AdcMode::Triggered and the report line reads no 'offset 0 s'; the examples keep their images"
bound = true
+++
