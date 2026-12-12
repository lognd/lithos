### C53809 heartbeat_contract_unmet
Rule: CU-B2 row 2 refuted: `2 * d_hb + hb_jitter` exceeds `t_hb_max` (2.1 ms on the fixture) (21.4). Layer: quartzite proving step of the supervision root (cuprite-owned CANON K37 row 2; stage digit cuprite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
task bus() { }
run bus() every 1ms deadline 1ms budget 100us;
supervise root: Watchdog(board.iwdg) every 250ms heartbeat board.hb every 2ms startup 1.5s window 50% { leaf bus within 2ms; }
```
Fix (`accept/`): `heartbeat board.hb every 1ms`.

Test:
```toml
# board: esc_f + cuprite:esc_f.heartbeat
schema = 1
code = "C53809"
slug = "heartbeat_contract_unmet"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:3:75"
message_contains = ["heartbeat", "t_hb_max"]
witness = {bound = "2.1ms"}
[accept]
allow = []
```
