### Q07009 hardware_absent
Status: current

Rule: Q07009 hardware_absent. A count claim names a timer whose part row has no `start_count` sequence (12.1). Construct under test: `tim3.count(per_rev: 4096)`. Slice 3 wave W7.

Refusing source (`refuse/src/main.qz`):
```quartzite
let enc = board.tim2.count(per_rev: 4096);
```
Fix (`accept/`): the claim names `tim3`, a timer whose row has the encoder sequence, and whose first two channels the board binds to the encoder nets.
