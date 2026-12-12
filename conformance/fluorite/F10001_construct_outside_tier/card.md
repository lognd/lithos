# F10001 construct_outside_tier (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F10001 construct_outside_tier (fluorite)`.

Rule: A v0.5 construct (`Fan`, `Duct`, `Grille`, `Filter`, a gas medium) in a workspace that pins fluorite v0.

## Rationale card

**FL-C31 -- the tier leak.** *(Process class; no mined commit.)*

Naive: a fan written into a v0 workspace.
Fluorite, refused: `F10001 construct_outside_tier`.
Fluorite, correct: wait for v0.5, or model the airflow as a sourced `boundary` axis.
Why: a workspace pins its tier.
Case: `conformance/fluorite/F10001_construct_outside_tier/`.
