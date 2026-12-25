+++
id = "01MAP55H66R96N6Y98TZ7V5KSC"
title = "One board of each processor passes its whole bring-up with the release image"
type = "chore"
category = "todo"
priority = "high"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:35Z"
updated = "2026-12-25T08:30:35Z"
idempotency_key = "plan-1-0-V-110"
aliases = ["plan V-110"]
labels = ["1.0", "area-v", "creates:examples/hello_blink/bench/**", "creates:examples/uno_button/bench/**", "creates:examples/winder/bench/**", "creates:examples/pico_adc/bench/**"]
scope = ["examples/hello_blink/bench/**", "examples/uno_button/bench/**", "examples/winder/bench/**", "examples/pico_adc/bench/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51BEY3CAHPDWXNEV7XG5F"

[[links]]
kind = "blocked-by"
target = "01MAP54EPVZKTWB71YTFRB1Q14"

[[links]]
kind = "blocked-by"
target = "01MAP54F0C7GH33YPBAA5KSNRW"

[[links]]
kind = "blocked-by"
target = "01MAP54FXAHTP2S50ADZ4XXF0X"

[[links]]
kind = "blocked-by"
target = "01MAP558WTSA3KW1DKGMX6MTEC"

[[links]]
kind = "blocked-by"
target = "01MAP55APX1NYQM2JMM6BK95S7"

[[acceptance]]
text = "hello_blink, uno_button, winder and pico_adc hold a record in which every step passed: supplies, flash, reset values, measured times under their bounds, panic path, behaviour. The release command accepts each record for the image that CI builds (X3)."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4.

Red test: qz::bench::four_boards_have_a_complete_record.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Needs a person with the four boards for about two hours. Do it after the last change of a back end, since each new image needs a new record.
