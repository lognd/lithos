### Q03301 route_none
Rule: `adc1.claim(trigger: tim1.break, ..)`: the part facet has no `routes` row from that event to the ADC trigger input (N14-Q288, D10).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let adc1 = board.adc1.claim(trigger: tim1.break, offset: 0ns, min_sample_time: 0.5us);
```
Fix (`accept/`): `trigger: tim1.update`, the route the part states.

Test:
```toml
schema = 1
code = "Q03301"
slug = "route_none"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:2:38"
message_contains = ["tim1.break", "adc1"]
witness = {}
[accept]
allow = []
```
