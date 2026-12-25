### R25001 narrowing_without_mode
Status: speculative, pending owner ruling (N14-L491, N14-L480 item 4 option A)

Rule: a single `Pwm` channel takes a scalar duty, the `fixed<i16, frac: 13>` result of a built `fn`, clamped at the port as one channel of a `Duty3` (5.1a rule 6). The result is still an ordinary store: `x / 2V` over `V<fixed<i16, frac: 11>>` is `-8..=8`, wider than `fixed<i16, frac: 13>`, so `.to(fixed<i16, frac: 13>, .round)` alone is `R25001 narrowing_without_mode` at the operand; the port clamp is not a narrowing word. Accept: `.round, .sat`, and the duty is written to the single channel.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
