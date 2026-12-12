Status: current

Rule: E8: a driver's `voh_min`/`vol_max` meets the receiver's `vih_min`/`vil_max` at the same corner; fixture `fx_out18` (1.8 V logic, `voh_min` 1.35V) cannot drive `fx_in` (`vih_min` 2.0V).

Refused, `C50801 logic_level`: `part a: fx_out18;` (src/board.cup)

Fix: `part a: fx_out;` (src/board.cup)
