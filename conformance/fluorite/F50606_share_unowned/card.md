# F50606 share_unowned (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50606 share_unowned (fluorite)`.

Rule: A `share` on parallel pumps needs `coupling` or `controlled_by`.

## Rationale card

**FL-C14 -- parallel pumps with nobody owning the split.** *([A] https://github.com/e2nIEE/pandapipes/issues/693 (2025-02-14: parallel water pumps not converging).)*

Naive: two pumps in parallel declared equal by assumption; in operation one runs faster and the other dead-heads.
Fluorite, refused: `share .equal` with neither `coupling` nor `controlled_by` -- `F50606 share_unowned`.
Fluorite, correct: `share .equal controlled_by quartzite:plant_fw in_modes [pumping]` (quartzite proves one port drives both) or `coupling .common_shaft`.
Why: an equal split is a fact only on a common shaft; otherwise someone must prove it.
Case: `conformance/fluorite/F50606_share_unowned/`.
