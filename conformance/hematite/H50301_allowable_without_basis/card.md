# H50301 allowable_without_basis (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H50301 allowable_without_basis (hematite)`.

Rule: A strength read by a check carries a basis; `typ` is not a basis.

## Rationale card

**HE-C8 -- a typical value in a strength check.** *([B] MMPDS basis definitions (A-basis, B-basis, S-basis): an allowable is a statistical lower bound, a typical value is not.)*

Naive: `yield_strength: 276MPa typ` from a vendor sheet.
hematite, refused: `H50301 allowable_without_basis`.
hematite, correct: `241MPa basis .b_basis source "<clause>"`.
Why: a number without a basis says nothing about how many parts are weaker.
Case: `conformance/hematite/H50301_allowable_without_basis/`.
