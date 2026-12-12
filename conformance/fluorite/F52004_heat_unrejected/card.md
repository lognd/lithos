# F52004 heat_unrejected (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F52004 heat_unrejected (fluorite)`.

Rule: A loop with a heat input needs a rejecting element reaching the sink.

## Rationale card

**FL-C8 -- the loop that only stirs its heat.** *(Design-review class: a closed loop with a heat input and no rejecting exchanger; no mined commit.)*

Naive: a cold plate, a pump and pipes, no dry cooler; the loop warms until something trips.
Fluorite, refused: a loop with a heat input and no `Exchanger { heat: out -> wall }` reaching the sink -- `F52004 heat_unrejected`.
Fluorite, correct: 8.1's `dry_cooler` with its `reject` net.
Why: a loop carries heat; it does not dispose of it.
Case: `conformance/fluorite/F52004_heat_unrejected/`.
