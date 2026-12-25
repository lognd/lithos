### Q07009 hardware_absent
Status: current

Rule: Q07009 hardware_absent. A count claim whose `per_rev - 1` does not fit the timer's counter (12.1). Construct under test: `tim3.count(per_rev: 65537)` on a 16-bit counter. Slice 3 wave W7.

Refusing source (`refuse/src/main.qz`):
```quartzite
let enc = board.tim3.count(per_rev: 65537);
```
Fix (`accept/`): `per_rev: 65536`, the largest count the 16-bit counter holds (reload 65535).
