+++
id = "01M9QWWMXY0ZY2EG67ZNE3CGSC"
title = "startup tick timer: load PSC with EGR.UG, URS before UG, clear UIF; IWDG awaits PVU/RVU before refresh"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-13T14:28:42Z"
updated = "2026-12-25T06:37:47Z"
scope = ["conformance/quartzite/_fixtures/g4/iwdg_v1.qzp", "conformance/quartzite/_fixtures/g4/tim_basic.qzp", "conformance/quartzite/_toolchain/e2e/blinky/case.toml", "conformance/quartzite/_toolchain/e2e/blinky/trace.txt", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/qz/tests/source.rs", "docs/spec/DECISIONS.md", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md"]

[[acceptance]]
text = "given Blinky on the RM0440 timer and watchdog register models, when the reset run, 500 tick entries and a dispatch entry run on the emulator, then tim6 starts with active prescaler = PSC (3), no tick interrupt is pending at the end of startup, tim7 starts with active = PSC, and every IWDG refresh after PR/RLR sees PVU and RVU clear"
bound = true

[[acceptance]]
text = "given the G474 facts, when Blinky is built from source, then its trace equals the re-derived accepted trace.txt and the fact sequences parse to the N14-Q261 steps"
bound = true
+++
