# 5. Supplies and limits

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

`lithos check` works out what every net, part and supply of a board can see once nothing moves any more: with each supply plugged in or not, each switch open or closed, each output low, high or off, and every number at its worst end. A board on which something can go beyond its limit is refused, with the number and the state. The levels of signals are on page 4; one calculation serves both pages.

## 5.1 What you write and what you read

```cuprite
board blink_board rev a {
    part u2: lib.st.stm32g474ceu6;
    part d1: lib.generic.led_green_0603;
    part r_led: generic.resistor { r: 1kohm +/- 5%, size: 0402 }
    part r_ledpd: generic.resistor { r: 100kohm +/- 5%, size: 0402 }
    port j1: Power.dc.in on lib.generic.hdr_2p { v_oc: 3.0Vdc..=3.6Vdc, i: 0mA..=50mA, pins { vin: 1, gnd: 2 } }
    ref gnd: ground { j1.gnd, u2.vss, d1.k, r_ledpd.p2 }
    rail v3v3 from j1.vin { u2.vdd, u2.vdda }
    net led: push_pull { u2.pa5 as gpio.out, r_led.p1, r_ledpd.p1 } safe(off: low);
    net led_a: analog { r_led.p2, d1.a }
}
```

```text
C50601 current_rating: `v3v3` can take 61.94 mA, and `j1` brings at most 50 mA
  --> blink_board.cup:6:73
6 |     port j1: Power.dc.in on lib.generic.hdr_2p { v_oc: 3.0Vdc..=3.6Vdc, i: 0mA..=50mA, pins { vin: 1, gnd: 2 } }
  |                                                                         ^^^^^^^^^^^^^
  = note: 60 mA `u2` in mode `run`, 1.94 mA `led`, while `u2.pa5` is high
```

With a header that brings 100 mA the board is accepted.

## 5.2 What an accepted board promises

> **No part beyond its limits.** On a board that `lithos check` accepts with no open row, with every part inside the numbers of its part file, in every settled state of the supplies and every position of a switch: each pin and each part with two ends sees a voltage inside its limits; no pin, part or source carries more current than its limit; each input has a level that its part reads as high or as low; each net marked `safe` is at its off level until the program drives it.

This is guarantee G16 of quartzite. Not claimed are rising and falling supplies, heat, layout, the far side of a connector and wrong numbers in a part file. Two limits are easy to miss (4.3): an input on a net that a program drives has its level from the moment the program drives the net, and one on a line that selects release has it while a chip is selected.

## 5.3 Supplies and their states

A *supply* is a net with a `rail` line. What stands behind `from` makes its voltage.

| `from` names | On when | Its voltage then |
|---|---|---|
| a port: a connector, a cell | plugged in; each port can be plugged in or not | the range of the port |
| the output of a regulator | its input is on | `v_out` |
| one part: a fuse, a bead, a switch, a transistor | its source is on | from that of the source down to that minus its resistance times its load |
| a list of cathodes of diodes | one of the sources is on | from the highest source that is on down to that minus the largest `v_f` |

- A supply that something can switch off (the enable input of its regulator, a switch, a transistor) also stands off alone.
- **A supply that is off** is at 0 V. If something can feed it (5.8), or if nothing on it takes what the pins leak, as at a plug with pull-ups alone, all rules also hold at every voltage up to which it can be lifted: what flows in times its resistance to ground, at most that of the highest supply that is on. With parts on it, it stays below its own largest one. They do nothing, and their outputs let go.
- Supply pins that a part file names together in `rail_groups` are on together and off together, in every state, else `C52101 supply_group_split`. `vdda` behind a switch and `vdd` before it is refused; both behind it is accepted.

## 5.4 Nets that parts join

Nets that are joined by resistors, diodes, switches or transistors are a *group*; supplies and ground end it. For every state each group is solved at every end of every range, and with every set of diodes that can conduct together. The lowest and the highest result hold for all boards that are built of such parts (5.11).

| Part | How it counts |
|---|---|
| resistor, inductor | any resistance in its range |
| diode, LED | from the first current of its table on, any voltage of the table; below that current, any voltage from 0 V to the largest of the table; backwards up to `i_r` |
| switch, button, relay contact | open, and closed with `r_on`; of the two contacts of a changeover switch one is always open |
| transistor | open, and closed with `rds_on`; of the two of a half bridge one is always open (6.2). Open it leaks up to `i_leak`. A MOSFET has its diode `v_sd` beside it |
| potentiometer | its wiper has any voltage between the two ends, behind up to a quarter of its resistance |
| output of an amplifier or a DAC | any voltage from 0 V to its supply |
| any other output | page 4 |
| every pin | takes up to `i_leak` out of its net, or gives it into the net; it gives only while its part has its supply |

- It makes no difference on which side of an LED its resistor sits.
- Of several switches in parallel each may have to carry the whole current. Resistors in parallel share it.
- A net that nothing holds can be anywhere from 0 V to the supply of its pins.
- In a group with more than ten resistors that have a tolerance, each resistor between two of its nets is judged at each end alone, its far end anywhere from 0 V to the highest supply of the group: less exact, never wrong.

## 5.5 Voltage, current, power

**Voltage,** `C50501 pin_voltage`. A pin stays inside `abs_max`, a supply pin inside `operating` too while its supply is on. A capacitor stays inside `v` (`0V..=25V` for one with a plus side), an open switch inside `v`, a diode that blocks inside `v_r`.

**A limit that follows the supply** (`hi: 0.3V, hi_from: vdd`) means that a diode leads from the pin to that supply. If the net can go beyond the limit, the current into the pin counts, with the pin held at the limit: at most the `i_inj_max` of the pin. Without that number no voltage beyond the limit is allowed. What flows into all pins of a part in this way is together at most the `i_inj_max` of the part. The usual trap is a processor without its supply:

```text
C50501 pin_voltage: `u2.pa0` takes 36.43 uA while `v3v3` is off, and 5 uA is allowed
  = note: from `vbat` at 4.2 V through `r_bt`, 100 kohm
```

With 1 Mohm in both halves of the divider it is accepted.

**Current,** `C50601 current_rating`. Every diode, switch, fuse and source stays inside its number, an output pin inside `i_max`; one without `i_max` inside the current for which its level is stated. **The supply pins of a part together** carry what the part takes and what its outputs give, its ground pins the same and what its outputs take: at most the `i_max` that the file states for them. Ten LEDs of 20 mA can be too much for a processor that bears each of them. The LED above, with `d1.a` in `led` and no `r_led`:

```text
C50601 current_rating: nothing limits the current through `d1` while `u2.pa5` is high
```

**Power,** `C50701 dissipation`. A resistor that can burn more than 50 mW needs a stated `p` and stays inside it. A linear regulator burns `(v_in - v_out) * load + v_in * i_q` and stays inside its `p_max`. One that gives 60 mA at 3.3 V burns 563 mW behind 12 V: refused with `p_max: 400mW`, accepted behind 5 V.

A switch may stay closed for ever, so a brake resistor carries the full voltage all the time.

## 5.6 What a supply has to give

The *load* of a supply is the sum of three things, each at its largest and for each power mode: the current of every part on it; what flows from it through pins and parts into each net; what the supplies behind it take. It stays inside the number of its source, for a port also inside the `current` of each connector position that brings it, else `C50601` with the three largest shares.

| Behind the source is | It takes from the source |
|---|---|
| a fuse, a switch, a linear regulator | its load, and `i_q` of the regulator |
| a switching regulator | `load * v_out / (v_in * eta)`, and `i_q` |
| a list of diodes | its load, from every source that can carry it alone |

What an output gives comes out of the supply of its part and is not in the current that the part file states.

## 5.7 Regulators

`C53116 regulator_out_of_range`: a regulator cannot do what the board asks of it. Its input stays inside the range of its file, the capacitors on its output add up to at least its `c_out`, and

| `kind` | has to hold |
|---|---|
| `linear` | `v_out <= v_in - dropout` |
| `buck` | `v_out <= v_in * d_max` |
| `boost` | `v_in <= v_out`; if it can be switched off also `blocks_reverse: true`, for an ordinary one passes its input on while it is off |
| `buck_boost` | nothing more |

A `linear` one for 3.3 V with `dropout: 250mV` behind a lithium cell is refused: it has to give up to 3.366 V, and at 3.0 V it can give 2.75 V. A `buck_boost` is accepted.

## 5.8 What may flow into a supply

`C50401 supply_back_fed`.

- **It has one source,** or a list of diodes, each from another supply. A part between two supplies that no `from` names is computed like any other: 1 ohm between the 5 V of a connector and the 5 V of USB lets 5.53 A through, refused.
- **While it is off,** what flows in is at most its `leak_allowed`, the current that its parts swallow without coming to life. It goes on into the source, if that is off too, unless the part between them says `blocks_reverse: true`. A chip without its supply has its inner pulls all the same, and an open switch in front lets its `i_leak` through.
- **While it is on,** what flows in beyond what its parts take at least has nowhere to go, and the voltage rises. It is at most the `i_sink` of its source: 0 for a regulator or a diode that states none, an open row for a port. A fuse or a switch passes it on to its own source. A pull-up of 2.2 kohm from 5 V to a pin of a sleeping 3.3 V processor sends 754 uA into its supply: refused. One to 3.3 V is accepted.
- A diode of a `from` list passes its `i_r` backwards into every source that is lower: a coin cell behind a Schottky diode is charged while USB is there.
- A current no larger than what all pins of the board can leak together lifts no supply and needs no number. A `leak_allowed` or `i_sink` that is stated holds for it too.

## 5.9 What has to be known

Always needed: `i` of every port, diode, switch and fuse, and of every part in each power mode; `v` of every capacitor and switch, `v_r` and `i_r` of every diode; `abs_max` and `i_leak` of every pin; of a regulator its input range, `i_max`, `i_q`, and `dropout`, `d_max` or `eta`. Needed when a rule reads them: `leak_allowed`, `i_sink`, `i_inj_max`, `p`, `p_max`.

A number that nobody states is an open row, one line with its name. The check goes on and ends with `open: 1`; a release waits. The answer is a number, if need be a careful one that somebody answers for: `i: 0mA..=12mA assumed("..", expires: 2027-06)`. No open row can be waived without one.

## 5.10 Limits of your own

`require usb: vbus.i_load <= 100mA;` asks for more than the parts do; with `over power_mode.sleep` behind it only in this mode. It reads the load of a supply (`i_load`), the voltage of a supply while it is on (`v`, with `<=` or `>=`), or the voltage of a net (`v`, with `<=`). Else it is `C53732 board_require_refuted`, with the number.

## 5.11 What this rests on

- `ref/ranges.py` is the reference for pages 4 and 5. It reads a board as a list of parts and prints every range and what is broken or missing. The compiler does not have these rules yet; it has to give the same answers for the boards of `ref/ranges.txt`.
- Why the ends are enough (`ref/ranges_proof.md`): while the same diodes conduct, every voltage and current moves in one direction when one number moves. So from any real board one can walk to a corner on which it is no smaller.
- The runs stand in 4.9.

Not claimed: what 5.2 leaves out; the coil and the diode of a switching regulator, whose voltages never settle; what a coil does when it is switched off, it needs a diode; what a capacitor leaks; a supply that a person connects the wrong way round. The sum for `c_out` is not part of the reference.
