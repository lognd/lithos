### Q25513 duty_out_of_range
Status: current

Rule: a binary fixed duty on a plain `Pwm` must have its exact interval inside `0%..=max` (5.1a rule 6, N14-L580); `fixed<int<0..=8192>, frac: 13>` is `0..=1` and is proven. The port clamp is still emitted and the write-site report line reads `interval proven: yes; clamp kept` (N14-L581). Case: `fixed<i16, frac: 13>` is `-4..=4` and is refused.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
fn level(x: i16) -> fixed<i16, frac: 13> { x.to(fixed<i16, frac: 13>, .round, .sat) }
task chop(brake: Pwm) {
    brake.duty(level(5)) commit at tim1.update;
}
run chop(brake) every 20us deadline 20us budget 4us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf chop; }
```
Expected: `Q25513 duty_out_of_range` at `src/main.qz:5:5`.

Fix (`accept/`): write `.to(fixed<int<0..=8192>, frac: 13>, .round, .sat)`; the run-time check asserts compare values 0, 4096 and 8192.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` once the case is listed there (the fragment follows the firmware preamble).
