### R25001 narrowing_without_mode
Status: current

Rule: a `state` of `int<a..=b>` holds exactly `a..=b`; a store of a wider value narrows and needs a mode (3.1 rule 3, N14-L488). Refuse: `v = a;` of a `u16` into `int<0..=9>`, `R25001 narrowing_without_mode` at the value. Accept: `a.to(int<0..=9>, .sat)`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
