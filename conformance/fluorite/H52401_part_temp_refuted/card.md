# H52401 part_temp_refuted (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### H52401 part_temp_refuted (fluorite)`.

Rule: fluorite refutes a `part_temp` row when a node standing for the part exceeds its band's upper end at a witness corner (3.1; fluorite, the emitter, holds this case).

## Rationale card

**FL-C25 -- the no-flow hold that lasted too long.** *(Design-review class; no mined commit.)*

Naive: a pump trip analysed as safe for "a while".
Fluorite, refused: `holds_for: 10min` -- `R25901 outside_validity_domain`, `C53904 thermal_intent_refuted`, `H52401 part_temp_refuted` (8.4).
Fluorite, correct: a shorter hold, or a `trace`.
Why: the RC bound holds for the stated time and no longer.
Case: `conformance/fluorite/H52401_part_temp_refuted/`.
