# F50401 correlation_out_of_range (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50401 correlation_out_of_range (fluorite)`.

Rule: A boxed coefficient band whose proved difference reaches above its box is refused.

## Rationale card

**FL-C19 -- the heatsink rating at the wrong rise.** *([B] heatsink datasheets state thermal resistance at one temperature rise or airflow; the condition is part of the row; no mined commit.)*

Naive: a resistance measured at 75 K rise used at 15 K rise, where natural convection is weaker.
Fluorite, refused: below its box the band widens to `0..=hi` (note `below_box`, margin lost, 8.2); above it -- `F50401 correlation_out_of_range`.
Fluorite, correct: a band re-sourced with the right `valid` box.
Why: a coefficient is only known inside the condition it was measured at.
Case: `conformance/fluorite/F50401_correlation_out_of_range/`.
