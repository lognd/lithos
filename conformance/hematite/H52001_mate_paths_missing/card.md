# H52001 mate_paths_missing (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52001 mate_paths_missing (hematite)`.

Rule: A query crosses only mates listing its projection.

## Rationale card

**HE-C15 -- a mate with no projection list.** *(no external evidence: definitional.)*

Naive: `mate m: Fixed { a: .., b: .. }` crossed by a stack.
hematite, refused: `H52001 mate_paths_missing`.
hematite, correct: `paths: [stack]` (or `[]` for a placement-only mate).
Why: which analyses cross a joint is a design statement, not an inference.
Case: `conformance/hematite/H52001_mate_paths_missing/`.
