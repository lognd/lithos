### R25001 narrowing_without_mode
Status: stub

Rule: the error argument of `std.control.pid` holds any difference of two `Q` values and no more (lithos 4.12, G.1, D23, N14-L446). Refuse: `std.control.pid(2 * (rf.id - i.d), cfg_d, &st_d, pwm.sat)` (18 bits). Accept: the G.1 line `std.control.pid(rf.id - i.d, cfg_d, &st_d, pwm.sat)`. Ruling D23.

Expected: `R25001 narrowing_without_mode`, `message_contains = ["-131070", "131070"]`.

No source here: the case runs on the board of `examples/bldc_esc`, as `Q03301_route_none__duty_commit_other_timer` does; the wave that implements D23 writes the workspace.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.

Not decided yet: `std.control.pid` does not check the width of its error argument, so `qz check` accepts the refusing line (exit 0). The missing feature is that check in the pid call of a task body, with the interval `-131070..=131070` in its message.
