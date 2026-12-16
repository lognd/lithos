### R25001 narrowing_without_mode
Status: current

Rule: the value of `n.write(..)` is stored as the type of the object, with no implicit narrowing (4.12, 21.1, N14-L466). Refuse: `n.write(300)` to a `shared u8`, `R25001 narrowing_without_mode` at the literal, naming `0..=255`. Accept: `n.write(255)`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
