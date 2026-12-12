# F51102 limit_restated (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51102 limit_restated (fluorite)`.

Rule: A temperature limit for a part with a `temp_assumed` row lives in cuprite only.

## Rationale card

**FL-C17 -- the bound written twice.** *(Design-review class; no mined commit.)*

Naive: a loop pressure limit in the requirement and again as a rule with another number; or a part limit typed into the loop file beside the board's.
Fluorite, refused: a rule restating a demand row -- `F52003 demand_restated`; a part limit beside a `temp_assumed` row -- `F51102 limit_restated`.
Fluorite, correct: one bound, in one place.
Why: two copies of a bound drift apart.
Case: `conformance/fluorite/F52003_demand_restated/`.
