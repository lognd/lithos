# F51002 property_error (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51002 property_error (fluorite)`.

Rule: A property query that fails on a single-phase sub-box (a producer `Result.err` other than `Flash`, 2.6) is refused with the producer's error.

## Rationale card

**FL-C23 -- the property call that failed quietly.** *([A] https://github.com/CoolProp/CoolProp/issues/3342 (2026-08-29: mixture HSU_P flash returns a wrong temperature, half the time silently).)*

Naive: a property library call whose failure returns a plausible number.
Fluorite, refused: a sub-box evaluation error surfaced from the producer's `Result` -- `F51002 property_error`.
Fluorite, correct: a narrower box, another formulation, or a fixed implementation.
Why: properties arrive as `Result`s; an error is never a number.
Case: `conformance/fluorite/F51002_property_error/`.
