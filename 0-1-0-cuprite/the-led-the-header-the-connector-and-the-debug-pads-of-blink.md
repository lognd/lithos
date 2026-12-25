+++
id = "01MAP500QDJT29V6F07FXMN8SJ"
title = "The LED, the header, the connector and the debug pads of blink_board have part files with sources"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:34Z"
updated = "2026-12-25T08:27:34Z"
idempotency_key = "plan-1-0-U-197"
aliases = ["plan U-197"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/*/pkgs/lib.generic/facets.cupp", "examples/*/pkgs/lib.jst/facets.cupp", "examples/*/pkgs/lib.tag_connect/facets.cupp", "examples/*/pkgs/lib.ti/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "A green 0603 LED, a 2.54 mm header, a JST PH connector and the TC2030 pads have a number that can be ordered and a page for each value; the names in the board stay; blink_board.cup and the Nucleo file check as before or name what the real numbers change."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_small_parts_have_a_maker_and_a_page.

Ten copies of lib.generic stand in the examples. An LED needs its forward voltage at 1 to 5 mA, which many sheets give only as a curve: read the curve wide and say so in the source.
