+++
id = "01MAP5491RJA5JQ8QMH7J1JWAR"
title = "`std.text.number` turns a piece of text into a whole number of the asked decimal step, or says that it is none"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:53Z"
updated = "2026-12-25T08:29:53Z"
idempotency_key = "plan-1-0-D-184"
aliases = ["plan D-184"]
labels = ["1.0", "area-d", "creates:packages/std.text/**", "creates:tools/std_reference.py"]
scope = ["packages/std.text/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[links]]
kind = "blocked-by"
target = "01MAP52M1SXX2AX7QKZQ1Q1PGB"

[[links]]
kind = "blocked-by"
target = "01MAP52MB1ZNJ30PP90FXDECS5"

[[acceptance]]
text = "`number(line, places: 0)` gives 1200 for `1200` and BadNumber for an empty text, `12a`, `1.5` and a value beyond 32 bits; with `places: 3` the text `0.25` gives 250. The program asks for its range by `.to(int<0..=9999>, .check)`. 10,000 random texts equal a reference program."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: quartzite 10.

Red test: packages/std.text/tests/number.qz.

Takes the place of ticket N-053. `number(text: []u8, places: int<0..=6>) -> i32!BadNumber`: a function cannot take its type from the result (~SJB74W7 (E-021)), so no type is asked for. An optional sign, digits, one point, no blank, no unit.
