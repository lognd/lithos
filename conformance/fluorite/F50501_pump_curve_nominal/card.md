# F50501 pump_curve_nominal (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50501 pump_curve_nominal (fluorite)`.

Rule: A nominal pump curve is refused; a band, grade or bounded `sizing` is required.

## Rationale card

**FL-C7 -- the pump that delivers exactly its curve.** *([B] ISO 9906 acceptance grades: a pump meets its curve only within a grade tolerance.)*

Naive: `curve: 36m - 50m * pow(Q / 1[L/s], 2)`, a nominal curve.
Fluorite, refused: a nominal curve -- `F50501 pump_curve_nominal`.
Fluorite, correct: `curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b)`.
Why: every pump is a band whose width comes from its acceptance grade.
Case: `conformance/fluorite/F50501_pump_curve_nominal/`.
