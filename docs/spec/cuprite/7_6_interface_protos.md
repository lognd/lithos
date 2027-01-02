# 7.6 Interface protos

Status: current

Up: [cuprite](README.md) | Prev: [7.5 ERC obligations](7_5_erc_obligations.md) | Next: [7.7 Reference layer](7_7_reference_layer.md)

The electrical layer of a proto states what every instance must satisfy, so an interface rule is written once in the proto and checked at every port.

| Proto rule | Check | Refusal |
|---|---|---|
| `Usb.C.sink` needs one `Rd` per CC pin | two CC pins sharing one pull-down resistor is not a sink; a CC pin wired to a part pin whose facet `pin_roles` names it `cc` (a Type-C controller or PMIC with an internal `Rd`) has its `Rd` | `C53101 usbc_cc_shared` |
| `I2c.target.addr` binds to a strap | the address is the facet `addr` plus the weight of each `strap` pin held high, the pin held by a `strap` net or by membership of a rail or ground (7.3, decisions N14-L909, N14-L910); a part whose facet states no `strap` has the fixed `addr`; a target with an address pin held by neither has no address (decision N14-C67) | `C53102 address_pin_open` (an `unproved: missing_fact` naming the pin) |
| port kinds on one mate agree; two ports of one board on one net are of one proto kind | a `Power.dc.out` face meets a `Power.dc.in` face; a `Can.node` face meets a `Can.node` face; two ports of one board sharing nets are the same face at two connectors (or the two faces of a pass-through) and are not mated to each other | `C53103 proto_kind_mismatch` |
| levels, `v_oc`, `z_src`, `z_in` | band checks of 7.8 at every mate and every port-to-part connection | the 7.8 and 7.9 families |
| every external port of a board or system declares a transient (`surge`, `esd` or `transient: none(because: "..")`); a `todo` stub board is exempt, since its owning team's ICD carries the declaration | an external port with none cannot be checked against what the outside world may do to it | `C53104 transient_undeclared` |

The shipped `Usb.C.sink` proto fixes only the CC rule above. The VBUS band and the current the port accepts are the port's own `v_oc` and `i` fields, written by the author with `source` and checked by 7.8 against whatever the port mates with. v0 checks nothing on the D+ and D- pair beyond the 7.8 bands; differential impedance rows on a board are v0.5 (`pcb_intent`, 7.14). Rationale: the proto states no number it cannot source, and a charger's advertised current is a fact of the mating end.

## Shipped protos

The electrical layer of each `std.ports` kind (lithos 3.6). Roles in brackets are optional. A shipped proto states roles, the face that drives each line and the net type of the role's net; it states no number (decision N14-C61).

| Kind, faces | Roles | Net of the role | Rule beyond 7.8 |
|---|---|---|---|
| `Power.dc` `.in` / `.out` | `vin`, `gnd` (both faces use the same names) | rail, ground | 7.8, 7.11 |
| `I2c` `.controller` / `.target` | `sda`, `scl`, `gnd`, [`shield`] | `open_drain` | E10; `addr` (above) |
| `Spi` `.controller` / `.target` | `sck`, `mosi`, `cs` (driven by the controller), `miso` (driven by the target), `gnd` | `push_pull` | E10 mode and levels |
| `Uart` `.dte` / `.dce` | `txd`, [`rts`] (driven by the DTE), `rxd`, [`cts`] (driven by the DCE), `gnd`; lines are named from the DTE side on both faces | `push_pull` | none |
| `Can` `.node` | `can_h`, `can_l`, [`gnd`], [`shield`] | `analog` (kind `pair`) | none in v0 |
| `Usb` `.device` / `.host` | `vbus`, `gnd`, `dp`, `dn`, [`id`], [`shield`] | `vbus`: rail (a source role on `.device`, `rail .. from usb.vbus`; a load on `.host`, 7.11); `dp`, `dn`: `analog` (kind `pair`) | none in v0 |
| `Usb.C` `.sink` | `vbus`, `gnd`, `cc1`, `cc2`, [`dp`], [`dn`], [`sbu1`], [`sbu2`], [`shield`] | as `Usb.device`; `cc1`, `cc2`: `analog` | `C53101 usbc_cc_shared` |
| `Motor.bldc` `.drive` / `.motor` | `u`, `v`, `w`, [`pe`], [`shield`] | `analog` (switched phase nets; the K6a commit owner's outputs, never read by E2 or E8) | the `.drive` face's phase current band is `0A..=phase_limit.hi` where a `std.half_bridges` instance drives the roles (7.3 CU-B6), else the authored `i_phase` field (a driver with internal FETs: its output rating); the `.motor` face is a `motor` facet's `<part>.port`; a mate checks the drive band inside the motor's rated phase current and the phase order (`C53204 phase_sequence`); E6 reads each position at the band's `hi` (decision N14-C143) |
| `OneShot` `.out` / `.load` | `fire`, `rtn`, [`shield`] | `analog` | CU-B7 (7.3): the fields `r_bridge`, `i_no_fire`, `i_all_fire`, `t_fire`, `t_no_fire` (a duration, or `unbounded` where the datasheet states a continuous guarantee; absent: `unproved: missing_fact <port>.t_no_fire`) are required on the `.out` face, and a port of this kind is legal only as the `load` of a `std.one_shot` instance (else `C53817 one_shot_row_missing`) (decision N14-C139) |

**Out of v0.5 (decision N14-L500).** The shipped protos above name no I3C bus (dynamic addressing, in-band interrupts) and no DShot or SBUS signal proto, and the quartzite claim for each is not built (quartzite 12.3). A project proto spelled to carry one is an ordinary project proto, checked only for the electrical rules it states; the toolchain does not read it as an I3C, DShot or SBUS link. SBUS is the first candidate for v0.5.

A project proto is written in a `.cup` file as `proto <Name> { electrical { faces: [<face>, ..], roles: { <role>: { kind: power | ground | signal | pair | rf | shield, from: <face> | any, type: push_pull | open_drain | analog }, .. }, optional: [<role>, ..] } }` ([7.3a](7_3a_grammar.md) `proto_decl`; `type` is written for `signal` roles only; one face name declares a kind that mates with itself). `from` is written for `signal` roles and for `power` roles. On a `power` role it names the face that supplies the line: on a port of that face the role is a load member of its rail, and 7.11 adds the port's authored `i` band (and `i_pulse` to the inrush row) as for a `Power.dc.out` port; on a port of any other face it is a source role, counted by E4 and legal after a rail's `from`; a `power` role with no `from` is a missing fact: a rail that holds it is `unproved: missing_fact <port>.<role>.from` in E4 and in the 7.11 budget, and the role may not follow a rail's `from`; `from: any` means either end may supply: where the rail's `from` list does not name it, E4 counts it as a source and 7.11 charges the port's `i.hi` as a load, and where the list names it, it is that source (decisions N14-C83, N14-L907). The shipped power roles read the same way: `Power.dc` `vin` is `from: out`, `Usb` `vbus` is `from: host`, and `Usb.C.sink` `vbus` is supplied by the source face, which ships as no kind. In a one-face kind, a `signal` role may be `from: peer` (driven by the mating end), and the record key `cross: { <role>: <role>, .. }` pairs each role this end drives with the role it meets at a mate (a full-duplex link: `cross: { tx_p: rx_p, tx_n: rx_n }`, the roles of a pair of either kind, `signal` or `pair`); a mate of two such ports joins a crossed role to its partner, never to itself (7.2, `C53207 mate_role_mismatch`; decision N14-C84). The shipped kinds are this form in the std package, and this table is their content (decisions N14-C41, N14-C61). `Ac3ph`, `Stream<T>` and `Signal<T>` keep the definitions of lithos 3.6 and 7.9. Named for a later std release, project protos until then: `Audio.speaker` (a bridge-tied or single-ended speaker load: roles `p`, `n`, fields `z_load`, `p_out`; decision N14-C136), LIN, RS-485, Ethernet, Type-C source and dual-role.

An `rf` role (an antenna feed, a coaxial port). The port that holds it takes four authored fields with `source` (decision N14-C144): `f` (the frequency band), `z0`, `p_out` (the largest conducted power the board can put on the role, a `dBm` value: the radio or amplifier facet's output-power row at the setting the board allows, or `none(because: "receive only")`) and `antenna: { gain: <band, dB over isotropic>, source } | none(because: "..")` for what is attached. `<port>.eirp` is `p_out + antenna.gain` (one referenced term, lithos 4.3). v0 checks arithmetic on these and nothing else: a regulatory limit is a `require` the author writes (`require eirp_band_m: ant.eirp.hi <= 14dBm source "regional limit, band M" at assumed;`), closed on bench evidence by a `test`-tagged compliance row (7.7); a claim that reads `eirp` on a port with no `p_out` or no `antenna` is `unproved: missing_fact <port>.<field>`. Antenna match, radiated pattern, harmonics and the supply current of a transmit burst beyond the part's `power_states` row are not modelled ([7.21](7_21_v0_cut_and_tiers.md#not-checked-in-v0)).

```cuprite
connector j_can: can_hdr_3p { side: .top }                // illustrative facets; a port `on` a declared connector binds its positions
connector j_usb: usb_micro_b { side: .top }
port can: Can.node on j_can { transient: none(because: "bench harness, illustrative"), pins { can_h: 1, can_l: 2, gnd: 3 } }
port host: Usb.device on j_usb { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench host, illustrative"), pins { vbus: 1, dn: 2, dp: 3, gnd: 5 } }
net can_h: analog { can.can_h, u4.canh }
net can_l: analog { can.can_l, u4.canl }
net usb_dp: analog { host.dp, u2.pa12 as usb.dp }         // `host.dp` is the port's role; `usb.dp` is the MCU's peripheral signal (its `af` row)
net usb_dn: analog { host.dn, u2.pa11 as usb.dm }
```

A port role is written `<port>.<role>` and names a line of the cable side; `as <row>` names the function a part pin takes from its facet's `af` table, so the two names never refer to each other. `transient: none(..)` is right only for a port that never leaves the bench; a port a user plugs into states `esd` (7.2) and the board carries the clamp, as in [A USB-C sink](#a-usb-c-sink).

A required role the board leaves unconnected is listed `nc` (`unused { usb.vbus }: nc;`: a self-powered `Usb.device` that never senses VBUS, or whose VBUS link is not fitted); the role then sources no rail, adds no load and joins no check, while the port's authored fields stay what the mating end is checked against. A required role in no net, rail, ground or `nc` line is `C50101 unconnected_pin` (E1); an optional role may simply be absent (decision N14-C82).

`Signal<T>` (`.in` / `.out`, lithos 3.6) has one line, the role `sig`, driven by the `.out` face, and the optional role `gnd`. The net of `sig` takes the type its driver gives (`push_pull` or `open_drain`; `analog` for a `T` that is an analog quantity). In a parent, an instance's `Signal` port is the member `<inst>.<port>.sig` (`net din1: push_pull { u2.pa3 as gpio.out, ch_a.din.sig }`; 7.3, decision N14-C75). Decision N14-C85.

Galena's `interface` carry (`Interface@1`, role v) imports the FPGA's pin demands as ports (`use galena:top.interface as fpga_if;`): IO standards and drive strengths are galena's statements; pin and bank assignment is cuprite's. Galena's `G90102 clock_region` (a regional clock reaching logic or pins outside its region, chapter 6) names the cuprite pin assignment as the fix site: the diagnostic lists the offending pins in `pin_map` or offers galena's `buffer global`. Galena's `clock_demands` enter cuprite as placeholder parts, `generic.crystal` for a crystal and `generic.ic` for an oscillator or clock generator (a clock-source facet section is v0.5, decision Q726), never as a `Supply` (a `Supply` is a power source, 7.12).

An `fpga_if` port binds to a ball of the FPGA part by net membership: a net that lists the member `fpga_if.<port>` also lists exactly one pin of the FPGA part the interface targets (`fpga.<ball>`), and that pin is the port's ball in `pin_map` (7.17).

```cuprite
net g_ah: push_pull { fpga_if.gate_ah, fpga.c4, drv.inha }   // illustrative ball and pin names
```

Each `fpga_if` port is a member of exactly one net. A pin of an `fpga` part that no `fpga_if` port binds is at its facet reset state in every case: no driver, and an input for E5; it is written as a member with no `as` or covered by `unused <fpga>: analog;` (7.3). An `fpga_if` port of direction `out` or `inout` bound to a ball that is a member of a `rail` or `ground` is `C50301 driver_contention` (7.5 E3; decision N14-C72). A field of `width` w > 1 is the w ports `fpga_if.<field>[0]` .. `fpga_if.<field>[w-1]`, each bound as above; `pin_map` keys them the same way. A port that is a member of no net is an unconnected pin of the interface under E1 (`C50101 unconnected_pin`, 7.5). The FPGA side of `pin_map`, the generated pin constraints (chapter 6, 6.10) and E11 read these bindings, and a routing pin swap (7.20, Layout edits in v0) edits the ball member of one net line. The direction is the `dir` field of `Interface@1`; a board line never states it (decision N14-L900). The CU-B2 row-2 predicate (7.3; CANON K37) reads the same binding: an MCU pin on the net bound to the `fpga_if` port that galena's `Interface@1` marks `role: heartbeat`. Rationale: a net member is the one binding form cuprite already has, so no second pin-assignment surface exists. `board.pins(mcu:, fpga:)` (chapter 1, 1.3) is the derivation of `pin_map` from these nets, not a binding form.

## A USB-C sink

A USB 2.0 device powered from a Type-C receptacle, with the facets of [7.3b](7_3b_facet_files.md#a-first-mcu-and-a-usb-c-receptacle) (`ldo_3v3_150ma`, `mcu_qfn32_min`, `usbc_16p_receptacle`). A sink advertises itself with one pull-down `Rd` on each CC pin, 5.1 kohm +/- 10% to ground (USB Type-C specification, table 4-24); the source reads it and offers default USB power. The fragment shows the USB side only: the MCU's other pins, its SWD header and its decoupling are omitted.

```cuprite
connector j_usb: usbc_16p_receptacle { side: .top }
port usb: Usb.C.sink on j_usb {                           // no pins { }: the facet's default Usb.C.sink role map binds the positions
    v_oc: 4.75Vdc..=5.25Vdc source "USB 2.0 default power at the receptacle",
    i: 0mA..=500mA source "USB 2.0 default current; no PD contract",
    z_src: 0ohm..=0.4ohm source "authored: host and cable",
    esd: { contact: 8kV, air: none } source "IEC 61000-4-2 level 4, the test plan",
}
part r_cc1: generic.resistor { r: 5.1kohm +/- 1%, size: 0402 }   // Rd on CC1; one per CC pin, never shared (C53101)
part r_cc2: generic.resistor { r: 5.1kohm +/- 1%, size: 0402 }
part d_esd: esd_array_4ch;                                // illustrative: four data clamps (io1..io4) to gnd and a vbus clamp
part u1: ldo_3v3_150ma;
part u2: mcu_qfn32_min;
power_mode run { u1: on, u2: run }                        // each part with several power states is mapped in every mode

rail vbus from usb.vbus { u1.in, u1.en, d_esd.vbus }      // en on the input rail: the LDO is on whenever VBUS is
rail v3v3 from u1.out { u2.vdd, u2.vdda }
ref gnd: ground { usb.gnd, usb.shield, u1.gnd, u2.vss, u2.ep, r_cc1.p2, r_cc2.p2, d_esd.gnd }
net cc1: analog { usb.cc1, r_cc1.p1, d_esd.io3 }
net cc2: analog { usb.cc2, r_cc2.p1, d_esd.io4 }
net usb_dp: analog { usb.dp, u2.pa12 as usb.dp, d_esd.io1 }
net usb_dn: analog { usb.dn, u2.pa11 as usb.dm, d_esd.io2 }
unused { usb.sbu1, usb.sbu2, u1.nc }: nc;                 // SBU unused by USB 2.0; the LDO's nc pin
testpoint tp_vbus: Probe { net: vbus, class: .pad, side: .bottom }
testpoint tp_3v3: Probe { net: v3v3, class: .pad, side: .bottom }
testpoint tp_gnd: Probe { net: gnd, class: .pad, side: .bottom }
```

What the rules read here: E4 takes `usb.vbus` as the one source of `vbus`; 7.11 charges `vbus` with the LDO's input current (`v3v3` load plus `i_q`, decision N14-C90) against the port's `i`; `C53101 usbc_cc_shared` refuses one resistor on both CC nets; E5 reads every pin on `vbus` at `v_oc.hi` and each clamp's stand-off against it (decision N14-C88); the `dp` and `dn` roles each bind the two positions A6/B6 and A7/B7 that the board joins (7.3b). Omitting `u1` from `power_mode run` leaves its state `unproved: missing_fact u1.state(run)` (7.3a). The regulator's output capacitor is checked against the facet's `c_out` / `esr` window (7.10): a `generic.capacitor` that states neither a bias curve nor `esr` leaves that check `unproved: missing_fact <c>.esr` and `<c>.bias_curve`; a spec bound closes the ESR half (`generic.capacitor { c: 4.7uF +/- 10%, dielectric: .x7r, esr: <= 50mohm, v: 0V..=10V, size: 0805 } source ".."`, the `v` bound read by E5 too), and the capacitance half closes when a picked facet (`lithos derive`, 7.12) brings its bias curve; until then the board checks with that row `unproved` and grades `sketch`.

**A link between two programmable parts of one board (decision N14-C135).** An MCU beside an FPGA, an application processor beside a radio or a supervisor MCU: in v0 the link is its nets, each program binds its own part's pins through their `af` rows, and no form states that the two ends speak one proto. The v0.5 `bus` form ([7.21](7_21_v0_cut_and_tiers.md)) is that statement: `bus ipc: Spi { controller: u1.spi1(..), target: u2.spis0(..) };` binds both faces to one proto, cuprite checks the role pairing, and `board_netlist.buses.ipc` exports `{ proto, faces: { controller: u1, target: u2 } }`, which each part's program reads for its face. One program per programmable part; a part that runs no quartzite program (a Linux-class processor) has no reader, and shared-memory links between cores of one part are outside cuprite.

**Project proto names and visibility (decision N14-C94).** A face name of a project `proto` is a NAME: a word cuprite reserves as an item head or clause (`source`) is `R10102 reserved_word_as_name`. A project `proto` is visible in every file of the workspace through `use`, like any other item.
