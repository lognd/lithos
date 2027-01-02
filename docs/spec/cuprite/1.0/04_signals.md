# 4. Signals

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

Which output drives a net, what holds it while none does, and whether every input can read it: `lithos check` answers this for every net in every state of page 5. It refuses a net that can float, two outputs that work against each other, a level that an input cannot read, and a transistor that can switch on while the processor starts.

## 4.1 What you write and what you read

```cuprite
board pump rev a {
    part u2: lib.st.stm32g474ceu6;
    part q1: lib.generic.fet_n_30v;
    net gate: push_pull { u2.pa1 as gpio.out, q1.g }
}
```

A processor drives none of its pins until its program has set them up. Until then nothing holds this gate, and leakage can switch the pump on:

```text
C50201 undriven_input: nothing holds `gate` until `u2.pa1` drives it: it can be anywhere from 0 V to 13 V, and `q1` is off only below 1 V
  --> pump.cup:4:9
4 |     net gate: push_pull { u2.pa1 as gpio.out, q1.g }
  |         ^^^^
  = fix: part r_gate: generic.resistor { r: 10kohm +/- 5%, size: 0402 } between `gate` and `gnd`
```

With this resistor the board is accepted. With 1 Mohm it is not: the two pins can leak 1.1 uA together, and that lifts the gate to 1.16 V.

## 4.2 The kinds of nets

| `net n: ..` | Who drives it |
|---|---|
| `push_pull` | outputs that drive high and low, one at a time |
| `open_drain` | any number of outputs that only pull low; a pull holds it high |
| `analog` | a voltage that is measured; no pin on it reads a level |
| `strap` | pulls alone; a chip reads it while it starts, so it has its level always, also at a pin of a processor |

- An output of the wrong kind is `C50303 net_type_mismatch`: a push-pull output on an `open_drain` net, or nothing but open-drain outputs on a `push_pull` net.
- Two outputs on one `push_pull` net are `C50301 driver_contention`, and so is an output on a supply or on ground.
- **Outputs that a select releases** may share a net. The part file says it, `when: { csb: low }` at the data output of a chip. Each of them needs a select net of its own, which stands on no supply and no ground and moves with no other select. The program selects one at a time, and before it runs each select is held at the level that releases (4.7). Two chips on one select are refused, and so is a shared line with one chip that has none.
- A pin `as gpio.any` can be an input or an output, whatever the program likes. Both are checked.
- **A pin with two uses,** `u2.pa5 as gpio.out or tim2.ch1`, is checked for each of them: in each use every rule of this page and of page 5 holds for the net, and the net has one driver. The range of a net is that of both uses together.

## 4.3 When a net is looked at

- **A pin of a processor** is as the reset left it until the program sets it up: it drives nothing, and only a pull that the part file states for the reset holds it. From then on it is as the board file says, and its `pull(up)` is there while it reads a level: not while it drives, and perhaps not while a converter reads it. Each pin counts for itself, because a program sets its pins one after the other, and a pin in a net that it does not use stays as the reset left it. So where a net hangs on two pins of the processor, the pull of the board has to win against the pulls of both: 10 kohm +/- 5% to ground against one pull of 25 kohm leaves 30 percent of the supply, against two 46 percent, which is no low.
- A program *can drive* a net when an output of its processor stands on it, reaches it through parts, or stands at the gate of a transistor that switches it. It *drives* the net from the moment one of these pins is set up.
- An input on a net that a program can drive has to read a level while the program drives the net. Every other input has to read one always; a pin of a processor from the moment it is set up.
- A line that a select releases is not read between two transfers, and need not have a level then.
- **A net with a pin of a connector** has its far end somewhere else. Its inputs are not asked for a level, and what comes in from outside is not known here (page 5 still holds for all that this board does to it). But an open-drain net has its pull on this board, and a safe net is safe without a cable.

## 4.4 Levels

`C50801 logic_level`. An input reads low up to its `vil_max` and high from its `vih_min`. Both can follow the supply of the part (`vih_min: 0.7 * vdd`); they are compared at the same voltage of this supply.

- **An input reads what the output gives:** low while it is low, high while it is high. This holds for every input on the net of the output and on nets behind resistors alone. If several outputs reach a net through parts, its inputs read one of the two levels, never something between.
- An output stands between its supply and `voh_min` when it is high, between ground and `vol_max` when it is low, up to the current for which the file states the level. On a net that somebody reads it carries no more than that, else it is this code too.
- The gate of a transistor reads low up to the smallest `v_th` and high from `rds_on_vgs`, the voltage for which its `rds_on` is stated. The base of a bipolar one is a diode to its emitter, and low below the first voltage of its table.

```text
C50801 logic_level: `gate` is 2.8 V to 3.4 V while `u2.pa1` is high, and the `rds_on` of `q1` is stated for 4.5 V
```

A transistor whose `rds_on` is stated for 2.5 V is accepted. An output of a 1.8 V part at an input of a 3.3 V part is refused for the same reason: 1.31 V to 1.89 V is no level there.

## 4.5 Nets without an output

`C50201 undriven_input`. An input that no output drives needs a level all the same, from a pull, a switch or a supply, in every position of every switch.

```cuprite
board keys rev a {
    part u2: lib.st.stm32g474ceu6;
    part s1: lib.generic.key_smd;
    net key: open_drain { u2.pb5 as gpio.in pull(up) active_low, s1.p1 }
    ref gnd: ground { u2.vss, s1.p2 }
}
```

- This is accepted. Without `pull(up)` and without a resistor the net is anywhere from 0 V to 3.4 V while the key is up: refused.
- **A key changes what the input reads,** else its pull points the wrong way, `C50302 pull_wrong`. With `s1.p2` on the supply this input would read high for ever; there `pull(up) active_low` becomes `pull(down)`.
- The leakage of all pins on the net, and of its diodes and open transistors, flows through the pull: 1 Mohm and 2 uA are 2 V. A pull of 100 kohm at 3.3 V holds no input beside a Schottky diode that lets 10 uA back.
- An input that is left open (1.3) is a net with one pin: it needs a pull inside its part.
- An input can be tied to a supply or to ground. It reads the voltage of that supply.
- **A supply that is off is at 0 V,** and a pull to it pulls down. That is a level like any other. But if something can feed this supply, or no part stands on it, nobody knows how high it is (5.3): then the pull holds nothing.
- The pull inside a chip that has lost its supply works against the others.

## 4.6 Open-drain nets

`C50302 pull_wrong`.

- With all outputs off, the pull brings the net to a level that every input reads as high, against the leakage of all pins. A pull to ground is refused.
- All pulls together put no more into an output than the current for which its `vol_max` is stated. 1 kohm at 3.3 V on a bus with a sensor that can take 3 mA is refused with 3.58 mA, 2.2 kohm is accepted.
- **Pulls behind the switch of a sensor are accepted.** With the sensor off the whole bus is low, and the processor reads that. With a second pull to the supply of the processor it is refused: this one feeds the sensor through the bus. All pulls on the supply of the processor are accepted, if the sensor stands it (5.5, 5.8).

## 4.7 Safe nets

`safe(off: low)` behind a net says: this level is harmless.

- **While no program drives the net it is at this level** in every state: before the program runs, while the processor has no supply, and in a program that does not use the net. Low means that every pin on the net that states levels reads low. Else it is `C50201`.
- A net counts as `safe` without the word when a program can drive it through parts or directly and one of these stands on it: the gate or base of a transistor, with the level at which the transistor is off; an enable, a select or a reset, with the level at which the part rests, `off: low` or `off: high` in its file. What the board says with `safe(..)` goes before that. At a select that shares its line it has to be the level that releases (4.2), else it is `C50201` too.
- For `off: low` a pull to ground is enough, and it needs no supply. For `off: high` the pull goes to the supply of the part that has to stay off, and a pin of a processor on this net says `active_low`, for off is high and on is low; else it is `Q07126 facts_contradict` (quartzite 8.2).
- **A transistor whose gate a program drives counts as open while no program drives that gate,** because its net is safe at the level at which it is off. If the board calls the other level safe, it counts as open and as closed. So `safe(off: high)` at a second transistor behind the first one is accepted when it has its own pull-up. A gate that hangs on the output of its own transistor shows nothing.
- A net on which nothing states a level has no level to be safe at: an open row (4.8).

What the program does with a safe net at its start and in a panic is said on page 8 of quartzite.

## 4.8 What has to be known

Of every input `vil_max` and `vih_min`; of every output `vol_max` and `voh_min` with the currents `iol` and `ioh` for which they are stated, of an amplifier `i_max`; of every pin and every transistor `i_leak`, of every diode `i_r`; of a pull inside a part its resistance and whether it is on after the reset. One that nobody states is an open row (5.9).

## 4.9 What this rests on

- The reference of this page and of page 5 is `ref/ranges.py`, its proof `ref/ranges_proof.md` (5.11).
- `ref/ranges_attack.c` knows no range and no corner. It gives each part one value inside its file, solves the whole board as a circuit with real diode curves, and walks towards the nearest limit. In 13.5 million such circuits for 2,710 random boards of 2 to 8 parts none of the 522 that the reference accepts broke in a settled state. One showed a short while a supply behind a switch rises, which this page does not claim. Of 5,427 findings it did not show 49: there the reference is more careful than it has to be, or the search was too short. Each of 66 wrong versions was found.
- `ref/ranges.txt` has 755 boards with their answers.
- The questions are those of any schematic checker. Here they are asked for every state, with leakage, tolerances and the time before the program runs.

Not claimed: what happens while a supply rises or falls; how fast a level is reached, noise and its margin, ringing; that a net which the program never uses has a level; what a boot loader does with the pins before the program starts; that a bipolar transistor gets enough base current. A transistor whose source stands on a signal, as in a level shifter for a bus, counts as open and as closed whatever its gate says: that is safe, and can refuse a good board.
