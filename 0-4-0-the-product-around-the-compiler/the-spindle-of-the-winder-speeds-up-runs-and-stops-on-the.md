+++
id = "01MAP54394DPHZF7ZFBQ0YH1AW"
title = "The spindle of the winder speeds up, runs and stops on the last turn"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:48Z"
updated = "2026-12-25T08:46:06Z"
idempotency_key = "plan-1-0-D-152"
aliases = ["plan D-152"]
labels = ["1.0", "area-d", "creates:examples/winder/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/winder/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5298Z4CW16HWNWB0WSAXM"

[[links]]
kind = "blocked-by"
target = "01MAP53XDJCWCVFRSM2P4MF6JC"

[[links]]
kind = "blocked-by"
target = "01MAP53XQXSTYBC2570D6Q4Q50"

[[links]]
kind = "blocked-by"
target = "01MAP53YX45EMT9A4VA16XCJR7"

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP540GY2D458BR79ER3XN7C"

[[links]]
kind = "blocked-by"
target = "01MAP540T5F05EJ3V0Y46NZN5T"

[[links]]
kind = "blocked-by"
target = "01MAP5X8R3RZGTB683C2Y6GMN7"

[[links]]
kind = "blocked-by"
target = "01MAP5XB89Q8F0007GAJAPTHE9"

[[acceptance]]
text = "For 1 to 5000 turns the steps follow a ramp with the stated acceleration and top speed, and the encoder counts the asked turns within one at the stop. When steps and encoder differ by a quarter turn the drive stops and says at which turn."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 12.1, 22.2; lithos 4.12.

Red test: qz::three_programs::the_spindle_stops_on_the_last_turn.

Rulings: D-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Speed from the way that is left: sqrt(2 a s), by a table or std.math. The rate at which the motor may start without a ramp is a number of its part file.
