### Q43018 sample_time_not_in_facet
Rule: an ADC claim whose `min_sample_time:` is not one of the facet's `t_sample_options` (5.1a rule 8). Layer: quartzite stage 4 (QMIR: resources and claims).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let adc1 = board.adc1.claim(trigger: tim1.update, offset: 0ns, min_sample_time: 0.3us);
```
Fix (`accept/`): `min_sample_time: 0.5us` (a facet option).

Test:
```toml
schema = 1
code = "Q43018"
slug = "sample_time_not_in_facet"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:81"
message_contains = ["min_sample_time", "0.3us"]
witness = {}
[accept]
allow = []
```
