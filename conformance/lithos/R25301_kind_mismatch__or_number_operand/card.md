### R25301 kind_mismatch
Status: current

Rule: `or` joins two `bool` operands (quartzite grammar rule 19, boolean-or group; N14-L477). Refuse: `on = 1 or on;` has a number where a `bool` is expected, `R25301 kind_mismatch` at the left operand. Accept: both operands are `bool`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
