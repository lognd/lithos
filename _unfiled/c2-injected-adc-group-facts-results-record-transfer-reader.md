+++
id = "01M9X2KNTGVP9N4QBKNXPF5X4A"
title = "C2: injected ADC group facts, results record, transfer reader, injected take"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T14:44:52Z"
updated = "2026-12-25T06:39:54Z"
scope = ["conformance/quartzite/_fixtures/g4/adc_v2.qzp", "conformance/quartzite/_fixtures/g4/stm32g474.qzf", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/board/transfer.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/mod.rs", "crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/board.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "examples/bldc_esc/pkgs/lib.st/adc_v2.qzp", "examples/bldc_esc/pkgs/lib.st/stm32g474.qzf", "examples/blinky/pkgs/lib.st/adc_v2.qzp", "examples/blinky/pkgs/lib.st/stm32g474.qzf"]

[[acceptance]]
text = "the ADC block states its results registers and injected end-of-sequence generator"
bound = true

[[acceptance]]
text = "a sense chain carries its transfer fields exact and names an absent one"
bound = true

[[acceptance]]
text = "a triggered take programs the injected group and reports its result register"
bound = true
+++
