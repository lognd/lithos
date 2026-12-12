Status: current

Rule: E6: the current enclosure through every element and pin lies inside its rating in every mode; `fx_load` draws 60mA..=80mA in `run`, above the 50mA rating of `fx_reg50`.

Refused, `C50601 current_rating`: `part u1: fx_reg50;` (src/board.cup)

Fix: `part u1: fx_reg150;` (src/board.cup)
