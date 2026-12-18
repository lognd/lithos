### Q25513 duty_out_of_range
Status: current

Rule: a run-time `pct<u8>` duty (one count is 1%, `100% = 100`; N14-L491) on a plain `Pwm` channel must have a computed interval inside 0% to 100% (or the channel's `max:`); the refusal names the interval (quartzite 5.1a, 8.1, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn level(x: u8) -> pct<u8> { x.to(pct<u8>, .round, .sat) }
```
Expected: `Q25513 duty_out_of_range` at `src/main.qz:5:5`, naming `0%..=255%`.

Fix (`accept/`): give the value the ranged type `pct<u8, 0%..=100%>`, or pass a `Saturating<Pwm>` handle.
