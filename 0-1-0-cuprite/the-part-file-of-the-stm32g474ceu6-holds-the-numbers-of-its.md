+++
id = "01MAP4Z3QGNWN3597CJ7FNTQG9"
title = "The part file of the STM32G474CEU6 holds the numbers of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:04Z"
updated = "2026-12-25T08:27:04Z"
idempotency_key = "plan-1-0-U-191"
aliases = ["plan U-191"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/blinky/pkgs/lib.st/facets.cupp", "examples/button/pkgs/lib.st/facets.cupp", "examples/hello/pkgs/lib.st/facets.cupp", "examples/hello_blink/pkgs/lib.st/facets.cupp", "examples/fade/pkgs/lib.st/facets.cupp", "examples/adc_batt/pkgs/lib.st/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z26V1A9TQFPCM7SCTXGR"

[[acceptance]]
text = "48 pads and the exposed pad of the UFQFPN48, every alternate function of its pins, limits, levels, pulls, leakage, injection current, currents of run and stop and the 5 V tolerant pins, each with document, revision, table and page; 20 numbers drawn at random agree with a second reading; the word `fixture` is gone from the file."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b What a facet row is worth.

Red test: cuprite-front::real_parts::the_g474ceu6_has_48_pads_and_no_pc5.

The fixture is wrong about the part (pads of vdda and pa8). This package has no pc0, pc1 and pc5: bldc_esc and apogee_fc use them and keep their copy until U-214 and U-216. Write ranges and groups (~7SCTXGR (U-014)), and only facts that a rule reads.
