# 7.4 Case space

Status: current

Since 1.0: [5. Supplies and limits](1.0/05_supplies_and_limits.md) goes before this text.

Up: [cuprite](README.md) | Prev: [7.3b Facet files](7_3b_facet_files.md) | Next: [7.5 ERC obligations](7_5_erc_obligations.md)

Every obligation is evaluated at every point of:

| Axis | Values | Source |
|---|---|---|
| `power_mode` | the board's declared modes, including the parameterized drive modes `drive(f_pwm, align: .center \| .edge, modulation?)`, `brake`, `coast`, `cranking`, `fault_safe` (CU-B1) | 7.3 |
| rail state | `off`, `ramping`, `on` per rail, under the derived order, plus `firmware_absent` | 7.3 |
| corner | tolerance extremes, and temperature from `temp_amb.lo` (the cold end) to the part's hot end: the `limit.hi` of the part's `part_temp` row when it has one (CU-B4), else `temp_amb.hi`; `temp_amb` is the board's `boundary` record (`board.boundary.temp_amb`), the air around the board as the author states it with `source` | 7.3, chapter 4 |
| `mating` | per mate or port: `mated`, `absent`, `staged` (a partly inserted mate: contacts making in the facet's `first`/`normal`/`last` order; unrelated to the quartzite `staging` slot); on a net that holds a connector pin under no `port`, the `mated` case of that connector is a case point of that net only in a system that mates the connector (7.5 E2); a `port` on the same connector keeps its `mated` case, as does a `port` on any other connector | 7.2 |
| part state, and each declared `axis` | per facet `states` entry of a part (`<part>.<state>`: a button or jumper `pos: [open, closed]`, a three-position header `pos: [a, b, off]`, a relay, an analog switch), its values; an `axis` line gangs several of them, or names a design-level choice, as one axis ([State axes](#state-axes)); the `paths` rows of the part whose `when` reads the state conduct or open accordingly (7.3 Conduction paths; decisions N14-C63, N14-C108) | 7.3b, this section |
| `silicon_rev` | every revision in each part facet's set | 7.3 |
| `boundary.life` | life corners when a claim reads a `drift(..)` value (component ageing) | chapter 4, 4.9 |
| `supply_event` | per `Power.dc.in` port: the steady point plus every event of the port's `supply_event` set (Supply events, below); a port with no `supply_event` line has the steady point only | this section |

The hot end of the temperature axis is the part's own stated temperature, not the air: a part that dissipates runs above `temp_amb`, and the thermal intent the board publishes (`part_temp`, proved by fluorite) is the temperature at which its electrical facts must hold. A part with no `part_temp` row is read at `temp_amb.hi`. A row read from a `dc_op` carry takes that carry's two temperatures instead (7.5, 7.13).

`require .. over power_mode`, `over mating`, `over silicon_rev`, `over supply_event` and `over <axis>` (a declared axis, or `<part>.<state>` for an unganged part state; `over switch` is every unganged state of the parts of class `switch`) quantify an axis explicitly, always with the one word `over`; the others are implicit in each checker and printed in the witness. A checker evaluates the product of the axes its claim reads, directly or through the values it reads; an axis no read value depends on cannot change the outcome and is not enumerated. The product of the state axes a claim reads is capped by the policy key `cases.max` ([State axes](#state-axes)); beyond that cap this specification states no bound on check time. `lithos check --cases` prints, per obligation, the axes read and the number of points; the witness of a refutation names one point. `over mating` is where hot-plug and partial assembly back-power a board: with `j_dbg` `absent` and `j_pwr` `staged` (ground not yet made), every pin is still checked against its rail state. A claim that should hold only in one mating state names it (`over mating.mated`).

## State axes

A design-level choice is declared once, on the board, and exported (decision N14-C108). One declaring form, one binding word (`case`), one quantifier (`over`).

```cuprite
axis cells: [s13, s16] { jp1.pos: [closed, open], jp2.pos: [closed, open] }   // 2 points, not 4: the two jumpers move together
axis cfg:   [flash_a, flash_b] { jp3.pos: [a, b] }                             // a 3-pin header picks the configuration flash
axis card:  [none, ram, av_out] on j_exp;                                      // which card is seated on j_exp
axis build: [left, right];                                                     // an assembly variant: part u7: imu when build.left;
axis phase: [config, run] { spi_sel.level: [low, high] }                       // a program-driven bus phase
require v_stack <= u1.ratings.vc.abs_max.hi over cells;
```

- Declared by parts. A facet states a part's own positions and who sets them: `states: { pos: [a, b], set_by: .user }` (7.3b). `set_by` is `.user` (a hand: a button, a jumper, a switch), `.pin` (a level on a pin of the part the state names with `pin:`), `.program` (firmware or RTL), `.mate` (what is plugged in) or `.build` (fixed at assembly: a solder jumper, a fitted option). The generic `switch` class ships `states: { pos: [open, closed], set_by: .user }`, so a v0 source with buttons and jumpers does not change.
- The product rule. Part states with no `axis` line are independent and multiply. An `axis` line gangs the states it lists: each point gives every listed state one value, and combinations no point names are not case points. A gang entry is `<part>.<state>` or `<net>.level` (`low`, `high`: a strap or select net several parts read); a state or net in two axes, a value list whose length differs from the point list, or a value the facet does not list is `C53118 axis_malformed`.
- `axis <name>: [..] on <connector>;` names what is mated at one connector (`.mate`). The point `none` is the `absent` case of `mating`; every other point is a seating, and a `system` states which one a mate seats with `mate main.j_exp <-> ram_card.p1 case main.card.ram;` (7.2). With no system every point is checked.
- An axis with no gang and no connector is a `.build` axis unless a gang or a quartzite `case` binding says otherwise: each point is one build of the board. `part <ref>: <kind> when <axis>.<point>` fits the part at that point only; at every other point it is no part and its footprint is unfitted (`dnp`, 7.20). One `when` names one point: a part fitted at two of three builds is two axes or two points merged. ERC, the budget and the layout comparison run per point, and `board_netlist` lists the parts of each point, which is what a BOM view prints per build (the view itself is v1, decision Q65). A second board is no longer needed for a second build (decision N14-C63 amended).
- A `.program` axis (a ganged select net an MCU or FPGA pin drives, or a facet state with `set_by: .program`) is enumerated like any other: a row that holds at every point is `proved` with no help. A row that holds only if the program keeps the axis at one point, or never at two together (the exclusivity of two rail sources, the direction of a translator), is `unproved: program_select(<axis>)` until the program proves the binding: a quartzite `mode .. case <axis>.<point>` (quartzite; decision N14-Q192) returns the proof, and the row names it with `proved_by`. A select pin a program drives that is in no `axis` is read at both levels in every check, and a row that needs one of them is the same `unproved`. E3 prints `join:E3_program_select` in place of that row where the axis gangs an enable of the two drivers (decision N14-L904).
- Export. `board_netlist.axes` carries `{ <name>: { points: [..], set_by, on?, gangs: { .. } } }`. Every other product binds with `case <axis>.<point>` and quantifies with `over board.<axis>`: a quartzite `mode`, a `case:` key of a fluorite state record, `over board.<axis>` on a galena interface field (so a card-dependent FPGA pin role is one field per point). A boot source a jumper picks is `boot .. { mode: [.. case cfg.flash_a, .. case cfg.flash_b] }` (7.3), and the board revision a strap states is an axis ganged to the `identity` strap levels.
- The cap. The number of case points of one obligation over state axes (declared axes and unganged part states together) is at most the policy key `cases.max` (`[policy]` or a file-level `policy { }`, lithos 10.2; default 1024, the count of ten independent two-position parts, provisional (r3 decision S13): no board of [7.19](7_19_complete_example.md) declares an `axis` or a facet `states`, so the largest count there is 1, and the `cells` example above reads 2; provisional). Above it the obligation is not evaluated: `C53119 case_space_exceeds_cap`, naming the three largest factors and the `axis` line that would gang them. Thirteen solder jumpers that state one cell count are one axis of two points, not 8192 points over the cap.

Retired by this form: the `switch` axis as a construct of its own (it is the unganged `pos` state of a `switch` part), the planned multi-throw `throws` axis (a part with three positions lists three values), the v1 not-fitted axis (decision Q329: it is a `.build` axis), and a separate "which card" value on `mating`.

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
