+++
id = "01MAP506KN8ES0C3T9RV33F45Y"
title = "The README of each of the six says what to type, what one sees and what to change next"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:40Z"
updated = "2026-12-25T08:27:40Z"
idempotency_key = "plan-1-0-D-105"
aliases = ["plan D-105"]
labels = ["1.0", "area-d"]
scope = ["examples/blinky/README.md", "examples/button/README.md", "examples/hello/README.md", "examples/hello_blink/README.md", "examples/fade/README.md", "examples/adc_batt/README.md", ".github/workflows/ci.yml"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVPATWMVCCW1YW5MB94Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP504NJQ9ZQXX1JZS8CNVBP"

[[links]]
kind = "blocked-by"
target = "01MAP50573V4VS8ZG9S1CX1K3J"

[[acceptance]]
text = "Each has under 60 lines: what the program does, the wiring on a board one can buy, three commands with their output, two changes to try and what they do. A script types the commands and compares the output. No README lists what the tools cannot do."
bound = false
+++

Part of: The first six programs are short, run on a board one can buy, and read easily.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readmes_of_the_first_six.

Rulings: D-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

Today each README is mostly a list of rules that did not run. The boards decide the wiring: D-Q6.
