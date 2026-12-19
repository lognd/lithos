Status: current

Rule: Alternates (7.12): a slot with one regulator and no alternate has no intersection to be empty; the plain facet is accepted.

Refused, `C53124 any_of_guarantee_empty`: `part u1: any_of(fx_reg5, fx_reg33_lin);` (src/board.cup)

Fix: `part u1: fx_reg33_lin;` (src/board.cup)
