### Q25513 duty_out_of_range
Status: current

Rule: a run-time decimal duty on a plain `Pwm` channel must have a computed interval inside 0% to 100% (or the channel's `max:`); the refusal names the interval (quartzite 5.1a, 8.1, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
fn level(x: pct<u16>) -> pct<u16> { x }
task chop(brake: Pwm) {
    state p: pct<u16> = 50%;
    brake.duty(level(p)) commit at tim1.update;
}
run chop(brake) every 20us deadline 20us budget 4us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf chop; }
```
Expected: `Q25513 duty_out_of_range` at `src/main.qz:6:16`, naming `0%..=655.35%`.

Fix (`accept/`): give the value the ranged type `pct<u16, 0%..=100%>` (alias `Duty`), or pass a `Saturating<Pwm>` handle.
