### R25001 narrowing_without_mode
Status: current

Rule: a store narrows only inside the target interval (3.1 rule 3, N14-L485). Refuse: `v = w;` stores a `u32` state (0..=4294967295) into a `u16` state with no mode, `R25001 narrowing_without_mode` at the operand. Accept: the store goes the other way, a `u16` into a `u32` state.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
