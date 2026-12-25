### Q06104 clock_peripheral_limit_exceeded
Status: current

Rule: peripheral clock above its limit (quartzite 16). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us, clock: 85MHz..=85MHz);
```
Expected: `Q06104 clock_peripheral_limit_exceeded` at `src/main.qz:1:65`.

Fix (`accept/`): drop the `clock:` argument so the prescaler is chosen from the clock tree (B7 card).

Note: The ADC kernel clock of the stm32g474 is at most 60 MHz (part facet); 85 MHz is sysclk / 2.
