### Q03301 route_none
Status: current

Rule: Q03301 route_none. Construct under test: `commit at enc.update` on a `tim1` channel (5.1a rule 11 (a), N14-Q293; D15). Refuse: the commit event is not the update event of the handle's own timer claim. Accept: `commit at tim1.update`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` (the fragment follows the firmware preamble).
