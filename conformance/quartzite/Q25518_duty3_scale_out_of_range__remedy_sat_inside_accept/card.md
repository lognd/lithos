### Q25518 duty3_scale_out_of_range
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: the remedy the message names, `.to(uq<1, 15, 0..=1>, .round, .sat)`, applied to a field already in `0..=1` compiles: the `.sat` is accepted and has no effect (N14-L791, PROVISIONAL). Case: the refusing source of `Q25518_duty3_scale_out_of_range`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
let b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let pwm = std.pwm3(a, b, c);
fn fa(x: i16) -> fixed<int<0..=1>, frac: 0> { x.to(fixed<int<0..=1>, frac: 0>, .round, .sat) }
fn fb(x: i16) -> fixed<int<0..=1>, frac: 0> { x.to(fixed<int<0..=1>, frac: 0>, .round, .sat) }
fn fc(x: i16) -> fixed<int<0..=1>, frac: 0> { x.to(fixed<int<0..=1>, frac: 0>, .round, .sat) }
task chop(pwm: Pwm3) {
    pwm.duty([fa(1), fb(2), fc(3)]) commit at tim1.update;
}
run chop(pwm) every 20us deadline 20us budget 4us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf chop; }
```
Expected: `Q25518 duty3_scale_out_of_range` at `src/main.qz:10:5`.

Fix (`accept/`): write each field with the remedy; the source is already in `0..=1`, so the `.sat` changes nothing.
