Status: current

Rule: E13 (7.5, 7.3b): the facets of one identity, and the `any_of` alternates of one slot, agree on pin set and package; case: a duplicate facet of one identity that states the same package and pin set is no mismatch, and an `any_of` slot with such a member agrees.

Refused, `C51301 part_facts_differ`: `part u1: fx_dup_pins;` (src/board.cup)

Fix: `part u1: any_of(fx_dup_same, fx_reg_drc);` (src/board.cup)
