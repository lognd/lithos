# cuprite 1.0: the compact reference

Status: current

Up: [cuprite](../README.md)

These pages are the language of the release 1.0, one page for each topic. Where a page and an older text differ, the page holds; the older text says so at its top. A topic whose page is not here yet is still in the older text.

The line under the title of a page has its status: `checked` means that somebody who did not write the page has attacked it with programs of their own and that what they found is repaired, `draft` that only its writer has tested it; a draft goes before the older text too. In a draft with known faults an audit has found some that are not repaired yet: do not build from it.

A rule about soundness has a program under `ref/` that judges it, with vectors, wrong versions that the vectors have to tell, and a second program that comes to the same answers by another way. `ref/checks.tsv` says how they are run; `python3 -I tools/reference_checks.py docs/spec` runs them, and so does CI. The examples are read with [the grammar](../../quartzite/1.0/02_grammar.md) by `python3 -I tools/reference_grammar.py docs/spec`.

The compiler prints some messages in an older form: a crate fills the places of a text, and it does not know the new ones yet. `TEXTS.tsv` has the texts of these codes; `python3 -I tools/reference_texts.py docs/spec <code>` moves one into [CODES.md](../../CODES.md), in the change in which the crate learns its places.

<!-- the pages: this table is written by the tool that lands them -->
| Page | Title | Status | Where |
|---|---|---|---|
| 01 | [Boards](01_boards.md) | draft | here |
| 01a | [Ports and modules](01a_ports_and_modules.md) | draft | here |
| 02 | [Part files](02_part_files.md) | draft | here |
| 03 | [What a program knows of its board](03_netlist.md) | draft | here |
| 04 | [Signals](04_signals.md) | draft, with known faults | here |
| 05 | [Supplies and limits](05_supplies_and_limits.md) | draft, with known faults | here |
| 06 | [Motors, currents, converters, buses](06_motor_buses_sensors.md) | draft, with known faults | here |
| 07 | [KiCad](07_kicad.md) | draft, with known faults | here |
<!-- end of the table -->

Beside the pages: [ranges_proof.md](ref/ranges_proof.md), [times_proof.md](ref/times_proof.md).
