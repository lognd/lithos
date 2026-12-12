# H52015 contact_area_exceeds_face (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52015 contact_area_exceeds_face (hematite)`.

Rule: Contact `area` does not exceed either end's face area (`area.hi <= face_area.lo`).

## Rationale card

**HE-C22 -- a contact area larger than its pad.** *(no external evidence: definitional.)*

Naive: `area: 400[mm^2]` on a 100mm^2 pad.
hematite, refused: `H52015 contact_area_exceeds_face`.
hematite, correct: at most the face area.
Why: area beyond the face carries no flux and overstates the conductance.
Case: `conformance/hematite/H52015_contact_area_exceeds_face/`.
