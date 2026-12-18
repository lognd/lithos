Status: current; red until T8 (E5, E6); stub until the pack reader exists

Rule: 7.11 policy pack (decision N14-L598): `derating.voltage` and `derating.current` are ratios in (0, 1], bare numbers; a percent, a `pct`, a unit or a value outside (0, 1] is refused at the pack.

Board (src/board.cup):

```
package lib.policy.fx_derate_bad {
  derating.voltage = 90%
}
```

Expected: refused `C53121 derating_ratio_invalid`: derating ratio `90%` of `derating.voltage` outside (0, 1]. Fix: `derating.voltage = 9/10` (an exact rational) or `0.9`. (The pack syntax shown is illustrative; T8 writes the case against the real `std.tables` pack form.)

Fix: `derating.voltage = 0.9`
