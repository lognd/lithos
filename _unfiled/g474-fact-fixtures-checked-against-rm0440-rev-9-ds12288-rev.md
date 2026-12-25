+++
id = "01M9QYD3YZABB1A0JE91GCJYXK"
title = "G474 fact fixtures checked against RM0440 Rev 9, DS12288 Rev 6 and ARMv7-M ARM DDI0403E.e: timer PSC/ARR/CNT widths, ICSR.PENDSVCLR access, LSI band, per-fact provenance"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T14:55:10Z"
updated = "2026-12-25T06:37:54Z"
scope = ["conformance/quartzite/_fixtures/g4/", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/qz/tests/source.rs", "conformance/quartzite/_toolchain/e2e/blinky/"]

[[acceptance]]
text = "given the G474 fact files, when compiled, then TIM_BASIC.PSC is a 16-bit field, ARR a 20-bit field, CNT a 16-bit field with UIFCPY at bit 31 (RM0440 Rev 9 32.4.6 to 32.4.8), SCB.ICSR.PENDSVCLR is wo (DDI0403E.e B3.2.4) and the lsi band is the DS12288 Table 45 full-range band"
bound = true

[[acceptance]]
text = "given the corrected facts, when Blinky is built from source, then it builds, its trace equals the re-accepted trace.txt and every fixture row states verified with a document section or not verified"
bound = true
+++
