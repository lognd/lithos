# F50207 high_point_unvented (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50207 high_point_unvented (fluorite)`.

Rule: Every local elevation maximum has an `air_vent` or a counted assumption.

## Rationale card

**FL-C9 -- the air lock at the top of the run.** *([C] plumbing practice: air collects at local high points and blocks flow; no mined commit.)*

Naive: a supply pipe that rises over a beam with no vent.
Fluorite, refused: a local elevation maximum with no `air_vent` -- `F50207 high_point_unvented`.
Fluorite, correct: `fittings: [air_vent]`, or a counted `assumed(high_point_vented, ..)`.
Why: high points are derived from the declared rises, so they cannot be overlooked.
Case: `conformance/fluorite/F50207_high_point_unvented/`.
