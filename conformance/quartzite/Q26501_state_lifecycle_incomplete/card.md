### Q26501 state_lifecycle_incomplete -- the integrator that remembered the last mode
Evidence: [A] ArduPilot@cb286f82 (entering Guided steered to the last held target because the target was not reset on mode entry); [A] PX4@77aaa2f6d (the first Offboard cycles followed a stale setpoint left by the previous mode).

C bug:
```c
void set_mode(mode_t m) { mode = m; }                  // pid_d.integ keeps the old mode's value
void current_loop(void) { u = pid_step(&pid_d, id_ref - i_d); }
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
mode boot entry { dormant [current]; on .arm -> align; }
mode align { on .aligned -> drive; on .disarm -> boot; }
mode drive { on .disarm -> boot; }
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    state st_d: PidState<V<fixed<i16, 11>>> lifecycle {
        init = .zero; reset_on [mode.drive.entry, disarm] to init; }
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Expected: `Q26501 state_lifecycle_incomplete`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:6:11`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
mode boot entry { dormant [current]; on .arm -> align; }
mode align { on .aligned -> drive; on .disarm -> boot; }
mode drive { on .disarm -> boot; }
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
task current(ia: Sensor<auto>, pwm: Saturating<Pwm3>) {
    state st_d: PidState<V<fixed<i16, 11>>> lifecycle {
        init = .zero; reset_on [mode.align.entry, mode.drive.entry, disarm] to init; }
    let v = std.control.pid(id_ref - (ia.read() orelse return), cfg_d, &st_d, pwm.sat);
    pwm.duty(svm(v)) commit at tim1.update;
}
run current(ia, pwm) every 50us deadline 40us budget 18us;
```
Correct C:
```c
void set_mode(mode_t m) { pid_reset(&pid_d); mode = m; }   // and in every other entry path
```
Why better: the reset list is checked against the mode graph, so adding a mode or an entry path cannot silently skip the reset.

Test:
```toml
# prelude: pwm
schema = 1
code = "Q26501"
slug = "state_lifecycle_incomplete"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:6:11"
message_contains = ["st_d", "mode.align.entry"]
witness = {}
[accept]
allow = []
```
