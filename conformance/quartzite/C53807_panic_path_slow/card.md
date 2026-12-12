### C53807 panic_path_slow
Rule: CU-B2 row 1 refuted: with `break: .idle_levels` no break path is admitted, so the IWDG fallback bound exceeds `t_bridge_off_max` (23.5). Layer: quartzite proving step as the CANON K6a commit owner (cuprite-owned row; the code's stage digit is cuprite's), CANON K37 row 1.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .idle_levels);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
task current(ph_a: Pwm) { ph_a.duty(0%) commit at tim1.update; }
run current(ph_a) every 50us deadline 40us budget 18us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf current; }
```
Fix (`accept/`): `break: .outputs_disabled`.

Test:
```toml
# board: esc_a + cuprite:esc_a.hard_fault
schema = 1
code = "C53807"
slug = "panic_path_slow"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:71"
message_contains = ["hard_fault", "idle_levels"]
witness = {bound = "8ms"}
[accept]
allow = []
```
