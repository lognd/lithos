# 6. Motors, currents, converters, buses

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

Some parts of a board are right only together with a time: two transistors that must never be on together, a current that is measured between two edges, a converter that needs a moment, a line that rises slowly. `lithos check` works out from the part files how much time each of them needs, the netlist carries the number, and a program that gives less is refused at its own number.

## 6.1 What you write and what you read

One motor with three phases, two of them measured:

```cuprite
board esc rev r1 {
    part drv: lib.ti.drv8323rs;
    part q[6]: lib.parts.fet_40v;
    part rs[2]: lib.parts.shunt_1m;
    part motor_a: lib.parts.motor_24v;
    inst bridge_a = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    net isns_ap: analog { rs[0].s1, drv.spa }
    net isns_an: analog { rs[0].s2, drv.sna }
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a); stage adc = u2.adc1.ch(1); }
    require phase_limit: i_phase(bridge_a) <= 30A source "loss sheet, revision 2";
    require bridge_off: off(bridge_a) within 8ms source "loss sheet, one phase stuck on";
    plant drive_a { motor: motor_a, bridge: bridge_a, bus: c_bus, encoder: j_enc,
                    valid: { v_bus: 18V..=30V, i: -40A..=40A, omega: 0[rad/s]..=600[rad/s] } }
}
```

The commonest mistake is a pair of lines that is swapped:

```text
C53731 shunt_lines_wrong: the inputs of `drv.csa(ch: a)` are swapped: `drv.spa` stands at the grounded end of `rs[0]`, `drv.sna` at the other
  --> esc.cup:7:27
7 |     net isns_ap: analog { rs[0].s2, drv.spa }
  |                           ^^^^^^^^
  = note: every current would be read with the wrong sign
```

The files of these parts have, beside the entries of page 2:

| Part | Entries |
|---|---|
| `gate_driver` | `gate_driver: { i_off: 2A, t_skew: 40ns, unpowered: low }`; `pin_roles: { gate_hi_out: [gha, ghb, ghc], gate_lo_out: [..], phase: [..], csa_p: [..], csa_n: [..], csa_out: [..] }`, channel after channel |
| its amplifiers | `csa: { gain, gain_error, v_off, step, slew, t_settle_1pct, settle_margin, zero }` (6.4) |
| `fet`, `resistor` | `qg: 62nC`; `pin_roles: { force: [p1, p2], sense: [s1, s2] }` of a shunt with four pads |
| `mcu`, `thermistor` | `adc: { bits, c_sh, r_ain, v_ref, error }`, `ntc: [ .. ]` (6.6) |
| `motor`, a stepper driver | `motor: { .. }` (6.7), `step: { high: 1us, low: 1us, dir_setup: 1us }` |

## 6.2 Bridges

`std.half_bridges(..)` names transistors that work in pairs; `std.chopper(r:, high:, low:, driver:)` is one pair for a brake resistor. For each pair, else `C52601 bridge_netlist_mismatch`:

- the gate of the high transistor hangs on the output of a channel of the driver for the high side, that of the low one on the output of this channel for the low side, directly or through a resistor;
- the source of the high one, the drain of the low one and the pin with which the driver feels this point are one net; all high drains stand on one supply.
- **Every gate has a resistor to its source,** or the driver holds its outputs low without a supply, `unpowered: low`. Else it is `C52602 gate_float`.
- Of the two transistors of a pair one always counts as open on the pages 4 and 5. The dead time is what makes this true.

## 6.3 Dead time

At a change the gate of one transistor has to be empty before the other one switches on. The bridge needs

```text
gate_fall     = qg / i_off + t_skew
dead_time_min = gate_fall + 20ns
```

| | Comes from |
|---|---|
| `qg` | the file of the transistor, its greatest gate charge |
| `i_off`, `t_skew` | the file of the driver: the least current with which it empties a gate, and by how much its outputs differ in time |
| 20ns | a margin for the wiring; `require gate_margin: dead_time_margin(bridge_a) >= 50ns;` asks for another |

- 62 nC, 2 A and 40 ns make 71 ns and 91 ns. `enable()` lets a bridge on again after `gate_fall` and the dead time (quartzite 9c.2). A program with `dead_time: 20ns..=30ns` is `C53703 dead_time_short`, with `95ns..=105ns` it is accepted. What counts is the register at the fast end of the clock.
- A transistor without `qg` or a driver without these numbers is `C53726 switching_facts_missing`: without a dead time it burns at the first pulse, so this is no open row.
- A driver has the settings of its reset, unless the board says what its resistors choose: `drv.csa(ch: a, gain: 10)`, `std.half_bridges(.., i_off: 1A)`.

## 6.4 Measuring a current

- **Both inputs of an amplifier go to one shunt,** the positive one to the end from which the current comes, the other one to the other end, else `C53731 shunt_lines_wrong`. The message says which case it is: swapped, on two shunts, both on one end, one on no end. A shunt with four pads is measured at its sense pads. A resistor may stand in both lines or in none, and the two are equal.
- **After an edge the reading is wrong for a while,** until the amplifier is within one count of the converter. With its largest step and the size of a count

```text
t_valid = (step / slew + t_settle_1pct * ln(step / count) / ln(100)) * (1 + settle_margin)
```

- `settle_margin: 100%` stands in the file of an amplifier whose sheet gives the settling time as typical. For 1.4 V, 9 V/us and 600 ns at a gain of 20 it is 2.26 us, for a gain of 40 it is 4.20 us.
- The converter samples in the middle of the time in which the low side is on. From the last edge to there it is `(1 - max) / (2 * f) - dead_time`. At 20 kHz with `max: 88%` these are 2.89 us, accepted; with `max: 95%` they are 1.14 us, `C53701 current_sampled_early`. The last sample ends within the same time after the middle, before the next edge.
- **The range has to hold more than the limit.** A chain shows at most `step / (r_shunt * gain)`, 70 A here. It has to reach `phase_limit` and half the ripple, `v_bus / (8 * f * l_phase)`: 30 A and 6.95 A. With a gain of 40 it reaches 35 A: `C53707 current_range_short`. A bridge without a `phase_limit` line has an open row.

## 6.5 Off after a fault

- A board with a bridge says how fast it has to be off, `require bridge_off: off(bridge_a, brake_a) within 8ms source "..";`, else `C53813 bridge_off_time_missing`. It is the time that the transistors survive in the worst short.
- The program is refused, `C53807 panic_path_slow`, when one of two rows of its report is longer: *a fault in the program*, the time of quartzite 14.6; *the core stands still*, the longest time of the watchdog (quartzite 13.4). `within 1us` fails the first.

## 6.6 Converters and thermistors

A converter joins a small capacitor `c_sh` to the pin for the sample time. Its charge comes through the resistance `r_src` in front of the pin, and so does that for the capacitance `c` which the pin and its trace have themselves. One of the two has to hold, else `C53708 converter_source_weak`:

| At the pin | Has to hold | The sample is wrong by at most |
|---|---|---|
| no more than pin and trace | `t_sample >= k * (r_src * (c + c_sh) + r_ain * c_sh)`, `k` the greater of 10 and `(bits + 2) * ln(2)` | 0.25 counts |
| a capacitor to ground | `c >= 2^(bits + 1) * c_sh`; from one sample of this channel to the next at least `2^(bits + 1) * r_src * c_sh`; `t_sample >= k * r_ain * c_sh` | 1.25 counts |

- The usual formula leaves `c` out. With 10 kohm, 5 pF inside and 10 pF of pin and trace it asks for 0.55 us, and then 38 of 4096 counts are missing. 1.55 us are needed.
- **A capacitor of 1 nF is worse than none:** too large to be charged in time, too small to give the charge. 41 nF are enough for 12 bits and 5 pF.
- A divider of two times 1 Mohm would need 76 us, longer than any sample time of an STM32G474. With 80 nF at the pin 0.5 us is enough, and the channel can be read every 20.7 ms.
- A net from a connector has the resistance that the board expects there: `connector cn8: .. { 1: { r_src: 10kohm source "what is plugged in here" } }`.

**A thermistor** has the table of its data sheet, `ntc: [ { t: 0degC, r: 31.1kohm..=34.3kohm }, { t: 25degC, r: 9.9kohm..=10.1kohm }, .. ]`, and no `r`: ten kilohms are true at one temperature alone.

- All that is used of the curve is that it falls. A count, give or take the error of the converter, is warmer than every row that surely gives more ohms and colder than every one that surely gives fewer. The nearest two are its ends. Without one on a side it is `none`: a broken wire, or a temperature beyond the table.
- So close rows make a narrow reading. No formula is laid through them.

## 6.7 The motor

`plant drive_a { .. }` builds the motor of the simulated board out of the facts of its parts:

| From | Facts |
|---|---|
| the motor's file | `motor: { pole_pairs, r_phase, l_phase, ke, rotor: { j, b } }`: resistance and inductance of a phase, volts for each radian a second, inertia and friction of the rotor |
| the bridge, the capacitor, the port | `rds_on`, dead time, `c`, what the supply can give |
| the board | `valid: { .. }`, the box of voltage, current and speed inside which this model is right; else `C53903 plant_valid_missing` |

- What turns with the rotor, a propeller or a wheel, is added by the board: `load: { j: .., b: .. } source ".."`.
- A test in which the model leaves the box ends there and says so.

## 6.8 Buses

- **I2C.** Two parts with one address on one bus are `C51001 bus_conflict` (2.8). The time from 30 to 70 percent is `rise = r * c * ln((0.7 - d) / (0.3 - d))`: all pulls together, the capacitance of all pins and of the trace, and `d`, the share of the supply that the leakage of all pins takes at the pull. Without `parasitic scl { c: 10pF..=40pF }` for both lines it is an open row. The program states the speed and is refused when a line is slower, `Q03517` (quartzite 9b.3). 4.7 kohm, 90 pF and 5 uA make 369 ns: too slow for 400 kHz, which allows 300 ns; 2.2 kohm make 178 ns.
- **SPI.** Each part that gives data has a select net of its own (4.2).
- **USB-C.** Each of the two CC pins of a socket has its own 5.1 kohm to ground. One resistor for both is `C53101 usbc_cc_shared`: such a board gets no supply from a cable with a chip in its plug.

## 6.9 Loads that fire once

An igniter or a burn wire is a port with its facts and two switches in front of it:

```cuprite
board pyro rev a {
    port pyro1: OneShot.out on lib.parts.term_2p { r_bridge: 0.9ohm..=1.6ohm, i_no_fire: 200mA, i_all_fire: 800mA, t_fire: 10ms, pins { fire: 1, rtn: 2 } }
    inst pyro_a = std.one_shot(load: pyro1, fire: q_fire, arm: q_arm, sense: cont_a);
}
```

Else `C53816 one_shot_unsafe`, with the reason:

- **No single part and no single pin fires it.** Two different pins of the processor close the two switches, or a person closes one.
- As long as one switch is open, the load gets less than `i_no_fire`, the current that measures whether it is there included.
- With both closed it gets at least `i_all_fire`, at the lowest supply and the greatest resistances, and the source gives what then flows. 3.0 V over 1.6 ohm and two times 90 mohm are 1.68 A, enough for 800 mA; at 4.2 V the source has to bring 4.38 A.
- The program keeps both closed for at least `t_fire` (quartzite 7b.4).

## 6.10 What this rests on

- `ref/times.py` is the reference for the formulas of 6.3, 6.4, 6.6 and 6.8 and for `scale` and `offset` of 3.4; `ref/times.txt` has 580 answered questions. `ref/times_attack.c` knows no formula: it builds each circuit with values in the ranges and runs it, an amplifier with its slope and its slow end, a thermistor with any falling curve. In 12 million circuits for 110,000 random questions no answer was wrong. Of 33,387 refusals it showed 25,020 with a circuit that fails; the rest ask for a little more. Each of 31 wrong versions was found.
- Why the first line of 6.6 is enough (`ref/times_proof.md`): two capacitors behind resistors settle no more slowly than the sum of all their time constants.
- To check: UM10204, 7.1; the sample time in the data sheet of the STM32G474; the USB Type-C specification on the pull-downs.

Not claimed: ringing, and a gate that the edge of the other transistor lifts; heat in a bridge; what a coil gives back into the supply when a motor brakes; that an igniter fires, or that nothing but its current can fire it; a reading in the presence of noise.
