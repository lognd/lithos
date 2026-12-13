# 7.6 Interface protos

Up: [cuprite](README.md) | Prev: [7.5 ERC obligations](7_5_erc_obligations.md) | Next: [7.7 Reference layer](7_7_reference_layer.md)

The electrical layer of a proto states what every instance must satisfy, so an interface rule is written once in the proto and checked at every port.

| Proto rule | Check | Refusal |
|---|---|---|
| `Usb.C.sink` needs one `Rd` per CC pin | two CC pins sharing one pull-down resistor is not a sink; a CC pin wired to a part pin whose facet `pin_roles` names it `cc` (a Type-C controller or PMIC with an internal `Rd`) has its `Rd` | `C53101 usbc_cc_shared` |
| `I2c.target.addr` binds to a strap | the address is derived from the level of each address pin the facet names, held by a `strap` net or by membership of a rail or ground (7.3); a part whose facet states a fixed `addr` has that address; a target with an address pin held by neither has no address (decision N14-C67) | `C53102 addr_unstrapped` (an `unproved: missing_fact` naming the pin) |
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

A project proto is written in a `.cup` file as `proto <Name> { electrical { faces: [<face>, ..], roles: { <role>: { kind: power | ground | signal | pair | rf | shield, from: <face> | any, type: push_pull | open_drain | analog }, .. }, optional: [<role>, ..] } }` ([7.3a](7_3a_grammar.md) `proto_decl`; `type` is written for `signal` roles only; one face name declares a kind that mates with itself). `from` is written for `signal` roles and for `power` roles. On a `power` role it names the face that supplies the line: on a port of that face the role is a load member of its rail, and 7.11 adds the port's authored `i` band (and `i_pulse` to the inrush row) as for a `Power.dc.out` port; on a port of any other face it is a source role, counted by E4 and legal after a rail's `from`; a `power` role with no `from` is neither, adds nothing to the budget and prints `unbudgeted: <port>.<role> on <rail>` as a connector position does (decision N14-C83). The shipped power roles read the same way: `Power.dc` `vin` is `from: out`, `Usb` `vbus` is `from: host`, and `Usb.C.sink` `vbus` is supplied by the source face, which ships as no kind. In a one-face kind, a `signal` role may be `from: peer` (driven by the mating end), and the record key `cross: { <role>: <role>, .. }` pairs each role this end drives with the role it meets at a mate (a full-duplex link: `cross: { tx_p: rx_p, tx_n: rx_n }`, the roles of a pair of either kind, `signal` or `pair`); a mate of two such ports joins a crossed role to its partner, never to itself (7.2, `C53207 mate_role_mismatch`; decision N14-C84). The shipped kinds are this form in the std package, and this table is their content (decisions N14-C41, N14-C61). `Ac3ph`, `Stream<T>` and `Signal<T>` keep the definitions of lithos 3.6 and 7.9.

```cuprite
port can: Can.node on j_can { transient: none(because: "bench harness, illustrative"), pins { can_h: 1, can_l: 2, gnd: 3 } }
port usb: Usb.device on j_usb { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench host, illustrative"), pins { vbus: 1, dn: 2, dp: 3, gnd: 5 } }
net can_h: analog { can.can_h, u4.canh }
net can_l: analog { can.can_l, u4.canl }
net usb_dp: analog { usb.dp, u2.pa12 as usb.dp }
net usb_dn: analog { usb.dn, u2.pa11 as usb.dm }
```

A required role the board leaves unconnected is a member of `no_connect` (`no_connect { usb.vbus }`: a self-powered `Usb.device` that never senses VBUS, or whose VBUS link is not fitted); the role then sources no rail, adds no load and joins no check, while the port's authored fields stay what the mating end is checked against. A required role in no net, rail, ground or `no_connect` is `C50101 unconnected_pin` (E1); an optional role may simply be absent (decision N14-C82).

`Signal<T>` (`.in` / `.out`, lithos 3.6) has one line, the role `sig`, driven by the `.out` face, and the optional role `gnd`. The net of `sig` takes the type its driver gives (`push_pull` or `open_drain`; `analog` for a `T` that is an analog quantity). In a parent, an instance's `Signal` port is the member `<inst>.<port>.sig` (`net din1: push_pull { u2.pa3 as gpio.out, ch_a.din.sig }`; 7.3, decision N14-C75). Decision N14-C85.

Galena's `interface` carry (`Interface@1`, role v) imports the FPGA's pin demands as ports (`use galena:top.interface as fpga_if;`): IO standards and drive strengths are galena's statements; pin and bank assignment is cuprite's. Galena's `G90102 clock_region` (a regional clock reaching logic or pins outside its region, chapter 6) names the cuprite pin assignment as the fix site: the diagnostic lists the offending pins in `pin_map` or offers galena's `buffer global`. Galena's `clock_demands` enter cuprite as placeholder parts, `generic.crystal` for a crystal and `generic.ic` for an oscillator or clock generator (a clock-source facet section is v0.5, decision Q726), never as a `Supply` (a `Supply` is a power source, 7.12).

An `fpga_if` port binds to a ball of the FPGA part by net membership: a net that lists the member `fpga_if.<port>` also lists exactly one pin of the FPGA part the interface targets (`fpga.<ball>`), and that pin is the port's ball in `pin_map` (7.17).

```cuprite
net g_ah: push_pull { fpga_if.gate_ah, fpga.c4, drv.inha }   // illustrative ball and pin names
```

Each `fpga_if` port is a member of exactly one net. A pin of an `fpga` part that no `fpga_if` port binds is at its facet reset state in every case: no driver, and an input for E5; it is written as a member with no `as` or covered by `unused <fpga>: analog;` (7.3). An `fpga_if` port of direction `out` or `inout` bound to a ball that is a member of a `rail` or `ground` is `C50301 driver_contention` (7.5 E3; decision N14-C72). A field of `width` w > 1 is the w ports `fpga_if.<field>[0]` .. `fpga_if.<field>[w-1]`, each bound as above; `pin_map` keys them the same way. A port that is a member of no net is an unconnected pin of the interface under E1 (`C50101 unconnected_pin`, 7.5). The FPGA side of `pin_map`, the generated pin constraints (chapter 6, 6.10) and E11 read these bindings, and a routing pin swap (7.20, Layout edits in v0) edits the ball member of one net line. The CU-B2 row-2 predicate (7.3; CANON K37) reads the same binding: an MCU pin on the net bound to the `fpga_if` port that galena's `Interface@1` marks `role: heartbeat`. Rationale: a net member is the one binding form cuprite already has, so no second pin-assignment surface exists. `board.pins(mcu:, fpga:)` (chapter 1, 1.3) is the derivation of `pin_map` from these nets, not a binding form.
