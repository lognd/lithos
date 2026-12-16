### R25301 kind_mismatch
Status: current

Rule: a `shared T` task parameter binds a `shared` object declared `T` (21.1, N14-Q291, N14-L466). Refuse: `run tally(big)` binds a `u16` object to a `shared u8` parameter, `R25301 kind_mismatch` at the argument. Accept: the object is a `u8`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
