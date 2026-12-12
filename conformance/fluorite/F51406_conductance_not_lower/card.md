# F51406 conductance_not_lower (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51406 conductance_not_lower (fluorite)`.

Rule: A `bound: .upper` record leaves the rows that depend on it unproved (report); the join then prints the absence codes.

## Rationale card

**FL-C22 -- an optimistic conductance proving a temperature limit.** *(Design-review class: a spreading path computed as a one-column path overstates its conductance; no mined commit.)*

Naive: a pad wider than the tab treated as a full-area column.
Fluorite, refused: a `bound: .upper` record on the path of a proved row -- `F51406 conductance_not_lower` (report), rows `unproved: conductance_upper`.
Fluorite, correct: a one-column path (`bound: .lower`), or `identify(contact)` on the hematite side.
Why: only a guaranteed lower conductance bounds a temperature from above.
Case: `conformance/fluorite/F51406_conductance_not_lower/`.
