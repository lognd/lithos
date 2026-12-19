Status: current

Rule: Alternates (7.12): `any_of` members that agree on package and pin set but whose guaranteed output voltage bands (5.0V +/- 2% and 3.3V +/- 2%) have an empty intersection leave no set to prove over; the slot is refused, witness naming the field and the disjoint bands.

Refused, `C53124 any_of_guarantee_empty`: `part u1: any_of(fx_reg5, fx_reg33_lin);` (src/board.cup)

Fix: `part u1: any_of(fx_reg_a, fx_reg_b);`, members whose bands intersect (src/board.cup)
