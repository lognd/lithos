# H52007 engagement_short (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52007 engagement_short (hematite)`.

Rule: Engagement `.wc.lo` is at least `engagement_min`.

## Rationale card

**HE-C10 -- the board thickness that changed upstream.** *(no external evidence: definitional.)*

Naive: the enclosure was checked against a 1.6mm board; the board owner moves to 2.4mm.
hematite, refused: once the `use` line names the new revision, `H52007 engagement_short` and refuted stacks with fix-its.
hematite, correct: specification section 15.1, third edit.
Why: `board_mech` is a hashed, product-published carry; every claim that read a changed field is re-proved by the first `check` that reads it (never `R26005 carry_stale`, lithos 10.1).
Case: `conformance/hematite/H52007_engagement_short/`.

## Rationale card

**HE-C11 -- the screw that bottoms or strips.** *(no external evidence: definitional.)*

Naive: `m3x10` into a 5.6mm tapped depth; or no stated minimum engagement.
hematite, refused: `H52010 engagement_bottoms`; `H52007 engagement_short`; `H52013 engagement_min_missing`.
hematite, correct: a `select` over the fastener package and, where needed, a deeper `drill_depth`.
Why: engagement is a stack with two hard bounds, both stated.
Case: `conformance/hematite/H52010_engagement_bottoms/`.
