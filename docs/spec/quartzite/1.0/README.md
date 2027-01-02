# quartzite 1.0: the compact reference

Status: current

Up: [quartzite](../README.md)

These pages are the language of the release 1.0, one page for each topic. Where a page and an older text differ, the page holds; the older text says so at its top. A topic whose page is not here yet is still in the older text.

The line under the title of a page has its status: `checked` means that somebody who did not write the page has attacked it with programs of their own and that what they found is repaired, `draft` that only its writer has tested it; a draft goes before the older text too. In a draft with known faults an audit has found some that are not repaired yet: do not build from it.

A rule about soundness has a program under `ref/` that judges it, with vectors, wrong versions that the vectors have to tell, and a second program that comes to the same answers by another way. `ref/checks.tsv` says how they are run; `python3 -I tools/reference_checks.py docs/spec` runs them, and so does CI. The examples are read with [the grammar](02_grammar.md) by `python3 -I tools/reference_grammar.py docs/spec`.

The compiler prints some messages in an older form: a crate fills the places of a text, and it does not know the new ones yet. `TEXTS.tsv` has the texts of these codes; `python3 -I tools/reference_texts.py docs/spec <code>` moves one into [CODES.md](../../CODES.md), in the change in which the crate learns its places.

<!-- the pages: this table is written by the tool that lands them -->
| Page | Title | Status | Where |
|---|---|---|---|
| 00 | [What 1.0 is](00_scope.md) | draft | here |
| 01 | [Programs, files and packages](01_programs.md) | draft | here |
| 01a | [The layout of a file](01a_layout.md) | draft | here |
| 02 | [The grammar](02_grammar.md) | draft | here |
| 02a | [One line of each form](02a_forms.md) | draft | here |
| 03 | [Numbers](03_numbers.md) | checked | here |
| 03a | [What a test proves](03a_what_a_test_proves.md) | draft | here |
| 03b | [Numbers that round: `f32`](03b_f32.md) | checked | here |
| 04 | [Quantities and time](04_quantities_and_time.md) | draft | here |
| 04a | [Bounds, and what is printed](04a_bounds_and_printing.md) | draft | here |
| 04b | [Contacts that bounce, values near a limit](04b_debounce_and_hyst.md) | draft | here |
| 05 | [Enums, layouts and arrays](05_enums_layouts_arrays.md) | draft | here |
| 05a | [Bits and bytes](05a_bits_and_bytes.md) | draft | here |
| 06 | [Functions, bodies and outcomes](06_functions_and_outcomes.md) | draft | here |
| 07 | [Handles](07_handles.md) | draft | here |
| 07b | [Rings and one-shots](07b_rings_and_one_shots.md) | checked | here |
| 08 | [Pins](08_pins.md) | checked | here |
| 09 | [Blocks of the chip: claims and timers](09_drivers.md) | checked | here |
| 09a | [Readings: converters and sensors](09a_readings.md) | checked | here |
| 09b | [Ports and buses](09b_ports_and_buses.md) | draft | here |
| 09c | [Bridges, steppers and encoders](09c_bridges_steps_encoders.md) | checked | here |
| 09d | [CAN, the steps of SPI, memories](09d_can_spi_memories.md) | draft | here |
| 10 | [Tasks, handlers and the runtime](10_tasks_and_handlers.md) | draft | here |
| 10b | [Modes and sleep](10b_modes_and_sleep.md) | draft, with known faults | here |
| 11 | [Sharing and waiting](11_sharing_and_waiting.md) | draft | here |
| 12 | [Response times](12_response_times.md) | draft | here |
| 13 | [The watchdog and the age of data](13_watchdog_and_age.md) | draft | here |
| 14 | [Errors, cleanups and panics](14_errors_and_panics.md) | checked | here |
| 15 | [Start and memory](15_start_and_memory.md) | checked | here |
| 15a | [How the store keeps its promise](15a_the_store.md) | checked | here |
| 16 | [Fact files](16_fact_files.md) | draft | here |
| 16a | [Parts on a bus, and the file of a new chip](16a_parts_and_new_chips.md) | draft, with known faults | here |
| 17 | [Tests and the bring-up of a board](17_tests_and_bringup.md) | draft | here |
| 18 | [What a build says: rows, waivers, the report, the release](18_rows_and_release.md) | checked | here |
| 18a | [`require`: a sentence of your own](18a_require.md) | checked | here |
| 19 | [Calling a C function](19_c_functions.md) | draft | here |
| 20 | [The guarantees and what they rest on](20_guarantees.md) | draft | here |
| 21 | [The library: control](21_library.md) | draft | here |
| 21a | [The library: motor, tables, check sums, numbers from text](21a_library.md) | draft | here |
| 21b | [The library: angles and rotations](21b_library.md) | draft | here |
| 22 | [The command `lithos`](22_the_command.md) | draft | here |
| 22a | [Flash and console](22a_flash_and_console.md) | draft | here |
| 22b | [Installing, editions and limits](22b_installing_and_later_releases.md) | draft | here |
| 23 | [The low-level form](23_low_level_form.md) | draft | here |
| 23a | [What a back end may change](23a_what_a_back_end_may_change.md) | draft | here |
| 23b | [The three cores](23b_the_three_cores.md) | draft | here |
| 24 | [What an image says of itself](24_image_and_files.md) | draft | here |
<!-- end of the table -->

Beside the pages: [RULINGS.md](RULINGS.md), [bounds_proof.md](ref/bounds_proof.md), [evidence_proof.md](ref/evidence_proof.md), [facts_proof.md](ref/facts_proof.md), [handles_proof.md](ref/handles_proof.md), [i2c_proof.md](ref/i2c_proof.md), [image_sums_proof.md](ref/image_sums_proof.md), [library_proof.md](ref/library_proof.md), [low_level_proof.md](ref/low_level_proof.md), [numbers_proof.md](ref/numbers_proof.md), [response_times_proof.md](ref/response_times_proof.md), [store_proof.md](ref/store_proof.md), [waits_proof.md](ref/waits_proof.md), [watchdog_proof.md](ref/watchdog_proof.md).
