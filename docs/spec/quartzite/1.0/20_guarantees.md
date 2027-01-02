# 20. The guarantees and what they rest on

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

When the tools accept a program and its board, the promises of this page hold: on every way through the program, in every order of its interrupts, on every board that is built like its file. This page lists the promises, says how each one is tested, what all of them take for granted, and what nobody has looked at. Read 20.6 before you order a board.

## 20.1 What you read

Every report ends its rows with what no build can check (18.10):

```text
TRUSTED   taken for granted, or looked at by no build
  The parts keep the limits of their data sheets, and their files copy them right: u2, d1, r_led, r_ledpd, c_d2.
  The board is built as blink_board.cup says, and j1 brings what stands there.
  7 more lines that are the same for every program
  u2: no capacitor is checked at its supply pins.
  u2, d1: nobody has computed how warm they get.
  j1: no surge on it was looked at.
  This report is no certificate, and the licence of the tools gives no warranty.
```

The commonest mistake is to read *accepted* as *right*. The tools refuse what breaks a promise of this page. That a lamp should blink twice and not once is the matter of a test (chapter 17).

## 20.2 What is promised for a program

| | Promise | Chapters | Judged by |
|---|---|---|---|
| **G1** | **Every operation has a meaning.** A value that nobody set is never read, no index leaves its array, no number is cut off, wrapped or divided by zero without a word in the text that says what then happens. What can still go wrong in a run is an outcome that a line answers, or a panic at a place that the report lists. | 3, 5, 6 | `number_law.py` `floats.py` `facts.py` `outcomes.py` |
| **G2** | **Nobody sees half a change, and no change is lost.** Memory that a transfer fills belongs to the transfer until it has ended. | 7, 11 | `waits.py` |
| **G3** | **Every handle has one owner.** A pin, a block, a buffer or a transfer is in one place at a time. On every way out of a body, errors and limits included, it is given away once or is back. | 7 | that of chapter 7 |
| **G4** | **No operation in a wrong state.** No flash is erased while it is locked, no buffer read while a transfer fills it, also after an error or a wait that a limit has stopped. | 7 | that of chapter 7 |
| **G5** | **No deadlock.** A `lock` has no wait in it, and its ceiling is raised before it starts, so nobody waits for a lock. A transaction that keeps its ceiling across waits has a limit on each of them and on its loops. No ring of contexts waits without a limit. | 11, 12 | `waits.py` `i2c.py` |
| **G6** | **A lower context holds up a higher one seldom and briefly:** once before a release starts and once after each of its waits outside a transaction, each time for one section or transaction. | 12 | `response_times.py` |
| **G7** | **Every release ends.** Each loop of a task with a deadline, a handler and a function has a bound, no function calls itself, and the stack holds the deepest path. | 6, 11, 15 | `waits.py` `image_sums.py` |
| **G8** | **Every release ends before its deadline,** if its budgets hold. One that is late all the same is noticed: it is an error or a panic. | 12, 14 | `response_times.py` `run_line.py` |
| **G9** | **A watched task that is stuck ends in a reset,** at the latest after the time that the report prints for it. Every task with a stated rate is watched. | 13 | `watchdog.py` |
| **G10** | **A read never gives a value that was stored longer ago than its age allows.** It gives none instead. | 13 | `watchdog.py` |
| **G11** | **No error is lost in silence.** Each outcome that can be absent or an error has a line that answers it, and the report lists each place that drops one. A watched task that does nothing but fail ends in a panic. | 6, 14 | `outcomes.py` `run_line.py` |
| **G12** | **Every fault ends with safe pins within the time that the report prints, then a record and a reset**: a panic, a fault of the processor, a full stack (neither is noticed on an ATmega, 14.2), an interrupt that nothing binds, a release that is late, a task without a sign of life. A record that no program has been told yet stays in the place of the new one (15.3). A core that stands still has no such path: its outputs stay as they are until the watchdog resets it (13.6). On an RP2040 the watchdog has the crystal as its clock: if that stops nothing resets the chip (to check). | 13, 14 | `panic_path.py` `watchdog.py` |
| **G13** | **No wait without an end or an answer.** Outside the background every wait has a limit. In the background it has a limit, or another context that can answer it from every state that the program reaches. That the answer is really sent is not promised; the watchdog finds a task that waits too long. | 11 | `waits.py` |

A row that is open is a promise that is not kept yet for this program. A row that is assumed rests on what stands above it in the report as well. The numbers G14 and G15 belong to later versions.

## 20.3 What is promised for a board

**G16. No part beyond its limits.** On a board that `lithos check` accepts with no open row, with every part inside the numbers of its part file, in every settled state of the supplies and every position of a switch:

- each pin and each part with two ends sees a voltage inside its limits;
- no pin, part or source carries more current than its limit;
- each input has a level that its part reads as high or as low: on a net that a program drives from the moment it drives it, on a line that a select releases while a chip is selected;
- each net marked `safe` is at its off level until the program drives it.

The chapter is 5 of cuprite, the judge `ranges.py`.

## 20.4 How the promises are tested

- Each rule behind a promise has a judge in `ref/`, a short program that answers for any input what the rule says. A second program that does not know the rule, but walks through all orders, all inputs or all moments, has agreed with it on at least 100,000 random cases, and has found each of its wrong versions. For whole boards (cuprite 4.9) the cases are fewer, since each is solved as a circuit at thousands of points. Each chapter has the numbers.
- What the compiler makes of a program is judged by `low_level.py`, `low_level_run.py` and `avr_tail.py` (chapters 10 and 23), by a C compiler and by a second emulator.
- No version of the tools goes out before a search was made for each promise: a million random programs and boards, those that are accepted run on the simulated board, and none breaks it. For each rule behind the promise the same search, with this one rule switched off, has to find one that does.

## 20.5 What they take for granted

| | Taken for granted | What shows that it is wrong |
|---|---|---|
| 1 | Each part keeps the limits of its data sheet, and its file copies them right. | nothing in the tools; the file names document and page |
| 2 | The blocks of the processor do what the manual says, and the fact file copies it right. The published faults of the chip stand in a table beside it, each with its answer. | the step `start` of the bring-up; the models of the simulated board are compared with real chips |
| 3 | The board is built as its file says: the right parts, the right way round, sound joints. | the step `supplies`, and your own |
| 4 | The world keeps to what is written about it: what a connector brings, how warm the air is, how often a sensor reports. | nothing; the report lists each such number under ASSUMED |
| 5 | The clock runs inside its band. | one time that is measured with another clock |
| 6 | A release needs no more than its budget. The tools count the instructions of its longest path with the waits of the flash and hold the upper end against the budget. They count, they do not prove. | the step `times`; a release that is late. One that takes too long and is still in time is not noticed |
| 7 | One processor runs the program, and nobody else writes into its memory and its blocks: no debugger, no second core. | nothing |
| 8 | Memory keeps its bits: the RAM through a reset, the flash for as many erases and years as its sheet says. | the check of the stored record at each start, for the store alone |
| 9 | The tools are right. | 20.4 |
| 10 | The image on the chip is the one of the report. | it is read back after writing; its hash stands in the report and in the record of a panic |
| 11 | A C function keeps its contract. | in a test every call is watched, its time, its stack and each address that it uses; on the board the step `times` (chapter 19) |

**What a waiver takes away.** A number that somebody `assumed(..)` is one more line of this table. `supervision.watchdog: optional` takes G9 away, `actuator.safe_state: optional(board.led)` takes G12 away for this net. A test that is left out, or a release without a bench, takes none of the promises: then nobody has seen the program do its work.

## 20.6 What nobody looks at

On a board, and what can happen to one that was accepted:

| Not looked at | What can happen |
|---|---|
| the capacitors at supply pins | the processor resets when a load switches on |
| heat, copper and the width of tracks; only a linear regulator with a `p_max` is checked | a part ages, or switches itself off |
| a crystal and its two capacitors | it starts late, not at all, or runs beside its frequency |
| the current through a coil | the coil saturates, and the switch of its converter burns |
| surges and discharges at connectors | the first plug kills a pin |
| the shape of a footprint | the part does not fit on its pads |
| radio noise, sent and received | the device fails in the test house, or beside a telephone |
| supplies while they rise, fall or dip | a part wakes up in a state that nobody expects |
| the far side of a connector | the other board pulls a line where yours does not expect it |

In a program:

| Not looked at | |
|---|---|
| whether it does what you want | that is for tests, and for the bench |
| whether a reading holds the true value | its ends `.lo` and `.hi` follow from the numbers of the parts. The tools try that for the circuits of their examples, with parts drawn at random inside their bands. It is no promise for yours |
| how old a value was when it was stored | G10 counts from there |
| a handler that is late | nobody knows when its event came |
| the time from an input to the output that follows from it, through several tasks | chapter 12 gives the time of each task |
| other chips after a panic | one on a bus keeps what it was told last |
| people who want to break in | there is no protection but `release.debug_port: locked` |

## 20.7 Not claimed

That a device is safe for people: the promises say what the electronics and the program do, not what follows from it. That an event ever comes. That a device which panics at every start ever gets going. That two boards of one kind behave in the same way inside the bands of their parts.
