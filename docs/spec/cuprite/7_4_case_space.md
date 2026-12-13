# 7.4 Case space

Up: [cuprite](README.md) | Prev: [7.3b Facet files](7_3b_facet_files.md) | Next: [7.5 ERC obligations](7_5_erc_obligations.md)

Every obligation is evaluated at every point of:

| Axis | Values | Source |
|---|---|---|
| `power_mode` | the board's declared modes, including the parameterized drive modes `drive(f_pwm, align: .center \| .edge, modulation?)`, `brake`, `coast`, `cranking`, `fault_safe` (CU-B1) | 7.3 |
| rail state | `off`, `ramping`, `on` per rail, under the derived order, plus `firmware_absent` | 7.3 |
| corner | tolerance extremes, and temperature from `ambient.lo` (the cold end) to the part's hot end: the `limit.hi` of the part's `temp_assumed` row when it has one (CU-B4), else `ambient.hi`; `ambient` is the board's `ambient` carry (`board.ambient.temp`), the air around the board as the author states it with `source` | 7.3, chapter 4 |
| `mating` | per mate or port: `mated`, `absent`, `staged` (a partly inserted mate: contacts making in the facet's `first`/`normal`/`last` order; unrelated to the quartzite `staging` slot); on a net that holds a connector pin under no `port`, the `mated` case of that connector is a case point of that net only in a system that mates the connector (7.5 E2); a `port` on the same connector keeps its `mated` case, as does a `port` on any other connector | 7.2 |
| `switch` | per part of class `switch` (a button, a two-terminal slide switch, a jumper header with its shunt): `open`, `closed`; closed, the part is its `r_on` band between `p1` and `p2`; open, no element (decision N14-C63) | 7.3 |
| `silicon_rev` | every revision in each part facet's set | 7.3 |
| `boundary.life` | life corners when a claim reads a `drift(..)` value (component ageing) | chapter 4, 4.9 |
| `supply_event` | per `Power.dc.in` port: the steady point plus every event of the port's `supply_event` set (Supply events, below); a port with no `supply_event` line has the steady point only | this section |

The hot end of the temperature axis is the part's own assumed temperature, not the air: a part that dissipates runs above `ambient`, and the thermal intent the board publishes (`temp_assumed`, proved by fluorite) is the temperature at which its electrical facts must hold. A part with no `temp_assumed` row is read at `ambient.hi`. A row read from a `dc_op` carry takes that carry's two temperatures instead (7.5, 7.13).

`require .. over power_mode`, `over mating`, `over silicon_rev`, `over supply_event` and `over switch` quantify an axis explicitly; the others are implicit in each checker and printed in the witness. A checker evaluates the product of the axes its claim reads, directly or through the values it reads; an axis no read value depends on cannot change the outcome and is not enumerated. This specification states no bound on check time. No verb prints the number of case points an obligation was evaluated over; the axes and their members are in the source, and the witness of a refutation names one point. `over mating` is where hot-plug and partial assembly back-power a board: with `j_dbg` `absent` and `j_pwr` `staged` (ground not yet made), every pin is still checked against its rail state. A claim that should hold only in one mating state names it (`over mating.mated`).

## Supply events

`supply_event from ..` is a port-body line of the cuprite grammar ([7.3a](7_3a_grammar.md), `port_field`), not a field of the proto's electrical layer, so the field list of chapter 3 (3.6) does not hold it (decision N14-C45).

### Form

`supply_event` is the case axis over every `Power.dc.in` port that declares one. Each event is a record in the `surge` record grammar of 7.2, `{ level, duration, z_src, waveform?, source }`; `source` is mandatory, and an event without one is `C53806 supply_event_unsourced`. Events come from a `std.tables` pack. std ships the pack schema and the rows of `std.tables.auto12v@snoaa13` and `std.tables.dc24@snoaa13`, each row labelled "as quoted by TI SNOAA13, not the standard" ([B] TI SNOAA13; the ISO 7637 and ISO 16750 values are quoted from it and labelled so). These are the only std rows that quote a standard's numbers; every other standard's numbers come from a user-supplied pack (decision Q6, 7.5).

```cuprite
port vin: Power.dc.in on j_vin {              // the port's bands (v_oc, i, z_src, surge, esd, pins) are omitted in this fragment
  supply_event from std.tables.auto12v@snoaa13 [pulse_1, pulse_2a, pulse_4_crank, load_dump_5b, reverse, jump_start],
}
```

The event set is exported as the carry `supply_event` (`SupplyEvent@1`, role v) to quartzite, whose 12.7 states what an exported `brownout` asks of a program (`Q33309 supply_event_unhandled`), and to the simulator, where it is the plant input `e` of the drive plant (the plant composer, [7.13, Plant composer](7_13_spice_as_producer.md#plant-composer)); galena and hematite have no reader (CANON K4). In the plant it is a bus voltage source with its `z_src`.

### Rules

- `C53803 clamp_sizing`: at each event where `I_pp = (U_s - V_clamp.lo) / R_i` has `I_pp.hi > 0` (`V_clamp.lo` the clamp's lowest conducting voltage: the low end of its `models.forward` row's first point, or of its `v_clamp` band; the protected pins see the high end, below), `I_pp.hi` lies within the TVS peak-pulse rating at the event duration, its `ratings.i_pp` (7.3; absent, `unproved: missing_fact <tvs>.ratings.i_pp`; with `t_pulse` below the event `duration.hi`, refuted where `I_pp` exceeds its `abs_max.hi`, a rating at a shorter pulse bounding the longer one, else that `unproved`) ([B] TI SNOAA13: a 0.5 Ohm source may drive about 1000 A). A TVS with a `models.forward` row is an element of the event point's inline solve, so E5 reads every pin on the rail at the clamped voltage; one with no such row enters the event point as a clamp at the high end of its `v_clamp` band (`v_clamp: { i: <I>, v: <band> }`, the clamping voltage at the stated pulse current), so E5 reads each pin on the rail against `v_clamp.v.hi`, valid only where `I_pp.hi <= v_clamp.i`, else `unproved: missing_fact <tvs>.models.forward`; with neither, the event point is `unproved: missing_fact <tvs>.v_clamp` (decision N14-C88).
- `C53804 reverse_polarity`: for every `reverse` event, every pin and body diode on the rail is checked by E5 and E6 (7.5) at the negative bus voltage.
- `C53805 uvlo_window`: for every functional mode, the driver keeps running through the event, `v_supply_min(event) > uvlo.fall.hi` (a running part drops out at its falling threshold), and restarts after it, the event's final level above `uvlo.rise.hi`; in a mode that starts the part during the event (a `cranking` mode, a start-up case of 7.3) `uvlo.rise.hi` is the bound throughout (decision N14-C93); and `v <= uvlo.fall.lo` implies every bridge drive net at its off level, the inactive level its gate-driver facet `pin_roles` row states (`C53815 brownout_drive_not_off`; the safe-load state of 7.3).
- Fast bursts (ISO 7637-3 coupling) are v1 (7.21).

All four codes (`C53803 clamp_sizing`, `C53804 reverse_polarity`, `C53805 uvlo_window`, `C53815 brownout_drive_not_off`) are emitted by cuprite and are v0.
