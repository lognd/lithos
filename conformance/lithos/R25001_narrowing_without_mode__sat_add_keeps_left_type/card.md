### R25001 narrowing_without_mode
Status: current

Rule: `a +| b` and `a +% b` yield the type of `a` (3.1 rule 8, N14-L489), so storing `a +| 1` of a `u16` into a `u8` narrows and needs a mode. Refuse: `v = a +| 1;` into `u8`, `R25001 narrowing_without_mode` at the sum. Accept: the same store into a `u16` state, which saturates at 65535.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
