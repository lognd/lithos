# What 1.0 is

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page says what the release 1.0 of quartzite and cuprite promises, what it leaves out, and when it is done. It goes before every older sentence about a release number. The answers to the questions that came up on the way are in `RULINGS.md` beside it.

## 0.1 The promise

An engineer describes a board in cuprite and its firmware in quartzite. The compiler refuses a board or a program that breaks a guarantee of 0.4, and says why in one sentence. From what it accepts it builds an image that runs on the hardware, and it says in its report what it does not look at.

A program that 1.0 accepts is accepted by every 1.x and means the same there: the same edges in the same ticks, the same bytes on its lines, the same verdicts of its tests. A later 1.x may refuse such a program for one of three reasons only, and its release notes name each case with its code:

1. The program came through a hole in a guarantee or a defect of the tools.
2. A number of a part or a chip was wrong, and the program or its board rests on it.
3. Its code became longer, and it no longer fits its time, its stack or the flash.

## 0.2 What is in

A rule, a form, a code or a part of the library is in 1.0 when at least one of these holds:

- **G**: a guarantee of 0.4 fails without it;
- **P**: a reference program of 0.3 needs it;
- **S**: it catches a habit from C, C++, Arduino, Rust or Python by its spelling and needs no design.

Everything else is out. Its forms are refused with the name of the release that will have them. Its words stay free as names, because a later form begins with its word, followed by something that cannot follow a name at that place. Its codes get the tier `1.x` or `later`, or they are retired. Of two rules with the same guarantee the smaller one is in. A rule that no program can check, by a reference with vectors and a second program that agrees, is no guarantee: the report shows it as an open row, or it is out.

## 0.3 The reference programs

The ten examples of the repository, finished, with nothing left in their `gaps/` directories: blinky, button, hello, hello_blink, fade, adc_batt, bldc_esc, quad_fc, apogee_fc, grow_node, all on an STM32G474 (Cortex-M4F). The first six run on one board that a reader can buy, the NUCLEO-G474RE. Three more, because one processor shows no portability:

| Program | Processor | Why this one |
|---|---|---|
| `uno_button` | ATmega328P | on the Arduino Uno R3, the board that most beginners own; one level of interrupts, 2 KB of RAM |
| `winder` | ATmega32U4 | a small machine of our own design: a coil winder with stepper, encoder, limit switches and a console |
| `pico_adc` | RP2040, one of its two cores | on the Raspberry Pi Pico; Cortex-M0+: no threshold for interrupts, no divide instruction, chained channels of the copy hardware |

## 0.4 The guarantees

G1 to G13 of page 20 for programs, and G16 for boards: if `lithos check` accepts a board without an open row, no pin and no part sees a voltage or a current outside the limits that the part files state, in every settled state of the board. The guarantees about derived plants (G14) and about kernels (G15) are not in 1.0.

## 0.5 What ships

- **Tools.** One archive each for Linux x86_64, Windows x86_64 and macOS arm64. One command `lithos` with `new`, `check`, `build`, `test`, `flash`, `console`, `fmt`, `explain`, `show`, `release`, `lsp` and `help`; `qz` and `cup` under it. `flash` writes the four boards of the bench over their USB cable alone, through the drive of the Nucleo and of the Pico and the boot loaders of the Uno and of the ATmega32U4, and a board of one's own through a debug probe; it writes program pages and nothing else. The program that drives a probe is not in the archive; where it is missing, the message has the line that installs it. A server for editors: messages, types under the cursor, go to the definition, format.
- **Back ends** for Thumb (M0+ and M4F) and AVR, each compared with a C compiler and with an emulator.
- **Fact files** of the four processors, each number with its place in the data sheet. Blocks: pins, external edges, serial ports, SPI, I2C, ADC, timers and PWM, copy hardware, flash storage, watchdog, CAN on the G474.
- **Library**: control (PID, filters, ramps, the transforms of a motor, `vec3`, a quaternion), tables, text, the policy, queues, rings.
- **Boards**: cuprite with modules, the electrical rules, reading a KiCad netlist, comparing a finished `.kicad_pcb` with the board file, writing a netlist and a list of parts.
- **Text**: a tutorial from the first LED to a motor, one page each for readers who come from C and from Rust, an explanation for every code.

## 0.6 What is out

- The proof that the answer to a wait is really sent. In 1.0 every wait outside a background task has a limit, and every wait for an event has another context that signals it again and again.
- The budget timer, every way to survive a fault, the statements `hold` and `atomic`, `flags`, variants beside debug and release.
- Kernels, several cores, derived plants, claims about an architecture, secret types, update slots, the unit `at angle`, calibration protocols, functions that improve with time.
- The commands beside those of 0.5. One report says in plain words what was proved, tested and assumed.
- Letters outside ASCII in names and comments.
- Galena, hematite and fluorite. Their texts stay in the repository as drafts, no crate of theirs is built.

`RULINGS.md` has the full list and the reasons.

## 0.7 When it is done

| Id | Criterion | How it is measured |
|---|---|---|
| X1 | every code of 1.0 has a full case, both sides run | the runner in CI; no stub of 1.0 is left |
| X2 | all 13 reference programs build from a clean clone with one command, with no open row but counted waivers; two runs give the same bytes, on one system and between the three | CI |
| X3 | the bring-up plan passes on one board of each processor, every measured response time lies under its bound | records of the bench |
| X4 | for each guarantee a generator of programs, the checker and an executor: at least 60 of 100 programs (15 of 100 boards) are accepted, in one million no accepted one breaks it, and with any one rule switched off the job finds one that does | nightly job |
| X5 | the back ends agree with the C compiler and the emulator on one million random functions | nightly job |
| X6 | the largest reference program is checked in under 2 s, after a change of one line in under 0.3 s; a board of 1000 parts in under 2 s | CI on the gated host |
| X7 | every page of the tutorial builds; every code has an explanation with a wrong and a right program | CI |
| X8 | readers who never saw the language explain the programs of the tutorial, 9 of 10 right | reader poll |
| X9 | grammar, words and codes are frozen; no open design ticket of 1.0 | the register |
| X10 | install, new project, LED blinks on the NUCLEO-G474RE: under five minutes on each of the three hosts | a script, and one person for each host |
| X11 | neither `qz` nor `cup` answers `not built`: every text is accepted, or refused with a code | the runner, and the generators of X4 |
| X12 | a second candidate, which corrects one number and one operator, takes over each project of the first: updated, checked, built and flashed without an edit | a record, and the job over the kept programs |

X1, X2 and X7 are measured with the programs of the three archives.

## 0.8 The milestones

| Version | Content | Done when |
|---|---|---|
| 0.1.0 first boards | blinky, button, hello, hello_blink, fade, adc_batt: checks, image, tests on the emulator | the six build, their tests run, the board blinks on the bench |
| 0.2.0 the motor | bldc_esc | its outputs are printed on the gated host |
| 0.3.0 flight and field | quad_fc, apogee_fc, grow_node: buses, storage, modes, errors, sleep, CAN | their `gaps/` are empty |
| 0.4.0 other processors | uno_button, winder, pico_adc: AVR and Cortex-M0+ | the three run on the emulator and on the bench |
| 1.0.0 the freeze | every code of 1.0, the editor server, the archives, the tutorial, X1 to X12 | 1.0.0 is tagged |

A release number is not a tier word. In the older tables `v1` is a column for kernels and large processors. At the freeze a script gives every code and every word the release that `CODES_1_0.tsv` and the table of words state; `v0`, `v0.5` and `v1` then stand in no table.
