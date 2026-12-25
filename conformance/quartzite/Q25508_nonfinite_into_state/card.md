### Q25508 nonfinite_into_state -- one NaN setpoint latched for the rest of the boot
Evidence: [A] PX4@7902349f7 (2026-10-10: one setpoint with a zero or NaN quaternion made the reference-model state NaN for the rest of the boot).

C bug:
```c
void on_setpoint(const float q[4]) { slerp(q_ref, q_ref, q, 0.1f); }   // a NaN in q stays in q_ref forever
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task setpoint(cmd: Latest<QuatMsg>) {          // QuatMsg.att: rot3<ieee f32, repr: quat> from the bus
    static q_ref: rot3<f32, repr: quat> = .identity;
    let m = cmd.get() orelse return;
    q_ref = slerp(q_ref, m.att, 0.125);
}
run setpoint(q_cmd) every 4ms deadline 4ms budget 200us;
```
Expected: `Q25508 nonfinite_into_state`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:4:26`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task setpoint(cmd: Latest<QuatMsg>) {
    static q_ref: rot3<f32, repr: quat> = .identity;
    let m = cmd.get() orelse return;
    let a = m.att.to(rot3<f32, repr: quat>, .check) catch return;    // the trust-boundary gate (5 item 3)
    q_ref = slerp(q_ref, a, 0.125);
}
run setpoint(q_cmd) every 4ms deadline 4ms budget 200us;
```
Correct C:
```c
void on_setpoint(const float q[4]) {
    for (int k = 0; k < 4; k++) if (!isfinite(q[k])) return;
    slerp(q_ref, q_ref, q, 0.1f);
}
```
Why better: every path from a port into a `static` is found by the compiler, so a forgotten `isfinite` cannot exist.

Test:
```toml
schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["q_ref", "to(f32, .check)"]
witness = {}
[accept]
allow = []
```
