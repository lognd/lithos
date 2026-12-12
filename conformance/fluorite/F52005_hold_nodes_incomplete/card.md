# F52005 hold_nodes_incomplete (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F52005 hold_nodes_incomplete (fluorite)`.

Rule: A `hold` set must include every node standing for the part.

## Rationale card

**FL-C18 -- the bracket proved at its cold end.** *(Design-review class; no mined commit.)*

Naive: a bracket's temperature checked at the cold-plate face only; the lug near the die runs hotter.
Fluorite, refused: a `hold` set that omits a node standing for the part -- `F52005 hold_nodes_incomplete`.
Fluorite, correct: `hold: pt at [k_mech.die_to_plate.nodes, plate.wall];`.
Why: every node standing for the part is derived from the published path, so none can be skipped.
Case: `conformance/fluorite/F52005_hold_nodes_incomplete/`.
