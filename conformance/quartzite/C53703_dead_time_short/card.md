### C53703 dead_time_short -- the brake channel with the phase channels' dead time
Evidence: [A] ODrive@1734f86 and [A] ODrive@f3a484d (brake-resistor dead-time violation check and a polarity bug).

C bug:
```c
set_deadtime(BRAKE_CH, 40);   /* ns, copied from the phase channels; the brake FETs turn off slower: shoot-through */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 40ns..=50ns);
task regen(brake: Pwm) { brake.duty(0%) commit at tim1.update; }
run regen(brake) every 20us deadline 20us budget 4us;
```
Expected: `C53703 dead_time_short`, layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K6b, at `src/main.qz:2:77`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
task regen(brake: Pwm) { brake.duty(0%) commit at tim1.update; }
run regen(brake) every 20us deadline 20us budget 4us;
```
Correct C:
```c
set_deadtime(BRAKE_CH, 100);  /* from the brake FETs' t_d_off + t_f - t_d_on + driver skew + margin, worked by hand */
```
Why better: the brake chopper is a bridge with its own derived dead-time row, so its channel is proved against its own FETs, not the phase FETs.

Test:
```toml
# board: esc_a + cuprite:esc_a.brake_a.dead_time
schema = 1
code = "C53703"
slug = "dead_time_short"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:77"
message_contains = ["brake_a", "t_dead_ctl"]
witness = {}
[accept]
allow = []
```
