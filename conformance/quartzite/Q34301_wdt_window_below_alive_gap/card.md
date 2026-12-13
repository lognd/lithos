### Q34301 wdt_window_below_alive_gap
Status: current

Rule: alive bound shorter than the gap between alive reports in some mode (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() { }
run blink() every 10ms deadline 10ms budget 5us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf blink within 5ms; }
```
Fix (`accept/`): an alive bound above the gap `T + J + R` (at least 10ms here): `leaf blink within 50ms;`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34301"
slug = "wdt_window_below_alive_gap"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:65"
message_contains = ["blink"]
witness = {}
[accept]
allow = []
```
