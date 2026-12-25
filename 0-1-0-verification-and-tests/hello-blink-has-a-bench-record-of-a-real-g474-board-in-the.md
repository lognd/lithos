+++
id = "01MAP50FT78CYZJ0TMYSRA2YX4"
title = "hello_blink has a bench record of a real G474 board in the repository"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:49Z"
updated = "2026-12-25T08:27:49Z"
idempotency_key = "plan-1-0-V-102"
aliases = ["plan V-102"]
labels = ["1.0", "area-v", "creates:examples/hello_blink/bench/**"]
scope = ["examples/hello_blink/README.md", "examples/hello_blink/bench/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9MZ2BDT0TJQZBYSP6VJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[acceptance]]
text = "`examples/hello_blink/bench/` holds one record: flashed and verified, LED seen to blink, 20 blinks timed at 19.8 s to 20.2 s. The image hash in it is the one that CI builds."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4.

Red test: qz::bench::the_record_of_hello_blink_matches_the_image.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Needs a person: on a NUCLEO-G474RE the green LED sits on PA5 like in blink_board. Every later change of the image makes the record stale, so take it last in M1.
