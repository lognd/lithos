+++
id = "01MAP54FXAHTP2S50ADZ4XXF0X"
title = "uno_button, winder and pico_adc ran on their real boards and left a record each"
type = "chore"
category = "todo"
priority = "high"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:30:01Z"
updated = "2026-12-25T08:45:34Z"
idempotency_key = "plan-1-0-V-107"
aliases = ["plan V-107"]
labels = ["1.0", "area-v", "creates:examples/uno_button/bench/**", "creates:examples/winder/bench/**", "creates:examples/pico_adc/bench/**"]
scope = ["examples/uno_button/bench/**", "examples/winder/bench/**", "examples/pico_adc/bench/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[links]]
kind = "blocked-by"
target = "01MAP54D5B8TQ3VG57K6208KNX"

[[links]]
kind = "blocked-by"
target = "01MAP54DSANZB7Z0APYA712F13"

[[links]]
kind = "blocked-by"
target = "01MAP54E3A4NC78SCZES1CFRY5"

[[acceptance]]
text = "Each of the three `bench/` directories holds a record with flash and verify, the behaviour that was seen and one measured value: the LED after a press, 100 turns within one on the winder, the mean of a known voltage within 1 percent. The image hash is the one that CI builds."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4.

Red test: qz::bench::three_more_boards_have_a_record.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Needs a person with an Arduino Uno, the winder and a Pico. A wrong answer of the hardware is a bug of a model or a driver: file it and give the model the behaviour that was seen. Try the halt of ~MJY3BTQ (B-112) on the Pico too: its watchdog has pause bits of its own (~C2NYTW9 (H-096)).
