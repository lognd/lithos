# 7. KiCad

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

A board file has no picture: the traces are drawn in KiCad, from a netlist that comes out of the board file, and the finished layout is compared with it. This page has both ways, the numbers of the parts, and the list for the shop. It also says what `cup` can do for a board that was drawn in KiCad from the beginning.

## 7.1 What you write and what you read

```text
$ cup export kicad esc_a
derived/cuprite/esc_a@r1/kicad.net: 43 parts, 61 nets
board/esc_a.refdes.tsv: 2 new references, R17 r_gate, C9 c_ref
no footprint: motor_a
```

KiCad reads the file in the editor of the layout, *Import Netlist*, with the choice to link by unique ids. When the layout is drawn the board file names it, and from then on every check looks whether both say the same:

```cuprite
board esc_a rev r1 {
    layout: kicad_pcb("board/esc_a.kicad_pcb", origin: [100mm, 80mm]);
    refdes { parts: { r_led: "R12", q[0]: "Q3" } }
}
```

The commonest mistake is a wire that somebody moved in the layout alone:

```text
C53603 layout_netlist_mismatch: pad 4 of `U2` stands in the net of `swclk` in the layout, by the board file in that of `swdio`
  --> esc_a.cup:58:5
58 |     net swdio: push_pull { u2.pa13 as swd.swdio, j_swd.2 }
   |     ^^^^^^^^^
   = note: change the board file, export again and import it in KiCad
```

## 7.2 What KiCad gets

- One component for each part, with its reference, its value, the footprint of its part file, maker and number, and the name that it has on the board; one net for each net, supply and ground, with the pads. Each test point and each hole is a component too. What stands off the board, a motor, is none.
- The value of a part of values reads `10kohm 5% 0402`, that of any other part is its number.
- A part keeps its unique id as long as it keeps its name on the board. So a new reference or a new export moves no footprint.
- A part without a footprint is named at the end of the run.
- Two runs give the same bytes: the file has no date and no name of a computer. It is the form of KiCad 8, 9 and 10.

## 7.3 References

`R12` stands in drawings, on boards and in e-mails. So a reference is never changed, and never given twice.

- The first export gives each part a letter by its class and the next number, in the order of the board file, and writes both into `board/<name>.refdes.tsv`. You commit this file.
- A part whose name stands there keeps its reference. A new part gets the next number that was never used; that of a part which is gone is not used again.
- `refdes { parts: { r_led: "R12" } }` goes before the list; the number that the part had is used up, and a part that is still there cannot lose its number that way unless a line gives it another. Two parts with one reference are `C53120 refdes_conflict`, with both lines. So is one number for two parts, or one part with two numbers, when two branches come together: the list is joined line by line and looked at again.

| | | | |
|---|---|---|---|
| `R` resistor | `C` capacitor | `L` inductor | `FB` ferrite |
| `F` fuse | `D` diode, `led` | `Q` transistor | `U` chip, regulator, processor |
| `Y` crystal | `SW` switch | `J` connector | `RV` potentiometer |
| `TH` thermistor | `TP` test point | `H` hole | `M` motor |

## 7.4 The list for the shop

`cup export bom esc_a` writes a table with one line for each different part: how many, their references (`R2` before `R10`), maker, number, value, body. What is not fitted is left out and counted at the end. A field that a spreadsheet would run as a formula is written as text. No prices and no stock.

## 7.5 The layout

Compared are the pads of each footprint with the pins of the nets, the footprint itself, the outline, and the place of each hole and connector that `mech` states. Traces, copper areas and distances are the matter of KiCad and of your eyes.

| | |
|---|---|
| a part, a pad or a net that only one side has, or that stands elsewhere | `C53603 layout_netlist_mismatch` |
| a hole or a connector that is not where the board file says | `C53604 mech_layout_mismatch` |
| a file of a version that nobody has tried | `C53605 layout_format_unsupported` |
| a file that is not there | `C53602 layout_unchecked`, an open row: the layout may come later, a release may not |

- Compared is which pads stand together, not what a net is called. One moved wire is one message.
- `layout: none source "wired by hand";` says that there is nothing to compare. The report prints the sentence.
- Nothing is ever read back from a layout into the board file.

## 7.6 A board that was drawn in KiCad

`cup check power.net` runs the rules of the pages 1, 4 and 5 on the netlist that the schematic editor writes. It finds two outputs on one line, a pin beyond its voltage or an LED without a resistor, with the references of the drawing: `D1`, `U1` pad 13. What the rules need stands in the fields of the symbols:

| What | Where it is looked for |
|---|---|
| the file of a part | the field `lithos.facet`, else `MPN`, else a value that is the whole `mpn` of one file. Two files that fit are refused |
| the value of R, C, L | the text: `10k`, `4k7`, `2R2`, `100n`, `4u7 16V`, `10k 1%`. `m` is always milli, `M` mega. A tolerance, a voltage, a size and the class of a ceramic may follow. `100` on a capacitor cannot be read: nobody knows of what |
| its tolerance | the text, else 5 percent for R, 20 percent for C and L; the report lists them as assumed |
| a supply from outside | the field `lithos.supply` of a connector: `4.75V..=5.25V, 500mA` |

- **The name of a net is never a fact.** A net is a ground because a ground pin stands on it, and a supply because something feeds it. `+3V3` without a source is an open row, whatever its name says.
- A symbol without a file is known by the kinds of its pins. That is enough for pins that nobody connected and for two outputs on one net; the rest is an open row.
- A text that cannot be read is an open row with its reference, never zero.
- A drawing does not say which use a pin of a processor has, what is safe, which modes there are and how warm it gets. So no rule that needs one of these is run, the end of the output names them, and guarantee G16 is not given.
- No program can be built against it: there is no netlist of page 3.

## 7.7 From a drawing to a board file

`cup import kicad power.net` writes `power.cup`: supplies, then parts by their reference, then nets, with a comment at each place where a fact is missing, and with the references of the drawing in a `refdes` block. Names of nets become names of this language by one rule: small letters, `p` and `m` for `+` and `-` in front, `_` for what is not allowed, `n` in front of what does not begin with a letter, and `_2`, `_3` at the end of one that is taken: `+3V3` is `p3v3`, `-12V` is `m12v`, `3V3` is `n3v3`.

- It is done once. A file that exists is never written over.
- From then on the board file is the source. `lithos check` reads it like any other, and `cup check power --compare kicad:power.net` names each difference to a drawing that somebody goes on with: a part that is missing, another value, a pin on another net.

## 7.8 What this rests on

`ref/drawing.py` says which reference a part gets (7.3), what a text of a value is (7.6) and what a name becomes (7.7). `ref/drawing.txt` has 386 cases. `ref/drawing_attack.py` follows boards through their exports and their branches, and reads texts letter by letter: in 160,000 random cases of each kind it found no difference, and each of the 24 wrong versions was found.

The rest of this page has not been run, and no version of KiCad has read or written a file for it. Before a release these have to pass:

- a board that is exported, imported and exported again says the same, for each board of the reference programs;
- each version of KiCad that 7.2 names takes the netlists of two boards without a message, and the saved layouts pass 7.5;
- the netlist that KiCad writes for a schematic gives the same findings as the board file of the same board.

To check in the sources of KiCad: the words of the netlist in each of the three versions, and that power flags do not stand in it.

Not claimed: that a layout works, for its traces, its copper and its distances are not read; that a drawing was read as it was meant where a symbol has no file.
