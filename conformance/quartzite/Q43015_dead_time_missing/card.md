### Q43015 dead_time_missing
Rule: a complementary channel (`out_n:`) without `dead_time:` (5.1a rule 3). Layer: quartzite stage 4 (QMIR: resources and claims).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh);
```
Fix (`accept/`): add `dead_time: 95ns..=105ns`.

Test:
```toml
schema = 1
code = "Q43015"
slug = "dead_time_missing"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:46"
message_contains = ["out_n", "dead_time"]
witness = {}
[accept]
allow = []
```
