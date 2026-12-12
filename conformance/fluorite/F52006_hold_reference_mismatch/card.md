# F52006 hold_reference_mismatch (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F52006 hold_reference_mismatch (fluorite)`.

Rule: A junction-referenced row is read at the junction node, not at an explicitly written pad node.

## Rationale card

**FL-C21 -- junction and pad swapped.** *(Design-review class; no mined commit.)*

Naive: a junction limit compared with a pad temperature.
Fluorite, refused: a junction-referenced row with no `theta_jp` edge -- `F51404 thermal_reference_mismatch`; read at an explicit pad node -- `F52006 hold_reference_mismatch`.
Fluorite, correct: `ta.u1 -> u1.theta_jp -> die` and `cool: .. at die`.
Why: the reference node is derived from the row's `ref`.
Case: `conformance/fluorite/F51404_thermal_reference_mismatch/`.
