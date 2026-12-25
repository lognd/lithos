### Q25513 duty_out_of_range
Status: current

Rule: a plain `Pwm3` takes a `Duty3` only when each field has its exact interval inside `0%..=max` (5.1a rules 6 and 7, N14-L582); the refusal names the field, its interval and the bound. A binary fixed field at `f = 13` has `100% = 8192` counts. The port clamp is emitted in every case and is never elided, and the write-site report line reads `interval proven: yes; clamp kept` (N14-L581). Case: `max: 88%` is `7208.96` counts; field `a` reaches `8192` (`100%`) and is above `max`, the others `0..=7208` are inside (the compare is exact rational, no rounding of a bound).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
let b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let pwm = std.pwm3(a, b, c, max: 88%);
fn ok(x: i16) -> fixed<int<0..=8192>, frac: 13> { x.to(fixed<int<0..=8192>, frac: 13>, .round, .sat) }
fn lim(x: i16) -> fixed<int<0..=7208>, frac: 13> { x.to(fixed<int<0..=7208>, frac: 13>, .round, .sat) }
task chop(pwm: Pwm3) {
    pwm.duty([ok(1), lim(2), lim(3)]) commit at tim1.update;
}
run chop(pwm) every 20us deadline 20us budget 4us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf chop; }
```
Expected: `Q25513 duty_out_of_range` at `src/main.qz:9:5`.

Fix (`accept/`): give every field the interval `0..=7208`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` once the case is listed there (the fragment follows the firmware preamble).
