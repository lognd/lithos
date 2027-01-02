# 2. Part files

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

What `lithos check` knows of a part stands in the file of this part: what each pin is, what it bears, what it gives and takes. The file is typed from the data sheet, with the page beside the numbers. This page lists every entry that 1.0 reads. Those for motors, their drivers, converters and thermistors stand on page 6.

## 2.1 What you write and what you read

A regulator for 3.3 V. It is invented, so nobody can take its numbers for those of a real one.

```cuprite
facet ex_ldo_3v3 {
    mpn: "EX-LDO-3V3", maker: "nobody", class: regulator, package: "SOT-23-5",
    footprint: "Package_TO_SOT_SMD:SOT-23-5",
    document: { name: "docs/ex_ldo.pdf", rev: "B", sha256: "51aa..0f3d" },
    t_range: -40degC..=85degC,
    pins: {
        in: { pads: [1], kind: power_in },
        gnd: { pads: [2], kind: ground },
        en: { pads: [3], kind: signal, vil_max: 0.4V, vih_min: 1.2V, off: low, i_leak: 1uA },
        nc: { pads: [4], kind: nc },
        out: { pads: [5], kind: power_out },
    } limit source datasheet(page: 4),
    ratings: {
        in: { abs_max: -0.3V..=18V, operating: 3.5V..=16V },
        en: { abs_max: -0.3V..=18V },
        out: { abs_max: -0.3V..=6V },
    } limit source datasheet(page: 5),
    regulator: {
        kind: linear, v_out: 3.3V +/- 2%, dropout: 250mV, i_max: 150mA, i_q: 60uA,
        c_out: 1uF, p_max: 400mW,
    } limit source datasheet(page: 6, table: "electrical characteristics"),
}
```

The commonest mistake is a number without its place:

```text
R25903 row_without_source: `p_max` does not say where it comes from
  --> ex_ldo.cupp:21:21
21 |         c_out: 1uF, p_max: 400mW,
   |                     ^^^^^
   = fix: behind the `}` of `regulator`: limit source datasheet(page: ..)
```

## 2.2 One block, one part

- **A `facet` block is one part that one can order.** A file may have many. A board names it by its package and its name, `lib.ti.tps63001drcr`.
- **A block with the name of a real part has the numbers of its data sheet.** An invented part, for a test or a page like this, has a name that no maker uses.
- **An entry that no table of this page or of page 6 has is refused** with the nearest one that there is, `R10201 syntax_unexpected`, and one of a later release with `R10213`. A fact that nobody reads would look as if it had been checked.

| Entry | Says |
|---|---|
| `mpn`, `maker` | the number under which one orders it, and from whom; `mpn: none` for a thing of copper alone |
| `class` | what it is, a word of 2.7, or `regulator`, `mcu`, `gate_driver`, `motor`, `connector`, `mounting_hole`, `testpoint`, else `ic` |
| `package`, `footprint` | the body, and its name in a library of KiCad |
| `document` | file, edition and hash of the data sheet, to which `datasheet(page: ..)` points |
| `t_range` | for which temperatures the numbers hold (2.3) |

## 2.3 Numbers

- **A quantity is a range:** `r: 1kohm +/- 5%`, `v_out: 3.22V..=3.37V`, `r_on: <= 0.1ohm`, which begins at 0. `v_out: 3.3V` is `C51401 tolerance_missing`. **A limit is one number:** `i_max: 150mA`, `p: 0.1W`. The tables below say which entry is what. Written as a range, `0mA..=150mA`, the end that limits counts.
- A level can follow a supply pin of the part: `vih_min: 0.7 * vdd`, `voh_min: vdd - 0.4V`.
- **Every number has a source:** behind itself, behind the `}` of its section or behind the last one; the nearest holds. It is `datasheet(page: 5, table: "..")` or a text, `source "two parts on the bench"`. Pads, positions and addresses need none.
- **A word in front of the source says how sure it is**, as in quartzite 18.3: `limit` for what the sheet promises for every part, `typical`, `measured`, `fitted`, `written`. Without a word it is `written`. A rule that rests on a number which is not sure holds under an assumption, and the report names the number.
- **A number that nobody states** gets a careful value for which somebody answers, `i_max: 100mA assumed("..", expires: 2027-06)`, in place of the source. Without it the rules that read it have an open row (5.9).
- **The numbers hold for the air around the board:** `t_range` covers its `temp_amb`, else `R25901 temperature_not_covered`. A sensor for -40degC to 85degC is refused on a board that is stated up to 100degC. Heat that the parts make themselves is not claimed, but for `p_max` (5.5).
- A resistance, a capacitance or a current limit that ends at 0 is `C53123 value_not_positive`.

## 2.4 Pins

| Entry | Says |
|---|---|
| `pads: [1, 24]` | the pads with this name; together they are one pin |
| `kind` | `power_in`, `power_out`, `ground`; `signal` for one with levels; `analog` for any voltage between; `passive` for an end of a part of 2.7; `exposed_pad` with `joins: gnd`; `nc`, not connected inside; `dnc`, to be left open |
| `vil_max`, `vih_min` | it reads a level (4.4) |
| `drive: push_pull` or `open_drain` | it gives one: `vol_max` up to the current `iol`, `voh_min` up to `ioh`. At a pin of kind `analog` it is the output of an amplifier |
| `i_max` | the most that an output may carry |
| `when: { csb: low }` | the output lets go unless this input has this level (4.2) |
| `off: low`, `off: high` | the level of an input at which the part rests: an enable, a select, a reset (4.7) |
| `pull_up: 25kohm..=55kohm`, `pull_down` | a pull inside. In a processor it is on where the board writes `pull(up)`, and before the program runs if `reset: pull_up` stands there too. In every other part it is always on |
| `i_leak` | what leaks into the pin or out of it |
| `supply: vddio` | the supply pin that feeds this one, in a part with several |
| `v_ref: agnd` | the ground from which its voltage counts, in a part with several |
| `c_pin: 0pF..=10pF` | its capacitance, for a converter and for the edges of a bus (6.6, 6.8) |

- `pa[0..=3]: { pads: [10, 11, 12, 13] }` are four pins. `groups: { io: { pins: [pa[0..=15], pc13], drive: push_pull, iol: 8mA, .. } }` states once what holds for many; what stands at the pin itself goes before it. Two groups that say one thing about one pin are `C51301 part_facts_differ`.
- Pins that are one metal inside stand in one row, `paths: [ { join: [s1, s2, s3] } ]` (`C50103`).

## 2.5 What it bears, what it takes

| Entry | Says |
|---|---|
| `ratings: { pa0: { abs_max: .. } }` | the voltages that the pin survives, `-0.3V..=4V`. `{ lo: -0.3V, hi: 0.3V, hi_from: vdd }` follows the supply (5.5) |
| `operating` | the voltages at which a supply pin does its work |
| `i_max` of a supply or a ground pin | the most that it carries: what the part takes, and what its outputs give or take (5.5) |
| `i_inj_max` | what may flow into a pin that is pushed beyond its `abs_max`; beside the pins, what may flow into all of them together |
| `power_states: { run: { vdd: 22mA..=55mA }, stop1: { .. } }` | what each supply pin takes in each state. What its outputs give is not in it. A board names the states (1.6) |
| `rail_groups: { vdd: [vdd, vdda] }` | supply pins that have to be on together (5.3) |

**`regulator`** has `kind`, `v_out`, the limits `i_max` and `i_q`, the least capacitance `c_out`, and

| `kind` | also | |
|---|---|---|
| `linear` | `dropout`, `p_max` | what it needs between input and output; the heat that it bears |
| `buck` | `d_max`, `eta` | the largest share of a period in which it can be on; the efficiency, a range |
| `boost`, `buck_boost` | `eta` | |

For each of them `i_sink`, what its output can take, 0 if it is not there, and `blocks_reverse: true` if nothing flows back through it while it is off (5.8). Its input are its `power_in` pins, its output is the one `power_out` pin.

## 2.6 What is joined inside

- `paths: [ { a: p1, b: p2, r_on: 0ohm..=0.1ohm }, .. ]` are contacts. `when: { en: high }` names the pin that closes one. Of the rows with one word behind `one_of:` only one is closed at a time: a changeover switch, a multiplexer. `blocks_reverse: true` says that an open one lets nothing back.
- What a part does with its signals, an inverter or a multiplexer for logic, is not read: its inputs need levels, its outputs give one of two.

## 2.7 Parts with two or three ends

These entries stand in the block of a part, and in the braces of `generic.resistor { .. }` on a board.

| Class | Pins | Quantities | Limits |
|---|---|---|---|
| `resistor`, `potentiometer` | `p1 p2`, `a w b` | `r` | `p` |
| `capacitor` | `p1 p2`, with `polar: true` `a k` | `c` | `v` |
| `inductor`, `ferrite`, `fuse` | `p1 p2` | `l`, `dcr`; `r` | `i` |
| `switch` | `p1 p2` | `r_on` | `i`, `v`, `bounce` |
| `diode`, `led`, `tvs` | `a k` | `v_f` | `i_f`, `v_r`, `i_r` |
| `fet` | `g d s` | `rds_on` with `rds_on_vgs`, `v_th`, `v_sd` | `vds`, `vgs`, `i_d`, `i_leak` |
| `bjt` | `b c e` | `v_be` | `vceo`, `ic`, `i_leak` |
| `crystal`, an oscillator | `x1 x2`, those of the part | `f`, `stability` | |

- `v_f: pwl(a -> k, [ { i: 1mA, v: 1.8V..=2.1V }, { i: 20mA, v: 2V..=2.4V } ])` is the table of the sheet: a voltage for each current. Below the first current nothing is known but that it is smaller. `v_f: 0.2V..=0.45V` alone holds for every current.
- `rds_on_vgs: 4.5V` is the voltage at the gate for which `rds_on` is promised. The number for 10 V says nothing at 3.3 V. `v_sd` is the diode that every such transistor has beside its channel. `channel: p` is written for one that hangs on the supply; its numbers have no minus.
- Every number is the worst over `t_range`: the `rds_on` on the first page of a sheet holds at 25degC.
- `bounce: 10ms` is how long the contact of a switch may open and close again before it rests; a program that reads a key needs it (quartzite 4b.2).
- `size: 0402` is for the export and asks for nothing.

## 2.8 Processors, buses, connectors

- `af: { pa5: [tim2.ch1, spi1.sck], .. }` lists the functions of a pin beside `gpio.in`, `gpio.out`, `gpio.any` and `gpio.analog`. The name of a function says what the pin does:

| The pin | Functions |
|---|---|
| gives a level | `gpio.out`, `tx`, `de`, `sck`, `mosi`, `swo`, the channels of a timer |
| reads one | `gpio.in`, `rx`, `miso`, `bkin`, `etr`, `swclk`, a channel of a timer on a net that another part drives |
| both, both are checked | `gpio.any`, `swdio` |
| pulls low only | `sda`, `scl` |
| is analog | `gpio.analog`, `adc1.in1`, a crystal; `dac1.out1` is an amplifier |

- `boot: { pins: [pb8], .. }` and `debug: { swd: [pa13, pa14] }` name the pins of the `boot` line of a board (1.6).
- `i2c_target: { addr: 0x44, strap: { ad0: 1 } }` is an address, and what a pin adds to it while it is high. Two parts of one bus with one address are `C51001 bus_conflict`; an address pin that nothing holds, or that an output drives, is `C53102 address_pin_open`; an address above 0x7F is `C53125 value_out_of_range`. Clock and edges of a bus stand in the file from which a program reads the part (quartzite 16a).
- `adc: { .., error: 7 }` is by how many counts the converter of a processor can be wrong, all its errors together (6.6, quartzite 9a.2). `edge: 25% +/- 12.5%` of an encoder is which share of a period of one line lies between two neighbouring edges of both (quartzite 9c.4). Without them the readings of the one and the counts of the other are open rows.
- `positions: { 1: { pads: [1], current: 3A, voltage: 60V }, .. }` are the pins of a connector. `mech_pads` are pads without a net. A hole has its diameter, `d: 3.2mm`.

## 2.9 How to make one

A block with a name and pins is enough to begin. `lithos check` takes it and lists each number that a rule of your board asks for, one open row each. Five are asked for nearly always: the limits of the supply pins, the current of each state, the levels, the leakage, and how much an output carries. Then a second person draws twenty numbers and looks them up: that finds nine of ten files in which every tenth number is wrong.

## 2.10 What this rests on

- Each entry has a reader: a rule of the pages 1, 4, 5 or 6, a field of the netlist (page 3), or the export (page 7). This was gone through by hand, entry by entry.
- 0.9 to the power of 20 is 0.12: so many files with one wrong number in ten pass twenty draws.

Not claimed: that a data sheet is right, or its copy; that a part has no other limit than those that its file states; anything beyond `t_range`.
