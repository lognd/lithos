### Q25513 duty_out_of_range
Status: current

Rule: Q25513 duty_out_of_range. Construct under test: `brake.duty(150%) commit at tim1.update;` (5.1a, N14-L491, N14-L492). Refuse: a constant duty outside 0% to 100% is refused at compile time; no clamp is written for a value known at compile time. Accept: a duty of `100%`. A run-time `pct<u16>` duty is clamped at the port instead (quartzite-mid, `duty.rs`).

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` (the fragment follows the firmware preamble).
