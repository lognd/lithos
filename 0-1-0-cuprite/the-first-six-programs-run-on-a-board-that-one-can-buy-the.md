+++
id = "01MAP4Z9MZ2BDT0TJQZBYSP6VJ"
title = "The first six programs run on a board that one can buy, the NUCLEO-G474RE"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:10Z"
updated = "2026-12-25T08:45:37Z"
idempotency_key = "plan-1-0-U-212"
aliases = ["plan U-212"]
labels = ["1.0", "area-u"]
scope = ["examples/hello_blink/**", "crates/quartzite/qz/tests/hello_blink_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP4Z6RQ24ZKJWA6948V18ET"

[[links]]
kind = "blocked-by"
target = "01MAP5WKC5KPPCQ46VXEE2C7AS"

[[acceptance]]
text = "nucleo_g474re.cup describes the LED on pa5 (tim2.ch1), the button on pc13, the serial line to the debugger on pa2 and pa3 (usart2), a header with an analog input on pa0, the 3.3 V supply and the debug pins, each net with the sheet of the published schematic. blinky, button, hello, hello_blink, fade and adc_batt check and build on this one file, and the five copies of the 130 line board text are gone. The image of hello_blink blinks the LED on the bench."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: 7.19; 1.0/00_scope.md X3.

Red test: qz::hello_blink_run::the_image_for_the_nucleo_board_toggles_pa5.

Rulings: U-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Ruling D-Q6. The debugger half of the board is one port that gives 3.3 V, SWDIO, SWCLK, NRST and the serial line: do not model it. Name the revision of the published schematic. hello uses usart2: lpuart1 on the same pins has another divider. blink_board.cup stays beside it. Only net names change in the programs.
