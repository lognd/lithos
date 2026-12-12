# F51201 theta_ja_unwaived (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F51201 theta_ja_unwaived (fluorite)`.

Rule: A JEDEC `theta_ja` row is not a system path unless waived.

## Rationale card

**FL-C13 -- theta_ja as the system path.** *([B] Texas Instruments SPRA953, Semiconductor and IC Package Thermal Metrics: theta_ja describes a JEDEC test board and is not a predictor for a system.)*

Naive: junction temperature = ambient + P * theta_ja from the datasheet.
Fluorite, refused: a `g` edge read from `std.jedec.theta_ja(..)` -- `F51201 theta_ja_unwaived`.
Fluorite, correct: the hematite heat path and a sourced film edge to ambient.
Why: the JEDEC board is not this assembly.
Case: `conformance/fluorite/F51201_theta_ja_unwaived/`.
