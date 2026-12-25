+++
id = "01MAP50A97TM7RWKKYJVMYX9QE"
title = "The board of the first six programs checks with no open row"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:44Z"
updated = "2026-12-25T08:27:44Z"
idempotency_key = "plan-1-0-U-213"
aliases = ["plan U-213"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/blinky/**", "examples/button/board/first_btn.cup", "examples/hello/board/sensor_board.cup", "examples/hello_blink/board/blink_board.cup", "examples/fade/board/first_fade.cup", "examples/adc_batt/board/adc_batt.cup", ".github/workflows/ci.yml", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3QGNWN3597CJ7FNTQG9"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9MZ2BDT0TJQZBYSP6VJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZC3SAVRT3MWSKM519YAM"

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZP6EYZWXHQ2MQYZVHDJD"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[links]]
kind = "blocked-by"
target = "01MAP500ECZMEAV2ZP92RWPPHN"

[[links]]
kind = "blocked-by"
target = "01MAP500QDJT29V6F07FXMN8SJ"

[[links]]
kind = "blocked-by"
target = "01MAP502PCBR8FJECJDNYHG4EJ"

[[links]]
kind = "blocked-by"
target = "01MAP502Z38QWZXM5WNR2H0TG3"

[[links]]
kind = "blocked-by"
target = "01MAP503GMY11B3Y8PV3KV61D2"

[[links]]
kind = "blocked-by"
target = "01MAP503T2FS70K7PMGEHF80XR"

[[links]]
kind = "blocked-by"
target = "01MAP50430MA5Q9W61VZ8NMKZE"

[[links]]
kind = "blocked-by"
target = "01MAP504BTAW941VE10PQ7A3QV"

[[links]]
kind = "blocked-by"
target = "01MAP505RWTRQAKXFHF9JZ926E"

[[links]]
kind = "blocked-by"
target = "01MAP5061N62MM8R4BH8QDNAD2"

[[acceptance]]
text = "`cup check` prints `open: 0` for nucleo_g474re.cup, on which blinky, button, hello, hello_blink, fade and adc_batt run, and for blink_board.cup, the pattern of a small board of one's own; every `require`, `correlated`, `yield` and `hot_plug` line that 1.0 does not decide is gone from their text; CI runs both and fails when a row opens."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: 1.0/00_scope.md X2.

Red test: cup::examples::the_first_six_boards_have_no_open_row.

The gate of milestone M1 for this area. A row that stays open is a missing fact in a part file or a question for the designer, never a waiver written to make the number zero.
