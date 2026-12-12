# F51103 ambient_uncovered (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51103 ambient_uncovered (fluorite)`.

Rule: `boundary.temp_amb` must cover every imported `bounds.ambient`.

## Rationale card

**FL-C16 -- the outdoor board in an indoor loop.** *(Design-review class: board ambient wider than the loop's environment; no mined commit.)*

Naive: a loop sized for 15..35 degC carrying a board specified for -20..60 degC.
Fluorite, refused: `boundary.temp_amb` narrower than the row's `bounds.ambient` -- `F51103 ambient_uncovered`.
Fluorite, correct: widen `temp_amb` where the medium admits, or own the gap with `assumed(ambient_uncovered, ..)` on `sink`.
Why: the proof must cover the environment the board was designed for.
Case: `conformance/fluorite/F51103_ambient_uncovered/`.
