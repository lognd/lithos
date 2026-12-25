+++
id = "01MA3R0T672P2JWYF1C1XFPCY9"
title = "V1a: parse facet register reset value (= <value>) per N14-L524"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-18T04:54:29Z"
updated = "2026-12-25T06:43:42Z"
scope = ["conformance/quartzite/_fixtures/g4/iwdg_v1.qzp", "conformance/quartzite/_fixtures/g4/rcc_g4.qzp", "conformance/quartzite/_fixtures/g4/tim_basic.qzp", "conformance/quartzite/_fixtures/gp_timer/rcc_g4.qzp", "conformance/quartzite/_fixtures/serial/rcc_g4.qzp", "conformance/quartzite/_fixtures/spi/rcc_g4.qzp", "conformance/quartzite/_toolchain/src/facts_reset/reset_ok.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/field_level.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/missing_value.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/negative.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/past_u64.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/reset_word.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/second_equals.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/too_wide.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/too_wide_layout.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/too_wide_u8.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/unit_suffix.qzp", "conformance/quartzite/_toolchain/src/facts_reset_refused/word_value.qzp", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/syntax.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "examples/apogee_fc/pkgs/lib.st/iwdg_v1.qzp", "examples/apogee_fc/pkgs/lib.st/rcc_g4.qzp", "examples/apogee_fc/pkgs/lib.st/tim_basic.qzp", "examples/bldc_esc/pkgs/lib.st/iwdg_v1.qzp", "examples/bldc_esc/pkgs/lib.st/rcc_g4.qzp", "examples/bldc_esc/pkgs/lib.st/tim_basic.qzp", "examples/blinky/pkgs/lib.st/iwdg_v1.qzp", "examples/blinky/pkgs/lib.st/rcc_g4.qzp", "examples/blinky/pkgs/lib.st/tim_basic.qzp", "examples/grow_node/pkgs/lib.st/iwdg_v1.qzp", "examples/grow_node/pkgs/lib.st/rcc_g4.qzp", "examples/grow_node/pkgs/lib.st/tim_basic.qzp", "examples/hello/pkgs/lib.st/iwdg_v1.qzp", "examples/hello/pkgs/lib.st/rcc_g4.qzp", "examples/hello/pkgs/lib.st/tim_basic.qzp", "examples/quad_fc/pkgs/lib.fc/iwdg_v1.qzp", "examples/quad_fc/pkgs/lib.fc/rcc_g4.qzp", "examples/quad_fc/pkgs/lib.fc/tim_basic.qzp"]

[[acceptance]]
text = "quartzite-front reads the register reset value = <value> into RegisterFact.reset; bad values are Q07010 reset_value_invalid"
bound = true
+++
