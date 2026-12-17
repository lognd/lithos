### R25001 narrowing_without_mode
Status: current

Rule: `.to(i32)` of a `u32` narrows `0..=4294967295` into `i32` and needs a mode (3.1 rule 3, N14-L487). Refuse: no word, `R25001 narrowing_without_mode` at the converted value. Accept: `.to(i32, .sat)` clamps past `i32::MAX` with an unsigned compare; `.wrap` copies the 32 bits.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
