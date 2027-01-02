### C53701 current_sampled_early -- the current sample taken before the amplifier settled
Evidence: [A] moteus@cfc363d (2026-05-07: reducing the sample time without the CSA settling regressed the default modulation depth).

C bug:
```c
#define DUTY_MAX 0.95f   /* the low-side window at 0.95 is 1.15 us; the CSA needs 2.26 us of window (2.76 us of settle and sample, 0.5 us of it after the valley) */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 95%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let v = std.control.pid(id_ref - (ia.read() catch return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `C53701 current_sampled_early`, layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K2, at `src/main.qz:1:43`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let v = std.control.pid(id_ref - (ia.read() catch return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
#define DUTY_MAX 0.88f   /* 1 - (t_valid + t_dead) * 2 * f_pwm with the sample ending 0.5 us after the valley, recomputed by hand for every gain and sample time */
```
Why better: the window is a cuprite row proved from the claim of the port, the sense chain and the clamp, so a sample-time or gain change re-proves it instead of regressing silently.

Test:
```toml
# prelude: pwm
# board: esc_a + cuprite:esc_a.duty_max.i_a
schema = 1
code = "C53701"
slug = "current_sampled_early"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:43"
message_contains = ["duty_max", "i_a"]
witness = {duty_max = "0.95", window = "1.15us", need = "2.26us"}
[accept]
allow = []
```
