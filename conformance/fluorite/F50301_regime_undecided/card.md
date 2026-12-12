# F50301 regime_undecided (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50301 regime_undecided (fluorite)`.

Rule: A Reynolds band that meets the transition band needs `regime: .worst_case` or a narrower state.

## Rationale card

**FL-C6 -- the idle state in the transition band.** *([C] friction-factor uncertainty between Re 2300 and 4000 (Moody chart, transition region); no mined commit.)*

Naive: turbulent friction everywhere; at idle the flow is laminar-to-transitional and the pressure drop is misjudged.
Fluorite, refused: a `Pipe` whose Reynolds band meets the transition band with no `regime` word -- `F50301 regime_undecided`.
Fluorite, correct: `regime: .worst_case`, or a state narrow enough to decide the regime.
Why: an unknown regime is made visible, not silently resolved.
Case: `conformance/fluorite/F50301_regime_undecided/`.
