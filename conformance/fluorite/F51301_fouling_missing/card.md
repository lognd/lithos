# F51301 fouling_missing (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51301 fouling_missing (fluorite)`.

Rule: Every exchanger declares `fouling`.

## Rationale card

**FL-C12 -- the exchanger that stayed clean forever.** *([B] TEMA Standards: fouling resistances are design inputs of every shell-and-tube rating.)*

Naive: a clean UA used for end-of-life performance.
Fluorite, refused: an `Exchanger` with no `fouling` -- `F51301 fouling_missing`.
Fluorite, correct: `fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life)`, or a counted `fouling_zero` assumption.
Why: fouling is stated over life and the worst corner is proved.
Case: `conformance/fluorite/F51301_fouling_missing/`.
