# H51903 as_made_differs (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H51903 as_made_differs (hematite)`.

Rule: When the as-made band (with `hole_comp`) refutes a claim the nominal proves, both bands are printed.

## Rationale card

**HE-C6 -- the hole that came out undersize.** *(no external evidence cited: the magnitude comes from the shop's own capability row, never from the language.)*

Naive: a nominal 10mm hole made by laser or additive process against a 9.95mm pin.
hematite, refused: the as-made band (`hole_comp`) refutes a fit the nominal proves -- `H51903 as_made_differs`, both bands printed.
hematite, correct: `made_by:` names the operation; resize the nominal (10.2mm).
Why: the part the shop makes is the nominal plus the operation's compensation band.
Case: `conformance/hematite/H51903_as_made_differs/`.
