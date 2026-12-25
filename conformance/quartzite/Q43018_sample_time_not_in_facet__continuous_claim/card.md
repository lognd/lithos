### Q43018 sample_time_not_in_facet
Status: current

Rule: Q43018 sample_time_not_in_facet: `adc2.claim(continuous, min_sample_time:)` states a sample time the `sample` record of the block does not list (5.1a rule 8, slice 3 wave W5).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.3us);
```
Fix (`accept/`): `min_sample_time: 0.5us`, a time of the record at the converter clock.

The board is the `esc_a` fixture; the lines follow the preamble of `examples/bldc_esc/firmware/esc.qz`.

Test:
```toml
schema = 1
code = "Q43018"
slug = "sample_time_not_in_facet"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:1:58"
message_contains = ["min_sample_time", "0.3us"]
witness = {}
[accept]
allow = []
```
