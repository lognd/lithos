### T20202 commit_point_missing -- the duty that landed mid-period
Evidence: [A] opentitan@b2a422bb (a duty switched at cycle end ignoring the phase delay could land mid-pulse), [A] opentitan@37602148 (parameters re-applied on any write), [A] litex@8383543 (width and period updates not atomic).

C bug:
```c
void speed_task(void) { TIM1->CCR1 = duty_a; }   // compare preload off: the new duty lands mid-period
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
task speed(cmd: Latest<pct<u16>>) {
    let d = cmd.get() orelse return;
    ph_a.duty(d);
}
run speed(duty_cmd) every 1ms deadline 1ms budget 50us;
```
Expected: `T20202 commit_point_missing`, layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles), at `src/main.qz:3:5`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
task speed(cmd: Latest<pct<u16>>) {
    let d = cmd.get() orelse return;
    ph_a.duty(d) commit at tim1.update;
}
run speed(duty_cmd) every 1ms deadline 1ms budget 50us;
```
Correct C:
```c
/* once at init: enable the compare preload of channel 1 so CCR1 is copied at the update event */
void speed_task(void) { TIM1->CCR1 = duty_a; }
```
Why better: the commit event is part of the write, and the compiler emits the preload setup, so the coherence bug class cannot be written.

Test:
```toml
# prelude: pwm
schema = 1
code = "T20202"
slug = "commit_point_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["ph_a", "commit at"]
witness = {}
[accept]
allow = []
```
