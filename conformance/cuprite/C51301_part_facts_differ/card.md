Status: current

Rule: E13: the facets of one identity agree on pin set and package, and `any_of` alternates share the facet `package` string and pin set (7.12); fixture `fx_reg_dsk` is a DSK package beside the DRC package of `fx_reg_drc`.

Refused, `C51301 part_facts_differ`: `part u1: any_of(fx_reg_drc, fx_reg_dsk);` (src/board.cup)

Fix: `part u1: any_of(fx_reg_drc, fx_reg_drc2);` (src/board.cup)
