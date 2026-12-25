+++
id = "01MAP54E3A4NC78SCZES1CFRY5"
title = "uno_button, winder and pico_adc each have a test that fails when their main line is wrong"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:59Z"
updated = "2026-12-25T08:29:59Z"
idempotency_key = "plan-1-0-V-064"
aliases = ["plan V-064"]
labels = ["1.0", "area-v", "creates:examples/uno_button/**", "creates:examples/winder/**", "creates:examples/pico_adc/**", "creates:crates/quartzite/qz/tests/three_processors.rs"]
scope = ["examples/uno_button/**", "examples/winder/**", "examples/pico_adc/**", "crates/quartzite/qz/tests/three_processors.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53YAKPK345169WYJAZGQG"

[[links]]
kind = "blocked-by"
target = "01MAP540GY2D458BR79ER3XN7C"

[[links]]
kind = "blocked-by"
target = "01MAP540T5F05EJ3V0Y46NZN5T"

[[links]]
kind = "blocked-by"
target = "01MAP5485A6HQCQVZDE58161DB"

[[links]]
kind = "blocked-by"
target = "01MAP549B1Q7DW1SJ86WBGS7C2"

[[links]]
kind = "blocked-by"
target = "01MAP549MFKEVRZWJZWDXGESWC"

[[links]]
kind = "blocked-by"
target = "01MAP54C5X55KSRVH9XV33K9W9"

[[links]]
kind = "blocked-by"
target = "01MAP54CG4N0VEX01VTZ9VWTYY"

[[links]]
kind = "blocked-by"
target = "01MAP54CWAWH5YVS4DDCR4KZ99"

[[acceptance]]
text = "uno_button toggles once for each press and prints it, winder lays 100 turns within one and stops at a limit switch, pico_adc prints the mean of a known voltage. In a copy with the main line changed each of the three tests fails."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 28.

Red test: qz::three_processors::each_program_has_a_test_that_can_fail.

The three programs are new, area D writes them with their boards. Agree on the names of nets and parts before the tests are written.
