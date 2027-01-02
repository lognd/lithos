# 3. What a program knows of its board

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A program names no pin, no address and no resistor. It names things of the board file, and what it has to know of them it gets from the *netlist*, which `lithos check` writes for every board that it accepts. This page lists what a program can name, and each number that it is told. Facts go one way, from the board to the program.

## 3.1 What you write and what you read

A board with a cell, an LED and a key:

```cuprite
board logger rev b {
    part u2: lib.st.stm32g474ceu6;
    part r_t: generic.resistor { r: 1Mohm +/- 1%, size: 0402 }
    part r_b: generic.resistor { r: 1Mohm +/- 1%, size: 0402 }
    part c_b: generic.capacitor { c: 100nF +/- 20%, v: 16V, size: 0402 }
    net batt: analog { u2.pa0 as adc1.in1, r_t.p2, r_b.p1, c_b.p1 }
    net led: push_pull { u2.pa5 as gpio.out or tim2.ch1, r_led.p1, r_pd.p1 } safe(off: low);
    net btn: open_drain { u2.pb5 as gpio.in pull(up) active_low, key.p1 }
}
```

The first line of its program names it, and then nothing of the board is said again:

```quartzite
use cuprite:logger@b.board_netlist as board;

let adc1 = board.adc1.claim(min_sample_time: 0.5us);
let batt = adc1.ch(1).sense(from: board.batt);      // the voltage of the cell, not that of the pin
run blink(board.led) every 500ms budget 5us;        // pa5, off at low
```

The commonest mistake is a board that has got a new revision:

```text
R26003 subject_unresolved: there is no board `logger` with revision `a`; logger.cup has revision `b`
  --> logger.qz:1:5
1 | use cuprite:logger@a.board_netlist as board;
  |     ^^^^^^^^^^^^^^^^
  = fix: use cuprite:logger@b.board_netlist as board;
```

## 3.2 What a program can name

| Behind `board.` | It is |
|---|---|
| a net with a pin `as gpio.in`, `as gpio.out` | an input or an output (quartzite 8) |
| a net with a pin of a block, `as tim2.ch1` | what a claim of this block asks for: `pwm(out: board.led)`. A serial port or a bus finds its nets by itself |
| a net with a pin of a converter | the voltage at the pin, or what stands in front of its divider (3.4) |
| a `sense_chain` | a current, a voltage or a temperature in its own unit (page 6) |
| a part on a bus, `board.imu` | what the program claims by this name (quartzite 9a.4) |
| a supply, `board.v3v3` | its voltage, a range |
| a half bridge, a firing channel: the name of the `inst` | page 6 |
| `temp_amb`, `sysclk`, the name of a `require` such as `phase_limit` | a number of the board, for a `require` or a `const` |

- Every other name, `board.tim2`, `board.runtime`, `board.reset_cause`, comes from the file of the processor (quartzite 16.6), not from the board. If a net has the name of a block, `board.tim1` is the net, and the block is `board.u2.tim1`.
- A name inside a module is written with that of the instance: `board.left.led`.
- A pin is no name: `board.pa5` is `R20201`, and the message names the net that has it.

## 3.3 What it is told

Each number is a range in the unit that stands here. With it come the word for how sure it is and its place in the board or part file, so that the report can name what a row rests on (quartzite 18.3).

| Of | Field | Unit | Means | Compared in the program |
|---|---|---|---|---|
| a pin of the processor | `uses` | | its uses in the order of the board; a program takes one | `Q43001` |
| | `pull`, `on`, `safe` | | up, down or none; the level that means *on*; the harmless level or none | quartzite 8 |
| a net with a switch | `bounce` | s | how long its contact opens and closes again at most | `Q25608` (quartzite 4b.2) |
| a supply | `v` | V | its voltage while it is on | readings, `require` |
| an input of a converter | `share`, `beyond` | | between which shares of the reference the pin follows what is measured, and at which ends that can go on: `below`, `above`, `both` or neither (3.4) | a count at an end |
| | `scale`, `offset`, `zero` | | what a volt at the pin means (3.4) | |
| | `r_src`, `c` | ohm, F | the largest resistance in front of the pin, the capacitance at it | `C53708` (6.6) |
| a current that is measured | `t_valid` | s | how long after an edge of the bridge the reading is right, for each gain | `C53701` (6.4) |
| | `range` | A | the least and the greatest current that it can show | `C53707` (6.4) |
| a bridge | `dead_time_min` | s | how long both transistors have to be off at a change | `C53703` (6.3) |
| | `gate_fall` | s | how long its gates take at most to empty, seen from the next command | the wait of `enable()` (quartzite 9c.2) |
| | `off_within` | s | how fast it has to be off after a fault | `C53807`, for a fault and for a core that stands still (6.5) |
| | `phase_limit` | A | the largest current of a phase | `C53707`, `require` |
| an encoder | `edge` | % | which share of a period of one line lies between two neighbouring edges | the deadline of its handler (quartzite 9c.4) |
| an I2C bus | `rise` | s | how long a line takes at most from low to high | `Q03517` |
| | `address` | | of each part on it | the claim of the part |
| a part on SPI | `select` | | the net that selects it | the claim of the part |
| a crystal, an oscillator | `f`, `stability` | Hz, ppm | which clock the program can use | quartzite 9.3 |
| a stepper driver | `step_high`, `step_low`, `dir_setup` | s | the shortest pulse and gap, and the time from a change of direction to a step | quartzite 9 |
| a firing channel | `t_fire`, `i_fire` | s, A | how long it has to be closed, and the current that then flows | page 6 |
| a motor | the numbers of 6.7 | | for the simulated board | |

The tools around a program read more of the netlist:

| Of | What | For |
|---|---|---|
| the line `boot` | what decides about the start, the debug port, the loader | `lithos flash` (quartzite 22a.2) |
| `identity` | the pins that tell this revision, and their levels | the start (quartzite 15.2) |
| a supply | which one feeds it | the order in the bring-up (quartzite 17.6) |
| a `require` that asks something of the program | its number | a check such as 6.5, or `holds(board.bridge_off)` in a test (quartzite 17.4) |
| all parts and nets | the nominal value of each number, or the middle of its range | the simulated board (quartzite 17.5) |

- **A rule that needs both sides is judged in the program,** at the number that is wrong, with both values: `C53703 dead_time_short: 20ns, and `bridge_a` needs 91ns`. The board file does not name its program and states nothing about it but what it demands (`require`, 1.8).
- **A program has no place to say a fact again.** What it types by hand, `const limit = 30A;`, is a number of its own, and nobody compares it with the board. Read it: `board.phase_limit`.
- **Two uses:** a pin `as gpio.out or tim2.ch1` gives a program both, and it takes one for the whole program. `on` and `safe` hold for each, `pull` for those that read.
- **A field that rests on a missing number is itself missing.** It is not 0 and not left out: what the program does with it has an open row that names the number (5.9).

## 3.4 What a converter sees

- `share` is the voltage at the pin divided by the reference of the converter, over all states of page 5: 0 is the first count, 1 the last. Between its two ends the pin follows what is measured. The two are taken in the same state, so the wiper of a potentiometer on the supply that is also the reference goes from 0 to 1 and never beyond, whatever this supply does.
- The program uses it for one thing: **a count that reaches an end named by `beyond` is no value**, by less than the error of the converter included: the true one may lie beyond, and the reading is `none` (quartzite 9a.3). At an end without the mark what is measured ends too, such as 0 V behind a divider to ground. If a net can go beyond the reference, `share` ends at 1 with the mark `above`.
- An amplifier stops before it reaches its supply or ground, while what it measures goes on. Its `share` is the real swing at its worst, from the `vol_max` to the `voh_min` of its output, and `beyond` is `both`. One that stops 150 mV before ground and before its supply of 3.3 V, which is also the reference, has 0.046 to 0.954.
- The value is `(share - zero) * v_ref * scale`, plus or minus `offset`. For a divider `scale` is `1 + r_top / r_bottom`, for a current `1 / (r_shunt * gain)`, at both ends of every range. `zero` is 0, for an amplifier that measures both directions 0.5. `offset` is what the leakage of the pin, the error of the amplifier, that of the converter (`error`, 2.8) and the sample itself (6.6) can add.
- For the board of 3.1: `scale` is 1.98 to 2.02, `offset` 64.2 mV with a leakage of 50 nA and an `error` of 7 counts, `r_src` 505 kohm, `c` 80 nF to 120 nF and the trace.
- A net that leaves the board has `share` 0 to 1 and `beyond: both`: what is plugged in may give more, or less than 0 V.
- A thermistor has a table in place of the scale: for each temperature of its data sheet the range of `share` (6.6).

## 3.5 The file

- A board that is refused has no netlist, and then the program is not checked either: half of what it would be told would be wrong. A board with open rows has one.
- It depends on what the board says and not on how it is written. After a changed comment, a new order of the lines or another layout of the text it has the same bytes, and a record of the bench still counts (quartzite 18.5).
- It holds no date, no path and no name of a computer. Two runs give the same bytes.
- `lithos show pins` prints for each pin its net, its use, its pull and its safe level.
- The names and meanings of this page are kept from release to release. The form of the file is not: do not read it with a program of your own.

## 3.6 What this rests on

- The voltages come from the calculation of page 5, `ref/ranges.py`; the numbers of bridges and converters from the formulas of page 6.
- 3.3 names the reader of each field, and a field without one is not written. The netlist of today has the pins, the nets, the supplies, and for a measured value `scale`, `zero` and `offset` without leakage and without the error of the sample. The other numbers of 3.3 are still to be built.

Not claimed: that a net does what its name says; that the board in your hand has the revision that the program names, unless the board can tell it (`identity`, 1.2).
