# 16. Fact files

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

The compiler knows no chip. What it knows of a processor, of its blocks and of the parts on a bus stands in text files that everybody can read: addresses, bits, times, the order of stores. This page says what may stand in such a file, how a row names the place from which it comes, and what is refused. Page 16a has the parts on a bus and shows how the file of a new processor is made.

## 16.1 What you write and what you read

A block that has no driver becomes one by a file. Here is the unit of the STM32G474 that computes a sine:

```qzp
block: CORDIC_G4;
source "RM0440 Rev 9, chapter 17";

register CSR @ 0x00: Csr {
    FUNC: u4 rw, PRECISION: u4 rw, SCALE: u3 rw, _: u5, IEN: bool rw, _: u14, RRDY: bool ro
} = 0x0000_0050;
register WDATA @ 0x04: i32 wo = unknown;
register RDATA @ 0x08: i32 ro = unknown;

sequence sine(c, angle) -> i32 {
    c.CSR.FUNC = 1;
    c.WDATA = angle;
    return c.RDATA;
}
```

The program claims it like any other block and calls its sequence by name:

```quartzite
let cordic = board.cordic.claim();

task wave(c: Block<auto>, level: shared i32) {
    static angle: i32 = 0;
    angle +%= 0x0100_0000;                  // a turn in 256 steps
    level.set(c.sine(angle));
}

run wave(cordic, level) every 1ms budget 10us;
```

A step that the register does not allow is refused in the file, not on the bench:

```text
Q51001 reg_write_to_ro: `RDATA` can only be read
  --> cordic_g4.qzp:12:5
12 |     c.RDATA = angle;
   |     ^^^^^^^
   = note: CORDIC_G4 can be written at CSR and WDATA
```

This is the only way from a program to a register. The report lists every sequence of a file that did not come with the language: nobody but you has checked it.

## 16.2 The files

| File | Begins with | Says |
|---|---|---|
| a processor, `stm32g474.qzf` | `part: ..;` | memories, pins, interrupts, clocks, which block stands where (16.6) |
| a block, `tim_basic.qzp` | `block: TIM_BASIC;` | registers, and what is stored in which order (16.4, 16.5) |
| a core, `cortex_m4.qzp` | `arch: cortex_m4;` | levels and entry of interrupts, the cycles of each instruction, the blocks of the core |
| a part on a bus, `sht4x.qzp` | `part sht4x { .. }` | how it is started, read and converted (16a.2) |
| the faults of a chip, `errata_stm32g474.tsv` | | 16.7 |

- What a pin or a part bears, volts and amperes, stands in the files of the board language.
- **A fact stands in one file.** A second one that states it again is `Q07003 fact_duplicated_across_layers`, with both places.
- Each file may have the items that this page and page 16a name. Any other word is `Q20318 fact_unknown`, with the nearest one that is there.
- **What cannot both be true is `Q07126 facts_contradict` at the second row:** a pin, a register or an interrupt that is there twice; two fields on one bit; fields that do not fill their register; a memory outside the space of the core; an interval whose end lies below its beginning.

## 16.3 Sources and numbers

```qzp
source "DS12288 Rev 6, Table 45";
lsi: 29.5kHz..=34kHz limit;
pll_lock: 1ms written source "no document gives a time";
```

- **Every row names document, edition and place.** A line `source ..;` holds for all rows below it, up to the next one; a row may have its own, on the line on which its number ends. One without is `R25903 row_without_source`.
- A word says how sure a number is, as in 18.3: `exact`, `limit`, `typical`, `measured`, `fitted`, `written`. An address, a bit and a code without a word are exact, every other number without one is `written`.
- What rests on a number that is not sure is assumed at best, and the report names the number (18.4). A comment `// verified` says nothing to anybody.

## 16.4 Registers

`register SR @ 0x10: Sr { UIF: bool w0c, _: u31 } = 0;` has the distance from the address of the block, the fields from bit 0 up, `_` for bits that nobody uses, and the value after a reset.

| Kind | A read gives | A store | A store into a field beside it writes here |
|---|---|---|---|
| `rw` | what is there | sets it | what was read |
| `ro` | what is there | does nothing | what was read |
| `wo` | nothing useful | sets it | see below |
| `w1c` | a flag | of 1 clears it | 0 |
| `w0c` | a flag | of 0 clears it | 1 |
| `w1s` | 1 as long as the hardware is at work | of 1 starts the work | 0 |
| `rc` | a flag, and clears it | does nothing | see below |

- **A store into one field changes no other,** also when the hardware sets or clears one of them in the middle of it. The last column is why.
- Such a store is a load and a store without a context between them. In a register with a `wo` or an `rc` field beside the one that is meant it is `Q07127 field_store_unsafe`: store the whole register.
- The value after a reset is a number or `unknown`. Without it, or with one that does not fit the fields, it is `Q07010 reset_value_invalid`. A field of one bit is `true` or `false`, `Q07011 fact_bool_spelling`.

## 16.5 Sequences

| Step | |
|---|---|
| `t.PSC = psc;`, `t.CR1.CEN = true;` | stores a register or one field |
| `await t.SR.UIF == true within 1ms;` | looks until it is so |
| `wait 20us;` | lasts at least so long, with the fastest clock |
| `window 4cycles { w.WDTCSR = 0x18; w.WDTCSR = 0; }` | these steps follow each other within so many cycles, with interrupts off |
| `return u.RDR.RDR;` | gives what it reads; the last step |

- A step on a register of the wrong kind is `Q51001 reg_write_to_ro` or `Q51002 reg_read_of_wo`. There is no branch and no loop. A block that needs one needs a driver in the compiler.
- **Every `await` has a limit.** It may be a formula, and counts with the slowest clock: an update of the watchdog takes five periods of its clock, `within 5 * prescaler / lsi`. Worked out by hand it was once 42ms in one of our files, and it is 43.4ms.
- A limit that passes in the start is a panic (15.3). A sequence with an `await` that a program calls gives `T!Timeout`.
- The parameters behind the first one have the type of the place into which they are stored. Its waits are processor time of the task that calls it.

## 16.6 A processor

| Item | Says |
|---|---|
| `part`, `core`, `revisions` | which chip it is, with which core, and the number by which it tells its revision. Without it `Q07119 fact_revision_id_missing`; a core that the tools do not know is `Q07122 architecture_unsupported` |
| `addrspace`, `region flash: flash[0x0800_0000..0x0808_0000] { rx }` | a space of addresses of the core; a memory in it, and what it can: `rx rw cacheable retained dma(..)`, else `Q07120 region_capability_unknown` |
| `pins` | port and bit of each pin, its functions with their codes, its pull in reset, and `loader: driven` if the boot code in ROM drives it. The board check counts the pull in reset; no check of 1.0 asks what the loader drives |
| `vectors` | the number of each interrupt, its enable bit, and the flags behind it |
| `clocks` | rows that somebody has worked out, such as `run_170mhz`: from which source, by which sequence, the tolerance for each range of temperature, the waits of the flash and the clock of every block. The tools search for no setting |
| `peripheral tim6: TIM_BASIC @ 0x4000_1000 { .. }` | a block: its file, its address, the bits that switch its clock on and hold it in reset, its clock (`Q07121 fact_clock_node_missing` if there is no such row), its interrupts |
| `routes`, `requests` | which event starts which block; which channel of the copy hardware can serve which block |
| `reset_cause` | the flags in the order in which they count, each with `.panic`, `.power`, `.watchdog` or `.pin`; what is none of these is `.unknown` (15.4) |
| `times` | from the reset to the first instruction, from a fault to the panic path, from the fault line to the open outputs, from a pull to a level |
| `sleeps` | for each sleep what still runs in it, what wakes the core, and the longest time from the event to the first line of a handler, with the clock that is started anew; else `Q07117 fact_wake_latency_missing`. For `idle: wfi` this time is part of the entry of an interrupt |
| `fuses` | the settings that no program can change, with those of a new chip |
| `loader` | the RAM that the boot code of the chip uses: no `retained` value and no record lies there |
| `runtime`, `image` | what `..board.runtime` stands for (10.6), and where a program lies |

## 16.7 The published faults

A maker publishes what a chip does wrong. Beside the file of a processor stands a table with one row for each entry of that sheet: its number, the revisions that have it, what goes wrong in one sentence, and one answer:

| Answer | Means |
|---|---|
| `not met` | no block that 1.0 drives can meet it; the row says why |
| `avoided` | the driver goes round it, and the row names the test that shows it |
| `refused` | the checker refuses the program that would meet it, and the row names the code |

An entry without an answer, and an answer that names no test or code that exists, keeps the file out of a release of the language. The report names the edition of the sheet. The table of a chip that you add is yours; without one the report says `faults: not looked at`.

## 16.8 What this rests on

- `ref/fields.py` has the last column of 16.4 and goes through every register of three fields, every store and everything that the hardware can do between load and store: 38,400 cases, and no other field changes. With any other bit in one of its rows some case goes wrong.
- The rows of the files that come with the language were typed from the documents, and a program compares them with the register files of the makers. Each difference has a written reason. The first step of the bring-up compares the values after a reset with those of the chip in front of you (17.6).
- The blocks of the simulated board are written from the same documents by somebody who has not seen the drivers.
- To check: the numbers of 16.1 (RM0440, chapter CORDIC).

Not claimed: that a document is right, or that your chip is of a revision that it describes; that a sequence does what its name says; that a block without a driver of its own is fast.
