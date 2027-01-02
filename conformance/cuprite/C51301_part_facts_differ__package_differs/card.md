Status: current

Rule: E13 (7.5, 7.3b): the facets of one identity, and the `any_of` alternates of one slot, agree on pin set and package; case: two `any_of` alternates in a DRC and a DSK package.

Refused, `C51301 part_facts_differ`: `part u1: any_of(fx_reg_drc, fx_reg_dsk);` (src/board.cup)

Fix: `part u1: any_of(fx_reg_drc, fx_reg_drc2);` (src/board.cup)
