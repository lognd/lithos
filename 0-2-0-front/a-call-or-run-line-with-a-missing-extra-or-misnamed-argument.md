+++
id = "01MAP50RA81FGH29SZVC90N699"
title = "A call or run line with a missing, extra or misnamed argument names the parameters"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:27:58Z"
updated = "2026-12-25T08:27:58Z"
idempotency_key = "plan-1-0-F-097"
aliases = ["plan F-097"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1361KQ44HX3YY6F814T"

[[acceptance]]
text = "`run blink()` says that `led: Pin[Output]` is missing, `run blink(board.led, 3)` marks the `3`, `clarke_park(ia, theta)` names the parameter `ib`, `claim(repeats: 1)` names `repeat`; two swapped arguments are refused on the run line, not in the body."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 15; 20.1.

Red test: quartzite-front::items::a_wrong_argument_list_names_the_parameters.

Rulings: F-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Today: `not built` on a run line, R25301 with the text on torque and energy for a function, `not built` for a claim. One helper compares arguments with parameters for all three. The new code is registered here, with its full case.
