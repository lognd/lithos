### Q33107 alive_before_validation -- the link kept alive by garbage
Evidence: [A] PX4@6d2620a41 (offboard liveness refreshed by messages whose payload was not valid, so the loss failsafe never triggered).

C bug:
```c
void on_offboard(const msg_t *m) {
    last_offboard_ms = now_ms();          /* liveness refreshed before the payload is checked */
    apply_thrust(m->thrust);              /* NaN thrust; the failsafe never fires */
}
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task offboard(cmd: Latest<SetpointMsg>) {     // SetpointMsg.thrust: ieee f32 from the bus
    static thrust_ref: f32 = 0.0;
    let m = cmd.get() orelse return;
    alive;
    let t = m.thrust.to(f32, .check) orelse return;
    thrust_ref = t;
}
run offboard(sp_cmd) every 20ms deadline 20ms budget 200us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf offboard within 100ms; }
```
Expected: `Q33107 alive_before_validation`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:4:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task offboard(cmd: Latest<SetpointMsg>) {
    static thrust_ref: f32 = 0.0;
    let m = cmd.get() orelse return;
    let t = m.thrust.to(f32, .check) orelse return;
    thrust_ref = t;
    alive;
}
run offboard(sp_cmd) every 20ms deadline 20ms budget 200us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf offboard within 100ms; }
```
Correct C:
```c
void on_offboard(const msg_t *m) {
    if (!isfinite(m->thrust)) return;
    apply_thrust(m->thrust);
    last_offboard_ms = now_ms();
}
```
Why better: liveness is a report placed after validation, checked on every path, so the watchdog sees the loss of good data, not only the loss of bytes.

Test:
```toml
schema = 1
code = "Q33107"
slug = "alive_before_validation"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:5"
message_contains = ["offboard", "alive"]
witness = {}
[accept]
allow = []
```
