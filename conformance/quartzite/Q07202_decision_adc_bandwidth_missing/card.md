### Q07202 decision_adc_bandwidth_missing
Status: current

Rule: adc bandwidth undecided (quartzite 12.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);
let vbus = adc2.ch(3).sense(from: board.v_bus);
```
Expected: `Q07202 decision_adc_bandwidth_missing` at `src/main.qz:2:1`.

Fix (`accept/`): write the band of the signal, `bandwidth 5kHz alias_margin 20dB` (the G.1 line).
