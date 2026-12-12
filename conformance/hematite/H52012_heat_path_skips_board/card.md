# H52012 heat_path_skips_board (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52012 heat_path_skips_board (hematite)`.

Rule: A heat path whose first mate stands on a pad's `.opposite` includes the board's bulk term.

## Rationale card

**HE-C13 -- the heat path that skipped the via array.** *(no external evidence: definitional.)*

Naive: a heat path starting at the pad's far side with no board term.
hematite, refused: `H52012 heat_path_skips_board`.
hematite, correct: `conduct(pcb, len: pcb.thickness, area: <pad area>, source_area: <pad area>)` before the mate.
Why: the via array is a series resistance; leaving it out overstates the lower bound fluorite relies on.
Case: `conformance/hematite/H52012_heat_path_skips_board/`.
