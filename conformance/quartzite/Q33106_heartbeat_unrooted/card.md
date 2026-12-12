### Q33106 heartbeat_unrooted
Rule: a heartbeat net written anywhere other than the supervision root (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() { board.hb.toggle(); }
run blink() every 1ms deadline 1ms budget 5us;
supervise root: Watchdog(board.iwdg) every 250ms heartbeat board.hb every 1ms startup 1.5s window 50% { leaf blink within 2ms; }
```
Fix (`accept/`): delete `board.hb.toggle();` (the root's `heartbeat` clause beats `hb`).

Test:
```toml
# board: esc_f + cuprite:esc_f.heartbeat
schema = 1
code = "Q33106"
slug = "heartbeat_unrooted"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:16"
message_contains = ["hb", "root"]
witness = {}
[accept]
allow = []
```
