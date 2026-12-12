# H52005 contact_incomplete (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52005 contact_incomplete (hematite)`.

Rule: A heat mate's contact record is complete; bulk filler `k` alone is never accepted.

## Rationale card

**HE-C14 -- bulk filler conductivity used alone.** *(no external evidence: definitional; a filler's bulk conductivity excludes its two interfaces.)*

Naive: `.filler(k: 5.0[W/(m*K)])`.
hematite, refused: `H52005 contact_incomplete`.
hematite, correct: `k`, `t`, `r_contact`, or `impedance @ pressure`.
Why: the interfaces are part of the series resistance.
Case: `conformance/hematite/H52005_contact_incomplete/`.
