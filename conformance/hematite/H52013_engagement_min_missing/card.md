# H52013 engagement_min_missing (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52013 engagement_min_missing (hematite)`.

Rule: A `Fastened` mate ending in a tapped datum declares `engagement_min`; no library minimum exists.

## Rationale card

**HE-C11 -- the screw that bottoms or strips.** *(no external evidence: definitional.)*

Naive: `m3x10` into a 5.6mm tapped depth; or no stated minimum engagement.
hematite, refused: `H52010 engagement_bottoms`; `H52007 engagement_short`; `H52013 engagement_min_missing`.
hematite, correct: a `select` over the fastener package and, where needed, a deeper `drill_depth`.
Why: engagement is a stack with two hard bounds, both stated.
Case: `conformance/hematite/H52010_engagement_bottoms/`.
