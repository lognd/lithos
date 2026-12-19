### Q25505 fixed_scales_mixed
Status: current

Rule: a `Duty3` whose binary fields are at several scales, or all at one scale outside `2^-1..2^-30`, is refused `Q25505 fixed_scales_mixed` (quartzite 8.1, N14-L643); it is not a new code, and a `Duty3` of `pct` fields is `Q25517 pct_form_not_built` instead. Case: all three fields at `f = 0` (`2^0`, outside `2^-1..2^-30`).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
let b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let pwm = std.pwm3(a, b, c);
fn fa(x: i16) -> fixed<int<0..=1>, 0> { x.to(fixed<int<0..=1>, 0>, .round, .sat) }
fn fb(x: i16) -> fixed<int<0..=1>, 0> { x.to(fixed<int<0..=1>, 0>, .round, .sat) }
fn fc(x: i16) -> fixed<int<0..=1>, 0> { x.to(fixed<int<0..=1>, 0>, .round, .sat) }
task chop(pwm: Pwm3) {
    pwm.duty([fa(1), fb(2), fc(3)]) commit at tim1.update;
}
run chop(pwm) every 20us deadline 20us budget 4us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf chop; }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:10:5`.

Fix (`accept/`): write the fields at one scale inside `2^-1..2^-30`, such as `f = 13`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` once the case is listed there (the fragment follows the firmware preamble).
