### Q43017 dead_time_unrepresentable
Rule: no representable dead time inside the channel's `dead_time:` interval (5.1a rule 1; one tick is 5.9 ns at 170 MHz). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 2ns..=3ns);
```
Fix (`accept/`): `dead_time: 100ns..=120ns`.

Test:
```toml
schema = 1
code = "Q43017"
slug = "dead_time_unrepresentable"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:77"
message_contains = ["dead_time", "2ns"]
witness = {}
[accept]
allow = []
```
