### R25301 kind_mismatch
Status: current

Rule: a plain `const` is an operand of a task-body write by its exact value and kind (N14-L480). Refuse: `on = lim;` writes a `u8` const to a `bool` state, `R25301 kind_mismatch` at the operand. Accept: the const is `bool`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
