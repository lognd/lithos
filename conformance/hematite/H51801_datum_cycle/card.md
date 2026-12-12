# H51801 datum_cycle (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51801 datum_cycle (hematite)`.

Rule: Datum relations form a DAG; a cycle is refused with the loop printed.

## Rationale card

**HE-C17 -- a DRF built from the toleranced feature itself.** *(no external evidence: definitional.)*

Naive: a DRF from datums a primitive placed on `hole_a` publishes, with `position:` on `hole_a`.
hematite, refused: `H51801 datum_cycle`, printed with the loop.
hematite, correct: a DRF from datums the feature does not place.
Why: measuring a feature against itself is zero by construction.
Case: `conformance/hematite/H51801_datum_cycle/`.
