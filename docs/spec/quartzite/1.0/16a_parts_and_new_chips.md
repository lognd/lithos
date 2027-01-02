# 16a. Parts on a bus, and the file of a new chip

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

A sensor on SPI or I2C needs no code: its data sheet is copied into seven entries, and the program reads it as page 9a says. A processor of a known family needs a day: this page shows the way from its documents to the first image.

## 16a.1 What you write and what you read

The file of a sensor for temperature and humidity that takes a command and answers later:

```qzp
source "SHT4x data sheet, version 6.5";

part sht4x {
    bus: i2c(address: [0x44, 0x45, 0x46], max: 1MHz limit, pause: 0us limit, timeout: none),
    start: { after_power: 1ms limit, write: [0x94], wait: 1ms limit },
    modes: {
        precise: { write: [0xFD], wait: 8.3ms limit },
        quick: { write: [0xE0], wait: 1.6ms limit },
    },
    data: {
        order: big,
        fields: { t: u16, t_check: check, h: u16, h_check: check },
        check: crc8(poly: 0x31, init: 0xFF),
    },
    map: {
        t: -45degC + count * 175K / 65535 +/- 0.3K typical,
        h: -6% + count * 125% / 65535 +/- 2.5% typical,
    },
}
```

With it `let air = board.air.claim(mode: .precise);` and `match air.read() { ok(a) => .., .. }` give `a.t` and `a.h`, each with its two ends. The commonest mistake is a map in the wrong unit:

```text
R25303 point_and_difference_mixed: `count * 175degC / 65535` multiplies a point of a scale; what lies between two temperatures is counted in K
  --> sht4x.qzp:18:25
18 |         t: -45degC + count * 175degC / 65535 +/- 0.3K typical,
   |                      ^^^^^^^^^^^^^^^
   = fix: count * 175K / 65535
```

## 16a.2 The seven entries

| Entry | Says |
|---|---|
| `bus` | SPI: `spi(idle: low, sample: rising, max: 10MHz)`, the level at which the clock rests, the edge that counts, the fastest clock, and the times of the select line where the sheet has some. I2C: the addresses, the fastest clock, the longest pause that the part makes, and `timeout: 25ms limit`, the shortest time for which a low clock makes it start anew, or `timeout: none`; without either the report has an open row, and with one 9b.3 compares it. A part that has both gives both, `[spi(..), i2c(..)]` |
| `start` | the time after power comes, a reset, the identity (`identity: { 0x75: 0x47 }`, a register and its value), what is written once, and the times between. `recheck: 0x20` names a register that is written here and holds another value after a reset: each `read()` asks for it too, for a part that can fall back into its reset mode (9b.3) |
| `modes` | for each mode that a program may choose what is written, the time until the first value, and the rate with its tolerance. For a part that measures on command: the command and its time |
| `ready` | how the part says that a value is new: `pin(int1, edge: rising)`, or `flag(0x2D, bit: 3)` in a register. Without it a value counts as new when the longest period of the mode has passed since the last read |
| `data` | where the values stand (`from: 0x1F`, not needed behind a command), the order of the bytes, the fields in their order, a check byte |
| `map` | for each field a formula in `count`, with its error: a share, an amount or both, `+/- 3% + 0.4[m/s^2]`. A field without one is a plain number |
| `rate` | the highest rate of the ready pin, for a part that has one and no modes |

- `bus`, `start` and `data` must be there. The others are left out when the part has nothing of the kind.
- A command or a write is a list of bytes, a register with its value `{ 0x20: 0x57 }`. What is written to a register is read back, but for those that change by themselves and stand in `volatile: [0x1A]` of `start`.
- The start does the steps in the order in which they stand. A time counts from the end of the step in front of it.
- **The map is the formula of the data sheet.** It is computed exactly and rounded once, and the ends of a reading come from its error and half a count. A `typical` error makes the ends of the reading typical too, and every row that rests on them assumed (18.4).
- A part whose formula needs more than a line, such as a barometer with its calibration, has no map: its fields are plain numbers, and a function computes the value from them.
- Which address or select line the part has, and at which pin its ready line ends, says the board file.
- What the seven entries cannot say, a part with banks, with a queue of its own or with firmware to load, is not a part of 1.0. The program can use the modes in which it does without.

## 16a.3 What is refused

| | |
|---|---|
| a word that is no entry, or an entry twice | `Q20318 fact_unknown`, `Q07126 facts_contradict` |
| two fields of one name in `data`; a field in `map` that `data` does not have | `Q07126` |
| a map whose unit does not come out, such as counts added to volts | the code that the same line has in a program (chapters 3 and 4) |
| a value of the part that does not fit the type which a program gives the reading | `R25001` at the program |
| a row without a source | `R25903 row_without_source` |

## 16a.4 The file of a new processor

**What can be done from outside:** another chip with a core that the language knows and with blocks that it drives. That is a day of work, most of it reading. A block that it does not drive needs a file of its own (16.1), and is then used by its sequences. A new core cannot be added by a file.

1. **Copy the package of the nearest chip**, `lithos show parts lib.st --copy parts/st` (22.7), and give the new file its name. For an STM32G431 that is the STM32G474.
2. **The memories** from the table of the memory map: beginning, end, what the copy hardware reaches.
3. **The pins** of the package that you use: port and bit, the functions with their numbers, the pull in reset. This table is the longest, and the one with most mistakes.
4. **One row for the clock**: the source, the settings, the waits of the flash, the clock of each block. Begin with the oscillator that needs no part outside, at its slowest.
5. **The interrupts** with their numbers.
6. **The blocks**: for each that you use its address, the bits for clock and reset, its row in `clocks`. If the manual describes it word for word as that of the first chip, it has the same block file. One bit that differs is another file.
7. **What a run cannot show you**: the times, the causes of a reset, the revisions, the settings of a new chip, the published faults (16.7).

- **Each step can be checked alone.** `lithos check` reads every file of the packages that the project names, also when no program and no board uses it. What is missing is told when something needs it: the row and the first line that asks for it.
- **Compare the file with that of the maker.** `tools/facts/compare.py` of the repository takes both and lists each address, bit, value and interrupt that differs. Type yours from the manual and never make it from the other one: then a mistake has to be made twice to stay. Where they differ, the manual decides, and the reason goes into the list.
- **Let the chip say it.** The step `start` of the bring-up (17.6) reads each register that has a value after a reset and prints what differs. Then let an LED blink, and measure with a clock that the period is right.

## 16a.5 What this rests on

- The two examples of this page and the file of an STM32G431, made in these steps, are built by the tests of the language.
- To check: every number of 16a.1, in the sheet that it names.

Not claimed: that a chip which blinks is described right, for nothing shows a row that nobody uses; that a sensor keeps its `typical` error.
