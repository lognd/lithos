### Q33601 commit_group_split -- three phases updated in two periods
Evidence: [A] opentitan@b2a422bb, [A] litex@8383543 (multi-word PWM updates crossing as independent words).

C bug:
```c
TIM1->CCR1 = da; TIM1->CCR2 = db;   // an update event between these writes
TIM1->CCR3 = dc;                    // applies a and b one period before c
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let s = svm(std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat));
    ph_a.duty(s[0]) commit at tim1.update;
    ph_b.duty(s[1]) commit at tim1.update;
    ph_c.duty(s[2]) commit at tim1.update;
}
run current(ia) every 50us deadline 40us budget 18us;
```
Expected: `Q33601 commit_group_split`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:5:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let s = svm(std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat));
    pwm.duty(s) commit at tim1.update;
}
run current(ia) every 50us deadline 40us budget 18us;
```
Correct C:
```c
/* CCR1..3 are preloaded (OCxPE = 1): the three stores take effect together at the next update; no update-disable bit, which would drop the update's trigger output */
TIM1->CCR1 = da; TIM1->CCR2 = db; TIM1->CCR3 = dc;
```
Why better: the bundle is one value with one write, so a split write is refused instead of producing a one-period torque glitch.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q33601"
slug = "commit_group_split"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:5:5"
message_contains = ["ph_a", "pwm"]
witness = {}
[accept]
allow = []
```
