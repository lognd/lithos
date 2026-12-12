### Q43018 sample_time_not_in_facet
Rule: an ADC take whose `sample_time:` is not one of the facet's `t_sample_options` (5.1a rule 8). Layer: quartzite stage 4 (QMIR: resources and takes).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let adc1 = board.adc1.take(trigger: tim1.update, offset: 0ns, sample_time: 0.3us);
```
Fix (`accept/`): `sample_time: 0.5us` (a facet option).

Test:
```toml
schema = 1
code = "Q43018"
slug = "sample_time_not_in_facet"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:76"
message_contains = ["sample_time", "0.3us"]
witness = {}
[accept]
allow = []
```
