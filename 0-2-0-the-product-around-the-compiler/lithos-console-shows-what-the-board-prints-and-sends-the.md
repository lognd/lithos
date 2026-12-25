+++
id = "01MAP513GF35VCEJ6T49K0J4EQ"
title = "`lithos console` shows what the board prints and sends the lines one types"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:10Z"
updated = "2026-12-25T08:45:44Z"
idempotency_key = "plan-1-0-D-044"
aliases = ["plan D-044"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/console.rs", "creates:crates/lithos/lithos-cli/tests/console_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/console.rs", "crates/lithos/lithos-cli/tests/console_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50ZF4Y3CGVG4NAG07H522"

[[links]]
kind = "blocked-by"
target = "01MAP5WQGZEMBTH6197DJTX4GD"

[[acceptance]]
text = "It opens the port at the speed that the serial claim of the program states and prints each line with the time since the start. A typed line goes out at Enter. Ctrl-C ends it with 0, an unplugged board with 1 and a sentence."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-cli::console_verb::a_line_goes_both_ways.

Rulings: D-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

hello, adc_batt, uno_button, winder and pico_adc print; Windows has no terminal program of its own for a serial port. The pseudo terminal of ~G07H522 (D-043) is the board in the test.
