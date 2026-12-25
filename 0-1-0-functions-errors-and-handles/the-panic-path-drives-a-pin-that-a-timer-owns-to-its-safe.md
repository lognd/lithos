+++
id = "01MAP4ZN3101X68603SZR4V86B"
title = "The panic path drives a pin that a timer owns to its safe level"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:22Z"
updated = "2026-12-25T08:45:17Z"
idempotency_key = "plan-1-0-E-111"
aliases = ["plan E-111"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZKYWTRPSSS31TWN1ACPZ"

[[acceptance]]
text = "In `fade` the panic path writes the safe level into the port of the LED pin and then makes the pin an output, so that the timer no longer drives it; in bldc_esc the break store of tim1 still comes first, before any pin."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3; 23.5.

Red test: quartzite-mid::runtime::the_panic_path_drives_a_timer_pin_to_its_safe_level.

Rulings: E-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Defect 50. In the image of `fade` the path is an empty loop and the LED keeps its duty. `fn panic` in rt/units.rs sees only nets of run arguments; PwmPin has no safe level (board/mod.rs reads `safe(off:)`). Level first, then mode. The judge is ref/panic_path.py with its vectors (page 14).
