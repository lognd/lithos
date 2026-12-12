# H51301 factor_without_source (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51301 factor_without_source (hematite)`.

Rule: Every load case has a `factor` with a `source`.

## Rationale card

**HE-C24 -- a safety factor absent.** *(no external evidence: definitional.)*

Naive: a load case with no `factor`.
hematite, refused: `H51301 factor_without_source`.
hematite, correct: `factor: 1.5 source "FAR 25.303"`.
Why: a factor is a requirement with an owner.
Case: `conformance/hematite/H51301_factor_without_source/`.
