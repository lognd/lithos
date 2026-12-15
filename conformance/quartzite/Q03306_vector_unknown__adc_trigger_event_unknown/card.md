### Q03306 vector_unknown
Rule: `adc1.take(trigger: tim1.nonsense, ..)`: the event is not in the `generators` record of the timer block.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let adc1 = board.adc1.take(trigger: tim1.nonsense, offset: 0ns, sample_time: 0.5us);
```
Fix (`accept/`): `trigger: tim1.update`, a generator of the timer.

Test:
```toml
schema = 1
code = "Q03306"
slug = "vector_unknown"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:2:37"
message_contains = ["tim1.nonsense"]
witness = {}
[accept]
allow = []
```
