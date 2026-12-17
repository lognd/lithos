### R25001 narrowing_without_mode
Status: current

Rule: `*` is exact, `0..=4294836225` for two `u16` (3.1 rule 2), and a store narrows only inside the target interval (3.1 rule 3, N14-L486). Refuse: `v = a * a;` into a `u16` state, `R25001 narrowing_without_mode` at the operand. Accept: the target is a `u32` state, which holds the exact product (computed in 32 bits, since the interval fits `u32`).

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
