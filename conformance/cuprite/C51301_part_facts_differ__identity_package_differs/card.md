Status: current

Rule: E13 (7.5, 7.3b): the facets of one identity, and the `any_of` alternates of one slot, agree on pin set and package; case: one identity `lib.fx.fx_dup_pkg` loaded with a DRC facet and a DSK facet.

Refused, `C51301 part_facts_differ`: `part u1: fx_dup_pkg;` (src/board.cup)

Fix: `part u1: fx_dup_same;` (src/board.cup)
