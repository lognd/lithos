+++
id = "01M9QJ3ZZC2F0CZQ68MMVX70PM"
title = "Slice 2 WP-D follow-up: decide flash latency on clock raise, IWDG prescaler map, image slot range; reproducible sealing of the sensor_board carry"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-13T11:20:28Z"
updated = "2026-12-13T11:24:28Z"
labels = ["creates:crates/regolith/regolith-carry/tests/seal_fixtures.rs", "creates:conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart.draft"]
scope = ["docs/spec/DECISIONS.md", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md", "docs/spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "conformance/quartzite/_fixtures/g4/**", "conformance/quartzite/_fixtures/sensor_board_b/**", "crates/quartzite/quartzite-front/src/**", "crates/quartzite/quartzite-front/tests/freeze.rs", "conformance/quartzite/_toolchain/e2e/blinky/**", "crates/regolith/regolith-carry/tests/seal_fixtures.rs", "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart.draft", "conformance/quartzite/_toolchain/e2e/baseline/**"]

[[acceptance]]
text = "Given RM0440 Rev 9, when docs/spec/DECISIONS.md is read, then rows decide the S3 apply list with flash latency and boost mode, the prescaler map of a watchdog block, and the address form of an image slot, each value cited"
bound = false

[[acceptance]]
text = "Given the g4 fixtures, when check_grammar.py reads them, then the new forms parse and every new value has a source line naming RM0440 Rev 9"
bound = false

[[acceptance]]
text = "Given board_netlist.lart.draft, when cargo test -p regolith-carry --test seal_fixtures runs, then sealing reproduces board_netlist.lart byte for byte"
bound = false
+++

WP-D (~MEQPQZ0) reported three spec gaps and a sealed carry made by a tool outside the repo. Decide the gaps with N14 rows from RM0440 Rev 9, update the g4 fixtures and IC-QZ stubs, and add a test that reseals the carry byte for byte.
