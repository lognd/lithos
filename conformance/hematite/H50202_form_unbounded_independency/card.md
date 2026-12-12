# H50202 form_unbounded_independency (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H50202 form_unbounded_independency (hematite)`.

Rule: Under `.iso_gps(.independency)` a `clearance` check on a size datum with no written form zone reads an unbounded form.

## Rationale card

**HE-C18 -- ISO independency with no form control on a clearance.** *(no external evidence: definitional; the independency principle bounds form only by a written zone.)*

Naive: `tolerancing: .iso_gps(.independency)` and a bare size on a clearance.
hematite, refused: `H50202 form_unbounded_independency`.
hematite, correct: `flatness:` on the face, or `.iso_gps(.envelope)`.
Why: without the envelope reading a size says nothing about form.
Case: `conformance/hematite/H50202_form_unbounded_independency/`.
