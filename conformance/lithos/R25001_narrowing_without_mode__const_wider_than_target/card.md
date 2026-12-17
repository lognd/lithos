### R25001 narrowing_without_mode
Status: current

Rule: a plain `const` operand keeps its exact value, and a store narrows only inside the target interval (N14-L480). Refuse: `v = wide;` stores a `u16` const of 300 into a `u8` state, `R25001 narrowing_without_mode` at the operand. Accept: the const is 200, inside `u8`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
