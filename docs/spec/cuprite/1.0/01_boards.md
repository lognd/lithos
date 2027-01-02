# 1. Boards

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A board file says which parts a board has, which pins are joined, where its power comes from and what must hold for it. `lithos check` reads it together with the files of its parts (page 2), refuses a board that would fail, and writes the netlist (page 3), from which a program learns everything it knows about the board.

## 1.1 What you write and what you read

```cuprite
use lib.st.stm32g474ceu6 as mcu;

board first_led rev a {
    boundary { temp_amb: 0degC..=40degC source "on a desk" }
    derating: none;
    layout: none source "wired by hand";

    part u2: mcu;
    part d1: lib.generic.led_green_0603;
    part r1: generic.resistor { r: 1kohm +/- 5%, size: 0402 }
    part r2: generic.resistor { r: 100kohm +/- 5%, size: 0402 }
    port j1: Power.dc.in on lib.generic.hdr_2p { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, pins { vin: 1, gnd: 2 } }

    ref gnd: ground { j1.gnd, u2.vss, d1.k, r2.p2 }
    rail v3v3 from j1.vin { u2.vdd, u2.vdda, u2.vref_p, u2.vbat }
    net led: push_pull { u2.pa5 as gpio.out, r1.p1, r2.p1 } safe(off: low);
    net led_a: analog { r1.p2, d1.a }
    unused u2: analog;

    boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u2.nrst }
    power_mode run { u2: run(sysclk: 170MHz) }
}
```

The commonest mistake is a pin that was forgotten:

```text
C50101 unconnected_pin: `u2.vdda` stands in no net
  --> first_led.cup:8:10
8 |     part u2: mcu;
  |          ^^
  = fix: put it into a net, or write `unused { u2.vdda }: nc;`
  = note: `rail_groups` of its part file wants it together with `u2.vdd`
```

## 1.2 The lines of a board

| Line | It says |
|---|---|
| `boundary { temp_amb: .. }` | how warm the air around the board gets; the numbers of every part have to hold there (2.3) |
| `derating: none;` | a limit of a data sheet is the limit. 1.0 has no other form; a margin is a `require` (1.8) |
| `layout: none source "..";`, `layout: kicad_pcb("..", origin: [x, y]);` | that nobody compares a layout, or which file (page 7) |
| `power_mode run { .. }` | what each part does in this mode (1.6) |
| `part`, `port`, `connector` | what is on the board and at its edge (1.3, 1.5) |
| `net`, `rail`, `ref`, `bond` | pins that are joined: a signal, a supply, a ground; two grounds that are joined at one point (1.4) |
| `unused` | what happens to pins in no net (1.3) |
| `boot` | how a processor starts (1.6) |
| `parasitic scl { c: 10pF..=40pF }` | the capacitance of a trace; two lines for one net add up |
| `identity: strap(u2.pc13, u2.pc14, levels: [low, high]);` | by which pins a program tells this revision from another; `none(because: "..")` if it cannot |
| `testpoint tp1: Probe { net: led }` | a pad for a probe; it is exported and asks for nothing |
| `mech { .. }`, `refdes { .. }` | outline and holes for the comparison with a layout, and references that you choose yourself (page 7) |
| `sense_chain`, `inst .. = std.half_bridges(..)`, `plant` | motors and currents (page 6) |
| `module`, `inst` | a part of a board that is used more than once (1a) |
| `require` | what must hold beside the limits of the parts (1.8) |

- The first four stand on every board, the first three once: `C53110 board_declaration_missing`. A board whose parts have one state only writes `power_mode on { }`.
- A word of a later release is refused with its name and the release that will have it, `R10213 form_of_later_version`: `system`, `harness`, `axis`, `stackup` and others.

## 1.3 Parts and pins

- `part u2: lib.st.stm32g474ceu6;` names one part that one can order. A name that fits several is `C53704 part_name_ambiguous` with their names.
- `generic.resistor { r: 1kohm +/- 5%, size: 0402 }` is a part by its values, for resistors, capacitors, inductors, fuses, diodes, transistors, switches and crystals. Page 2.7 has the values of each class. A quantity has a tolerance: `r: 1kohm` alone is `C51401 tolerance_missing`, `r: 1kohm +/- 5%` accepted.
- **Every pin stands in exactly one place:** a net, a supply, a ground, or an `unused` line. In none it is `C50101 unconnected_pin`, in two `C53146 pin_in_two_nets`. Only the kinds `nc` and `dnc` (2.4) need no line. A supply pin stands on a supply, else it is `C50402 supply_pin_unfed`. One that the data sheet wants left open is `C50102 dnc_connected` in a net.
- `unused u2: analog;` is for the signal pins of a processor that stand in no net; the program sets them so. The other words are `pull_up`, `pull_down` and `drive_low` (quartzite 8.4). `unused { u2.pb2 }: nc;` leaves single pins open. A supply, a ground, a gate or an enable may not be left open: a supply pin is then `C50402`, the others stay `C50101`. Another input that is left open needs a pull inside its part, else it is `C50201` (4.5).
- Pins that are joined inside a part stand in one net: `C50103 internal_node_split`.
- A name is given once on a board: `C53126 block_name_taken`. Two parts with one reference are `C53120`.

## 1.4 Nets, supplies and grounds

- A net is the list of its members, each a pin, a position of a connector or one role of a port. A whole part or port, `net d: open_drain { usb }`, is `C50104 member_not_a_line` with the roles that there are. It has two members at least, or one and a test point, else it is `C50101` at its name. The name of a net says nothing: a net called `gnd` is no ground, and a pin called `vss` is in no net until it is written into one.
- `net led: push_pull { .. }` is a signal; page 4 has the kinds and rules. `rail v3v3 from j1.vin { .. }` is a supply; `from` says what makes its voltage (page 5). `ref gnd: ground { .. }` is a ground. Two grounds are two nets until a `bond` joins them; a signal whose parts have different grounds without one is `C51201`.
- `u2.pa5 as gpio.out` gives a pin of a processor its use. The part file has to list it for this pin (`C52201 pin_function_missing`), and one signal of a block stands at one pin (`C52202 pin_function_taken`). `u2.pa5 as gpio.out or tim2.ch1` gives it two uses, of which a program takes one.
- `active_low` and `pull(up)` or `pull(down)` stand behind the last use. `active_low` holds for each use, a pull for those that read; at a pin that only drives it is refused, `C52201` too. What a program makes of them stands on page 8 of quartzite.
- A net may hang on two pins of one processor, each with a use of its own: a timer that stops at once when a line falls, and an input that a task reads.
- Behind the braces of a net `safe(off: low)` may stand (4.7), behind those of a supply `leak_allowed: 50uA source ".."` (5.8).

## 1.5 The edge of the board

- A `port` is a supply or a bus that comes from outside; page 1a lists the kinds and their roles. It states what comes: `v_oc`, the voltage, `i`, what it can give, and `i_sink`, what it takes back (5.8). `pins { vin: 1, gnd: 2 }` binds its roles to the positions of the connector; a role without a position, a position twice or one that the connector does not have is refused, `C53115`.
- `connector j3: lib.generic.hdr_6p { side: .top }` has single signals. Its positions are members of nets, `j3.1`. If something out there is fed from a position, the position says how much it takes, `3: { load: 500mA source ".." }`.
- What the other side does is not known here: see 4.3 for levels.

## 1.6 Power modes and the start

- `power_mode stop { u2: stop1, u3: suspend }` names for each part the state of its file that it is in. A part with several states that a mode leaves out has an open row. Loads are added up for each mode (5.6), and a `require` can speak of one (5.10). Whether a program brings the parts into these states is not checked.
- Every part that runs a program has one `boot` line, else `C53117 boot_incomplete`: `mode` says what decides from which memory it starts, `debug` which debug port it has, `reset` which pin resets it. The pins of the debug port have no other use, `C52202`. A board that one can buy says there too how a program gets into it, `loader: usb_drive("NOD_G474RE")` (quartzite 22a.2).

## 1.7 Modules

`module channel(..) { .. }` is a piece of a board with ports at its edge, and `inst a = channel(..);` places it. Everything is judged on the *flat board*: each instance is replaced by what its module holds, its parts named `a.rs`. Page 1a has the rules.

## 1.8 `require`, assumed numbers, open rows

- `require usb: vbus.i_load <= 100mA;` is a limit of your own (5.10). `require bridge_off: off(bridge_a) within 8ms source "..";` asks something of the program and is answered there (6.5). A sentence that nobody can answer is refused with the kinds that there are.
- **A number that nobody knows for sure** is written with the name of its weakness: `i: 0mA..=12mA assumed("two measured", expires: 2027-06)`. A reason and an end are needed. The rule is then judged with this number. A rule itself, a limit that is broken or a missing part cannot be excused.
- **An open row** is a rule that could not be judged, because a number is missing. It is one line that names the number and where it belongs.
- `assumed(..)` on a board counts with those of the program under the one number `waivers` (quartzite 18.6).

## 1.9 What `lithos check` says about a board

```text
$ lithos check
board first_led@a: good, open: 1
  v3v3 carries what hangs on it: nobody states the current of d2
```

- It names everything that it finds in one run, in the order of the lines. A rule that could not run because an earlier one has failed is named too.
- With an open row the board is good all the same, the netlist is written, and work on the program can go on. A release waits until no row is open (quartzite 18.10). `--deny-open` makes an open row a refusal.
- A board that is refused has no netlist, and its program is not checked. The exit codes are those of every command (quartzite 22.5).
- **A board that has to be refused** can stand in a file as a test: `test floating_gate expects undriven_input { board t rev a { .. } }` passes when `lithos check` refuses this board with this rule and with no other.

## 1.10 What this rests on

- What this page says about pins and nets has a reference and an opponent (1a.6).
- The compiler checks the codes of this page today, each with a refused board beside an accepted one in the repository, but for `C50104`, `C52202`, `C53115`, `C53704` and the words of a later release.
- The rules about voltages, currents and levels have a reference, a proof and an opponent (4.9, 5.11).

Not claimed: that a board which is accepted does what you want; that two connectors which are plugged together fit.
