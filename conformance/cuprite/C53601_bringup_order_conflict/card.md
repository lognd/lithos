Status: current

Rule: Bring-up plan (7.15): an authored `bringup` block is checked against the derived order; a step that powers a rail before one it depends on is refused (`v3v3` is fed from `vbat` through `u1`).

Refused, `C53601 bringup_order_conflict`: `step vbat;` (src/board.cup)

Fix: `step vbat;` (src/board.cup)
