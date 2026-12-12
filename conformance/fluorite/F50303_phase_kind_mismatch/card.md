# F50303 phase_kind_mismatch (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50303 phase_kind_mismatch (fluorite)`.

Rule: A node that can be `.two_phase` meets an element that accepts `.liquid` only.

## Rationale card

**FL-C5 -- NPSH at the nominal temperature.** *([C] pump cavitation at the hot end of the operating range; no mined commit.)*

Naive: NPSH available computed at the design-point water temperature; on a hot day the vapour pressure rises and the pump cavitates.
Fluorite, refused: cannot be spelled: `npsh_a` always reads vapour pressure at the node box's upper temperature edge; a node that can flash is `F50303 phase_kind_mismatch`.
Fluorite, correct: as 8.1 (`rule npsh: npsh_a(res -> p1.in) - p1.npsh_r >= 1.0m;`).
Why: a `wc`-only limit is checked at its worst corner, never at a nominal point.
Case: `conformance/fluorite/F50303_phase_kind_mismatch/`.
