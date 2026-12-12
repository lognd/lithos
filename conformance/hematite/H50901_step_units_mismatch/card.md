# H50901 step_units_mismatch (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H50901 step_units_mismatch (hematite)`.

Rule: STEP header units equal `units:`.

## Rationale card

**HE-C21 -- a STEP exported in inches.** *(no external evidence: definitional.)*

Naive: `units: .mm` on an inch file.
hematite, refused: `H50901 step_units_mismatch`.
hematite, correct: the right `units:`.
Why: the header states its units; the request must agree.
Case: `conformance/hematite/H50901_step_units_mismatch/`.
