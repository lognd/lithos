### Q26502 saturation_unobserved -- the integrator that wound up (revises qz s34.6 B34.5)
Evidence: [A] ArduPilot@cea0812b8 (2013-07-02: "Limit Integrator wind-up when PID output is saturated"), [A] ArduPilot@80f8a28a6, [A] ArduPilot@e9fbf6db2.

C bug:
```c
i += ki * e * dt;                 // keeps integrating while the output is clamped
u = clamp(kp * e + i, -12, 12);   // i grows without bound; recovery overshoots
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static integ: V<fixed<i16, frac: 11>> = 0V;
    let e = id_ref - (ia.read() orelse return);
    integ = integ + ki_ts * e;                  // integrates while pwm saturates
    pwm.duty(svm(kp * e + integ)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `Q26502 saturation_unobserved`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:3:11`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;    // PidState default lifecycle (10.2, 34.0)
    let e = id_ref - (ia.read() orelse return);
    let v = std.control.pid(e, cfg_d, &st_d, pwm.sat);   // cfg_d.aw = back_calc(2Hz)
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
float u_raw = kp * e + i;
float u = clampf(u_raw, -12.0f, 12.0f);
i += (ki * e + kb * (u - u_raw)) * dt;   // back-calculation: the clamp feeds back into i
```
Why better: the clamp is a typed face of the PWM bundle, so an integrator downstream of it that ignores the face is a compile error instead of an overshoot found on the bench.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q26502"
slug = "saturation_unobserved"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:11"
message_contains = ["integ", "Saturating"]
witness = {}
[accept]
allow = []
```
