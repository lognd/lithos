# Ticket ~89FYZG0: board-study gaps D1-D17 -- rows for DECISIONS and CODES

Status: current

Source: the board-study gap design (scratchpad `audits/board_gaps_design.md`, not in the repo; 17 designs D1-D17).
Edits are on branch `ticket/89FYZG0` in `docs/spec/cuprite/` (7.1 to 7.22, CARDS), `docs/spec/lithos/03_syntax/3_6_shared_forms.md`
(N14-L260, N14-L261) and `conformance/cuprite/` (15 cases, 10 fixture facets, 2 examples). Every OLD anchor of the design was
checked against main at d=2026-12-12 (after N14-C48 and N14-L190 landed): all 47 matched exactly. No compiler exists; no case was run.

## Checks the coordinator asked for

- D2 reverses part of N14-C41 (same day). Justified: N14-C41 sent SPI, UART, CAN and USB-device ports to a "project `proto`" that
  had no production (7.3a `cup_file` held no `proto` item; checked), while 7.6 and E16 already named `Spi`, `Uart` and `Can` protos
  that lithos 3.6 did not ship. Shipping four electrical-only kinds (roles, driving face, net type, no number) closes both defects;
  N14-C41 stays for the kinds still not shipped (LIN, RS-485, JTAG/SWD as product ports, Ethernet, RF, Type-C source). The project
  `proto` now has the production `proto_decl` (7.3a) and its record keys (7.6 Shipped protos).
- D6 amends Q61 (diode-OR in v0). Justified: 7.10 already solves a node fed through PWL diodes; only E4 and the budget needed a
  rule, both now stated (charged in full to every feeding rail, highest state). Everything needing a conduction set or `i_reverse`
  stays v0.5 (CU-N1). The old `rail_decl` second alternative had no commas between members (fixed).
- `v_abc` added to `interface O` of `drive_a` in 7.13 and 7.19 (the `dead_time_distortion` term reads `on v_abc`; N14-L190 left it out).
  Example files `7_13_plant.cup` and `7_19_esc_a.cup` refreshed to the new text.

## Amendments to the design made while applying (verified against the text)

1. D5.2 (E4 source count) also counts a source role of a port member (`Power.dc.in` `vin`, `Usb.device` / `Usb.C.sink` `vbus`).
   Without it the existing case `C50401_rail_source` (`rail v3v3 from j1.vin { j2.vin, ld.vdd }`) loses its trigger.
2. D12 changes a 7.19 expected result the design said was untouched: the sensor board's `v3v3` holds `j2.vref` (a `tc2030` position),
   so "delete `tp_3v3`" now passes E15. The 7.19 row now says so and keeps the refusal for `j2.vref` moved off the rail.
3. D14 named in 7.19: the "delete `c_out`" row now names `C53116 regulator_envelope` (note `c_out`).
4. D3.3 oscillator sentence placed after the `fabric_done` sentence (the design's "end of that paragraph" was not unique).
5. D17 (N14-C76) recorded as one paragraph under the 7.21 "Not checked in v0" table.
6. D16 example: a module with a `Power.dc.in` and a `Power.dc.out` port (not `Signal.in`: the role name of a `Signal` port's line is
   not stated anywhere), as a fence in 7.3 Objects and `examples/valid/7_3_module_two_channels.cup`; D2 example fence in 7.6 and
   `examples/valid/7_6_can_usb_ports.cup`. Both are new spec fences, so the examples index stays verbatim.
7. Examples index: 8 stale `lines` ranges fixed (7.3, 7.4, 7.6 had moved under earlier edits, 7.4 under N14-C45).
8. D11 fixture `fx_mcu_pu` has no `af` table (the built-in rows need none).
9. keywords.tsv not changed: `proto` has a `kernel` K head row, and kernel rows count for every product (keywords.md); the design's
   cuprite row is redundant. keywords_check passes.

## Decision rows (append after the last N14-C row)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-c60"></a>N14-C60 | A `pins` role binds one position or a list of joined positions (E6 against the sum of their `current` rows); a position no role binds is addressed `<connector>.<position>` when the port is bound `on <connector name>`; several ports may bind one declared connector with disjoint positions, a position shared only by roles on one rail or ground; one port binds one connector; violations are `C53115 port_pin_map`. | 20 of 24 study boards could not write a USB-C receptacle's doubled contacts and shell, a header carrying a port and spare signals, or several ports on one connector | [cuprite 7.2](../../spec/cuprite/7_2_system_scope.md), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md) |
| <a id="n14-c61"></a>N14-C61 | `std.ports` ships `Spi.controller`/`.target`, `Uart.dte`/`.dce`, `Can.node` and `Usb.device`/`.host` as electrical-only protos (roles, driving face, net type; no number); 7.6 lists the roles of every shipped kind, both `Power.dc` faces use `vin`, `gnd`, and the `Usb.C.sink` data, SBU and shield roles are optional; a project proto is `proto <Name> { electrical { faces, roles, optional } }` (7.3a `proto_decl`). LIN, RS-485, JTAG and SWD as product ports, Ethernet, RF, a motor output, a current loop and Type-C source or dual role stay project protos. Amends N14-C41. | 7.6 and E16 named protos 3.6 did not ship, and the project `proto` of N14-C41 had no production (19 study boards) | [cuprite 7.2](../../spec/cuprite/7_2_system_scope.md), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md#shipped-protos), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c62"></a>N14-C62 | A net's strongest driver is looked for on the net and along a series path (two-terminal `resistor` / `ferrite` parts and FET channels); `open_drain` covers low-side and high-side drivers and a switch contact; a wired bus line and every `pair` role net is `analog`, unread by E2, E3 and E8; a connector position or port role is no E3 driver and never makes a declared type `C50303 net_type_mismatch`; `arbitrated_by` names a subject or its alias; an enabled output on a rail or ground is `C50301 driver_contention`; `fabric_done` and an oscillator's `freq` are traced along a series path. Level-gated arbitration is v0.5. | 17 study boards had no legal type for CAN, USB or RS-485 lines, nets behind a series resistor or a level-shifter FET, and header-driven lines | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c63"></a>N14-C63 | A two-terminal `switch`-class part (button, slide switch, jumper header with shunt, user solder jumper) is a v0 case axis `switch` with states `open` and `closed`; a build-fixed link stays a `resistor`-class part or no part (N14-C44); not-fitted parts, alternative footprints and variants stay v1 (Q329) and a second build is a second `board`; multi-throw switches are v0.5. | reset, boot and user buttons and option jumpers had no stated conduction | [cuprite 7.3b](../../spec/cuprite/7_3b_facet_files.md#header), [cuprite 7.4](../../spec/cuprite/7_4_case_space.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c64"></a>N14-C64 | A rail may also be sourced from the far pin of a series two-terminal `switch`, from the `drain` or `source` pin of a series FET, and from the far pin of a converter's switch-node inductor (then a sourced rail of that regulator). E4 counts as sources the `from` entries, `power_out` member pins (one part's pins once), source roles of port members, and every member through which a rail that is not downstream can feed the rail (a diode cathode; a fuse, ferrite, inductor, switch or FET channel pin); a mismatch with `from` is `C50401 rail_source`. A `power_in` pin outside every `rail_groups` group may be `no_connect`. Extends N14-C34. | load switches, reverse-polarity FETs and external-inductor bucks were refused on correct boards, and the stated diode-OR refusal had no trigger | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md) |
| <a id="n14-c65"></a>N14-C65 | A diode-OR rail, `rail <n> from [<d>.k, ..] { .. }` with every entry a `diode` cathode whose anode is on a rail and no `arbitrated_by`, is v0: a node solved inline, in the highest state of its feeding rails, its `i_load` charged in full to each feeding rail. The second `rail_decl` alternative takes the comma member list and trailers of the first. On a v0.5 rail `arbitrated_by` names the part or pin that selects the conducting source. v0 writes a charger beside a cell with the cell port as the one source and the charger pin as a `power_in` member, charge path unchecked. Amends Q61 (CU-N1). | USB-or-external diode pairs are on most small boards (14 study boards); the printed production had no commas | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.11](../../spec/cuprite/7_11_power_budget_by_mode.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c66"></a>N14-C66 | `boot` has a production: `mode` is `strap(<net or rail or ground>, ..) -> <source>`, `option_bytes(..) -> <source>` or `fixed(<source>)`, `<source>` `.flash` or `.bootloader`; `debug` is `.swd`, `.jtag`, `.isp` or `.updi` with its pins in fixed order, or `none(because:)`; `reset` is a pin or `none`; all three are required, else `C53117 boot_incomplete`. A strap with a second reachable level puts both boot rows under every `firmware_absent` proof. A pin `boot` names needs no `as` and may carry one. Fuse and UICR words that do not select the boot source stay program `fuses { }`. Multi-MCU boot, FPGA configuration and loader debug kinds are v0.5. | `boot_decl` was a bare record; AVR and nRF52 boards had no legal line | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#power-modes-and-boot), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c67"></a>N14-C67 | A strap pin that is a member of a rail or ground is strapped at that level for every strap reader; an I2C target with a fixed facet `addr` has that address; a CC pin on a part pin of role `cc` has its `Rd`; `setting` is a facet form of any part, read by E25, with a carry only for gate drivers and CSAs in v0; a part whose pin kinds depend on a supply topology or option word has one facet identity per configuration. | address and boot pins tied straight to ground were "unstrapped" (9 study boards) | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md) |
| <a id="n14-c68"></a>N14-C68 | 7.3 lists per generic class its pins and boundable fields: polar classes (`diode`, `led`, `tvs`, a `polar` capacitor) have `a`, `k`; `crystal` has `x1`, `x2`, optional `gnd`; a fuse has `i_hold`, `i_trip`, `r`; a capacitor has `v` and a closed `dielectric` enum. `size` is optional, `1812`, `1808`, `2220` join the table, a non-EIA body writes `package:`. A `source` may follow a generic record. | `p1`/`p2` did not say which end is the anode; imported values had nowhere to carry provenance | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#quantities-and-tolerance), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c69"></a>N14-C69 | A `Power.dc.out` (or `Usb.host`) power role on a rail adds the port's authored `i` to that rail's `i_load` in every mode; a `connector` position on a rail adds nothing and prints `unbudgeted: ..`; a board `.out` port's `v_oc` defaults to its rail's band. | six study boards proved a budget with the off-board load left out | [cuprite 7.2](../../spec/cuprite/7_2_system_scope.md), [cuprite 7.11](../../spec/cuprite/7_11_power_budget_by_mode.md) |
| <a id="n14-c70"></a>N14-C70 | Built-in `af` rows `gpio.in_pu`, `gpio.in_pd` (a program-enabled internal pull that E2 and E3 count outside `firmware_absent`, at the facet's pull band) and `gpio.any` (checked as input and as output); a facet `af` row `any: [..]` gives functions legal on every GPIO pin; `unused` takes an optional pin list and prints what it covers when it has none; `unused` is legal on an `fpga` part. | buttons on internal pull-ups failed E2 and E3; breakout pins had no function | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |
| <a id="n14-c71"></a>N14-C71 | E15 counts a `connector` position on the rail or ground as a `.pad` probe and does not count a port role; E1 does not refuse a one-pin net that a testpoint names. | pilots disagreed on headers as probes (12 boards); pad-only nets (4 boards). Closes ~D2JEP74 open item S2.9 | [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.19](../../spec/cuprite/7_19_complete_example.md) |
| <a id="n14-c72"></a>N14-C72 | An `fpga` pin bound to no `fpga_if` port is at its reset state in every case; an `out` or `inout` interface port on a ball tied to a rail or ground is `C50301 driver_contention`. | tied balls could be bound as outputs (4 FPGA boards) | [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md) |
| <a id="n14-c73"></a>N14-C73 | A regulator outside its envelope is `C53116 regulator_envelope` (notes `v_in`, `dropout`, `c_out`, `esr`); a `linear` regulator's input current is `i_load + i_q`. | 7.10 named no code for an envelope refutation | [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md), [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-c74"></a>N14-C74 | The gate-charge bound sums `qg.hi` over every FET a driver output reaches and is undefined (`C53726 switching_band_missing`, note `gate_capacitor`) with a capacitor on the gate path; a `safe` net with a driver that states no `reset` state is not at its off level. Amends N14-C8. | with paralleled FETs or external Cgs the bound was not an upper bound | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#bridges-and-the-dead-time-row) |
| <a id="n14-c75"></a>N14-C75 | A module instance's port roles are members of the parent's nets, rails and grounds as `<inst>.<port>.<role>`; `inst` takes no binding list. | instance binding was unstated | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects) |
| <a id="n14-c76"></a>N14-C76 | Recorded as waiting after the board study: level-gated arbitration, LIN / RS-485 / JTAG / Type-C source protos, multi-throw switches, multi-source rails beyond the diode-OR, multi-part and FPGA `boot`, the sense-chain stage forms, the divider-derived regulator output, per-output `i_max` and cascaded `i_draw` (v0.5); Ethernet and RF checks and the not-fitted axis (v1); no change for port posture "unknown", stackup fields, `mount_face`, and classes outside the 7.3b list. | the remaining groups do not block an STM32, nRF52, AVR or FPGA board of ordinary shape | [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md) |
| <a id="n14-l260"></a>N14-L260 | The `std.ports` list gains `Spi`, `Uart`, `Can` and `Usb` (device and host faces); a kind with one face mates with itself; the roles of the shipped kinds are listed in cuprite 7.6; a `.cup` file may hold `proto` items whose `electrical` layer is one record. | carries N14-C61 into chapter 3 | [lithos 3.6](../../spec/lithos/03_syntax/3_6_shared_forms.md) |
| <a id="n14-l261"></a>N14-L261 | The `electrical` field `pins` maps a role to one position or a list (`pins { name: n \| [n, ..] }`). | carries N14-C60 into the chapter 3 field list | [lithos 3.6](../../spec/lithos/03_syntax/3_6_shared_forms.md) |

## CODES.md changes (exact old / new)

New rows, cuprite table, after `C53114 bus_signal_redeclared` (Contents count cuprite 126 -> 129):

```
| `C53115 port_pin_map` | port `<port>`: `<what>` (`role_unbound <role>`, `position_unknown <pos>`, `position_shared <pos>` by `<a>` and `<b>`, `position_bound <connector>.<pos>` is role `<role>`). Bind every required role to a position of the connector, each position to one role unless the roles share a rail or ground, and write a bound position by its role. | v0 | [7.2](../../spec/cuprite/7_2_system_scope.md) | `conformance/cuprite/C53115_port_pin_map/` |
| `C53116 regulator_envelope` | regulator `<part>` is outside its envelope: `<note>` (`v_in`, `dropout`, `c_out`, `esr`) with `<witness>`. Raise the input floor, pick a part with less dropout, or bring the output capacitance and ESR into the stable window. | v0 | [7.10](../../spec/cuprite/7_10_inline_versus_producer.md) | `conformance/cuprite/C53116_regulator_envelope/` |
| `C53117 boot_incomplete` | `boot`: `<what>` (`field_missing <field>`, `pin_count <kind> takes <n>`, `strap_unheld <operand>`). Write `mode`, `debug` and `reset`; give the debug kind its pins in order; name the strap net, rail or ground that holds the part's boot pin. | v0 | [7.3 Power modes and boot](../../spec/cuprite/7_3_board_model.md#power-modes-and-boot) | `conformance/cuprite/C53117_boot_incomplete/` |
```

Template edits (meaning cell; the rest of each row unchanged):

1. `C50101 unconnected_pin` old: "pin `<pin>` of `<part>` is connected to nothing (a connected `dnc` pin is C50102 dnc_connected)"
   new: "pin `<pin>` of `<part>` is connected to nothing, or is the only member of a net with no `testpoint` (a connected `dnc` pin is C50102 dnc_connected)"
2. `C50301 driver_contention` old: "drivers `<a>` and `<b>` on net `<net>` can be enabled together at differing levels (open-drain pull paths are C50302 pull_path_count)"
   new: "drivers `<a>` and `<b>` on net `<net>` can be enabled together at differing levels, or output `<a>` is enabled on rail or ground `<rail>` (open-drain pull paths are C50302 pull_path_count)"
3. `C50303 net_type_mismatch` old: "net `<net>` is declared `<type>` but its drivers `<pins>` are `<model>`. Declare it `<suggested>`."
   new: "net `<net>` is declared `<type>` but its drivers `<pins>` are `<model>` (a driver reached along a series path counts; a connector or unmated port member is not compared). Declare it `<suggested>`."
4. `C50401 rail_source` old: "rail `<rail>` has `<n>` sources, not one (a `power_in` pin on no rail is C50402 power_in_unrailed)"
   new: "rail `<rail>` is fed by `<n>` sources and names `<m>` after `from`, or a `from [..]` entry is no diode cathode (note `or_entry_not_diode`) (a `power_in` pin on no rail is C50402 power_in_unrailed)"
5. `C50402 power_in_unrailed` old: "`power_in` pin `<pin>` sits on no rail (split from C50401)"
   new: "`power_in` pin `<pin>` sits on no rail and is not a `no_connect` pin outside every `rail_groups` group (split from C50401)"
6. `C51501 rail_unprobed` old: "Add `testpoint <name>: Probe { net: <rail>, .. }`."
   new: "Add `testpoint <name>: Probe { net: <rail>, .. }`, or put a `connector` position on it."
7. `C53102 addr_unstrapped` old: "`I2c.target` `<part>`: address pins sit on no strap net, so no address is derived. Put the address pins on strap nets the facet names."
   new: "`I2c.target` `<part>`: address pin `<pin>` is held by no strap net, rail or ground, so no address is derived. Tie it or put it on a strap net."
8. `C53726 switching_band_missing` old: "nor `qg`; no `dead_time` row is derived."
   new: "nor `qg`, or a capacitor sits on its gate path (note `gate_capacitor`); no `dead_time` row is derived."

Until these rows land, `tools/gates.py` reports `codes_lint unregistered: 21` (the three new codes cited in 7.3, 7.5, 7.10, 7.18,
7.21, 7.22 and CARDS) and `conformance_lint` reports `unregistered_code` x3; every other gate passes.

## Follow-ups outside this ticket (no id assigned)

- quartzite s05 / 16.1: configure a pin bound `as gpio.in_pu` / `gpio.in_pd` with that pull at startup and refuse a program that
  clears it; let a pin bound `as gpio.any` take any row of its `af` table; read `boot.debug` kinds `.isp`, `.updi`, `.jtag` in
  `qz flash` (or refuse them by name); state what a program over a board with no `boot` gets.
- galena 6.10 / 6.15: the iCE40 target kit and the other gap-31 rows.
- cuprite 7.10 owner: confirm the FET-channel DC statement (7.10 last paragraph) against the solver design.
- board_study (~XT0CJST tree): the per-board corrections of design sections 2 and 4 (USB-C `pins` lists, `Can.node` and
  `Usb.device` ports, `analog` bus lines, `boot` fields, `a`/`k` diode pins, `gpio.in_pu` buttons, etc.).
- conformance `_fixtures/pkgs/lib.fx/facets.cupp` `fx_fpga` still lacks the `input`/`vih_min`/`vil_max` rows CARDS gained under
  N14-C33 (pre-existing drift, not changed here).
