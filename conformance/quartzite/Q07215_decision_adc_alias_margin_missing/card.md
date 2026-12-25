### Q07215 decision_adc_alias_margin_missing
Status: current

Rule: alias check with no alias_margin clause while policy.adc.alias_margin is unset (quartzite 12.2, 27.5). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);
let vbus = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz);
```
Expected: `Q07215 decision_adc_alias_margin_missing` at `src/main.qz:2:1`.

Fix (`accept/`): write `alias_margin 20dB` on the sensor (the G.1 line).
