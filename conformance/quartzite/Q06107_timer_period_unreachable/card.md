### Q06107 timer_period_unreachable
Status: current

Rule: timer period unreachable (quartzite 13.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 7.123457MHz +/- 0.0001%, count: .edge, repeat: 1, break: .outputs_disabled);
```
Expected: `Q06107 timer_period_unreachable` at `src/main.qz:1:29`.

Fix (`accept/`): ask for a rate the 170 MHz timer clock divides to within the tolerance (the G.1 claim).

Note: 170 MHz / 7.123457 MHz = 23.86: the nearest divisor 24 gives 7.0833 MHz, 0.56% off, above 0.0001%.
