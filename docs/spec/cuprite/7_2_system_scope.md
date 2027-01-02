# 7.2 System scope

Status: current

Up: [cuprite index](README.md) | Prev: [7.1 Thesis](7_1_thesis.md) | Next: [7.3 Board model](7_3_board_model.md)

Rows of the shared rule registry are cited `CANON Kn` ([registry](../lithos/registry/CANON.md)) and never restated here.

## Containers

Cuprite has three sibling containers. Each is a subject (`cuprite:<name>@<rev>`, CANON K1); the revision is in the header.

| Container | Contains | Exports |
|---|---|---|
| `board name rev r { }` | parts, nets, rails, grounds, modules, pattern instances (bridges), axes, power modes, sense chains, plants, the `mech { }` block, ports at the edge | `board_netlist`, `board_mech` (`BoardMech@1`, from the `mech { }` block, [7.3](7_3_board_model.md#mechanical-block-mech)), `pcb_intent`, the board's `Obligation@1` rows, the rest of [7.17](7_17_carries.md) |
| `harness name rev r { }` | `cable` parts, connector parts, `route`s, shield terminations, ports at each end | `cable_mech` (`CableMech@1`, from its cable facets), its own `board_netlist`-shaped connectivity |
| `system name rev r { }` | boards, harnesses, `mate`s, external ports, the system reference layer ([7.7](7_7_reference_layer.md)) | `system_mech` (`SystemMech@1`, from its `mate` lines), the system connectivity view |

A system is boards, harnesses, mates and external ports; nothing else. There is no function-block graph, power graph or harness graph to author beside it: the power tree, the wiring list and the signal paths are views ([7.16](7_16_views.md)) over ports and mates. Inside a board a net is shorter, readable and what layout consumes, so ports are not used between parts of one board; they appear only at edges (board, harness, system, module).

The three mechanical exports are value carries (v) whose only reader in v0 is hematite (CANON K4, K44); each is authored, with `computed_from: []`:

| Carry | Schema (CANON K44) | Source in cuprite |
|---|---|---|
| `cuprite:<board>@<rev>.board_mech` | `BoardMech@1` | the board's `mech { }` block ([7.3](7_3_board_model.md#mechanical-block-mech)); from v0.5 `pcb_extract` derives its geometric fields (`computed_from: [pcb_extract]`, posture `model_derived`) and the authored block becomes a check against them |
| `cuprite:<harness>@<rev>.cable_mech` | `CableMech@1 {od, min_bend_r, mass_per_m, length, ends: [{overmold_box}]}` | the mechanical rows of the harness's cable facets and each cable instance's `length` |
| `cuprite:<system>@<rev>.system_mech` | `SystemMech@1 {mates: {<m>: {a, b, facet_a@hash, facet_b@hash}}}` | the system's `mate` lines: each mate as its two part identities plus the hashes of the facet rows used, never copied numbers |

## Ports

Since 1.0: [1a. Ports and modules](1.0/01a_ports_and_modules.md) goes before this text.

A `port` is a proto instance with a face ([chapter 3, 3.6, Protocols](../lithos/03_syntax/3_6_shared_forms.md)). The proto noun is chapter 3's; cuprite owns only its `electrical` layer, whose complete field list (`i_pulse` included) is the table in chapter 3 (3.6, Protocols); this chapter does not keep a second list. The `std.ports` kinds (the list of chapter 3, 3.6) are the shipped protos; a kind not in it (LIN, RS-485, JTAG or SWD as a product interface, Ethernet, an RF feed, a current loop, a Type-C source or dual-role port; `Audio.speaker` is named for a later std release and is a project proto until then, decision N14-C136) is a project `proto` with an `electrical` layer ([7.6](7_6_interface_protos.md#shipped-protos)), or a `Signal<T>` port per line with its electrical `kind` (`signal`, `pair`, `rf`) written in the port body (decisions N14-C41, N14-C61); a debug, programming or bring-up header is a `connector`, not a port ([7.3](7_3_board_model.md#objects)); writing a `cycle` or `driver` layer in cuprite is `R10319 proto_layer_foreign`.

```cuprite
use lib.amass.xt60;                              // illustrative part facet; the library facet is authoritative
port j_pwr: Power.dc.in on xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=12A, inrush: 0A..=29A for 0ms..=2ms,
                                              z_in: 1.3ohm..=60ohm @ 0Hz..=1kHz,
                                              surge: { level: 40Vdc, duration: 1ms, z_src: 2ohm } source "illustrative, not ISO 7637-2",
                                              esd: { contact: 8kV, air: 15kV } source "IEC 61000-4-2 table 1, level 4" }
port usb: Usb.C.sink on lib.gct.usb4105 { v_oc: 4.75Vdc..=5.5Vdc, i: 0A..=0.5A, z_src: 0ohm..=0.4ohm source "illustrative: the author cites the charger and cable", esd: { contact: 8kV, air: none } source "illustrative: the author cites the test plan" }  // the proto refuses a shared Rd (7.6)
```

`surge` and `esd` are records, not levels: a surge is `{ level, duration, z_src }` (and `waveform:` where the source names one, `coupling:` for line-to-line or line-to-ground), an ESD posture (here the plain sense, the ESD test condition a port is rated for; not the evidence-kind posture of [chapter 1, 1.5](../lithos/01_overview/1_5_words_met_early.md)) is `{ contact, air }` with the applicable one written and the other `none`, and each carries `source`. A clamp or TVS can be sized from a level with its source impedance and duration; it cannot be sized from a bare `40Vdc` or `8kV` (contact and air levels differ, and surge sources differ widely in impedance: a 0.5 ohm automotive source can drive about 1000 A into a clamp, [B] TI SNOAA13), so the bare forms are `unproved: missing_fact` on every claim that reads them. The same record is the record of a `supply_event` on a `Power.dc.in` port, the case axis of [7.4](7_4_case_space.md) whose events come from a sourced `std.tables` pack. On a `.in` port `v_oc` is the accepted open-circuit range of the mating source, `v_in` the terminal voltage under load the board accepts (omitted, it is `v_oc`; the derived `port.v` is checked against it, [7.8](7_8_port_bands_impedance.md)), and `i` the authored continuous current the board may draw through the port (an allowance; the draw the board's parts actually add up to in a power mode is the derived, read-only `i_draw`, [7.3](7_3_board_model.md#power-modes-and-boot) and [7.8](7_8_port_bands_impedance.md)); on an `.out` or source port `v_oc` is what the source presents unloaded, with `z_src` giving the droop. On a board, an `.out` port whose `vin` role is a member of a rail takes that rail's band as `v_oc` when the field is omitted; `i` stays authored (decision N14-C69). The port is the only spelling of what the outside world may do to a board. There is no hand-written supply intent: the supply a board accepts is the port's own `v_oc`, `i`, `surge` and `z_src` fields, checked against whatever the port mates with ([chapter 3, Appendix 3.A](../lithos/03_syntax/3_a_retired_spellings.md)). `on <facet>` binds the port to a connector part; its pins are addressed by proto role (`j_pwr.vin`, `j_pwr.gnd`) and bound to connector positions by the connector facet's proto row or by `pins { vin: 1, gnd: 2 }` in the body, by family position and never by pad index. A role may bind several positions (`pins { vbus: [a4b9, b4a9], gnd: [a1b12, b1a12, shell] }`): they are one node, E6 checks the role's current against the sum of their `current` rows (report note `parallel_contacts(<n>)`), and a mate checks each. Every role the proto does not mark optional ([7.6](7_6_interface_protos.md#shipped-protos)) binds at least one position. A position no role binds stays a pin of the connector: where the port is bound `on <connector name>` it is written `<connector>.<position>` (`j1.a8`, `j4.3`) in a net, rail, ground or `unused { .. }: nc;` line, and E1 reads it like any pin; a port placed `on <facet>` has no connector name, so an unbound position there is `C50101 unconnected_pin` with the fix-it to declare the connector. A position a role binds is addressed by the role only. Several ports may bind one declared connector; their position sets are disjoint, except that roles of two ports may bind one position when both roles are members of the same rail or ground (a shared return), and E6 then reads the sum of the two ports' currents there. One port binds one connector: a bus that leaves the board at two connectors is two ports whose roles are members of the same nets. A violation is `C53115 port_pins_wrong` (decision N14-C60). A port without `on` is a pad edge (castellations, solder pads); a `mate` refuses it (`C53202 mate_family`). `none(because: "..")` (an ESD axis, or `transient: none(..)` for the whole port) states that no posture applies to that port; it relaxes no check, is not a waiver and does not count against `waivers:`, and its reason is printed in the report beside the port.

The shipped `Usb.C.sink` proto fixes the CC-pin rules of the Type-C sink face (its roles `vbus`, `gnd`, `cc1`, `cc2` and the optional `dp`, `dn`, `sbu1`, `sbu2`, `shield`, and the refusal of a shared Rd, [7.6](7_6_interface_protos.md)) and nothing electrical beyond them: the author writes `v_oc`, `i` and `z_src` with `source`, as on any power port, and a USB-powered board names its one rail `rail .. from usb.vbus` ([7.3](7_3_board_model.md#objects)). A charger at the mating end is written as a `Power.dc.out` port in a minimal `system`; v0 checks on the `dp`/`dn` pair only what the port bands and ERC check on any signal pair (ESD posture, logic levels), and its differential-impedance and skew rows are the `pcb_intent` impedance rows of v0.5 ([7.14](7_14_pcb_intent_layout.md)).

A `slot` is a named bundle of ports with one mate (a backplane slot, a mezzanine): `slot s1 { j_pwr, j_can, j_id }`. It is not a container and holds no parts; `mate main.s1 <-> bp.slot3;` mates the bundle. Its ports may sit on one connector or on several (a compute module on two board-to-board connectors is one part of the product and two connectors of the board): the slot is then one insertion, one point of the `mating` axis for all of its ports (`mated`, `absent`, `staged` together; the staged order runs over the positions of every connector of the slot), each connector pair is checked by its own family and mate table, and `system_mech` lists each pair under the one mate label (decision N14-C141). The two slots of a mate list their ports in corresponding order.

Rails a module does not regulate (decision N14-C142). A module, a system-on-module or a card whose supply pins are fed from the mating board declares each such rail as a `Power.dc.in` port role with its `v_oc` band, the whole range of voltages the module accepts there, and `rail vcco34 from som.vcco34.vin { fpga.vcco_34 }` as for any input. This holds in particular for an FPGA bank supply (VCCIO, VCCO) the carrier sets: the IO-standard half of E11 ([7.5](7_5_erc_obligations.md)) and the galena kits read the bank rail's solved band, so on the module alone every `io_standard` is checked over the whole declared range (a standard legal over part of it is refuted, naming the sub-range that fails), and in a `system` that mates the port the same row is evaluated at the mated source's band, which is where a carrier's choice of 1.8 V or 3.3 V narrows it. A `vccio` pin on a rail whose source port states no `v_oc` leaves the row `unproved: missing_fact <port>.v_oc`; `board_netlist.io_banks.<bank>.vccio` exports the band, and galena refuses a bank whose band it cannot read (galena 6.15). A module that supports several bank voltages as named options writes them as an `axis .. on <connector>` and the port band per seating is the mated board's.

A function split across a mate. A converter whose power stage is on this board and whose controller is on the mated part (a display panel that drives the gate of a boost FET here and reads its sense resistor) is written with the controller as a part of `placement: .off_board` whose pins are members of the nets its connector positions join; the rail it regulates is sourced by the switch-node rule of [7.3](7_3_board_model.md#objects) (decision N14-C138), and in a `system` the mate checks the positions as for any connector. What the far side's loop does to the rail beyond the off-board part's facet envelope is not modelled.

## Connector family facets and the mate table

A connector facet is a part facet with a family section. Pin correspondence across a mate is read from it, never typed.

| Field | Content |
|---|---|
| `family` | the mating family identity (`molex.microfit3`), shared by plug and receptacle facets |
| `genders` | the genders the facet offers: `[plug]`, `[receptacle]`, `[hermaphroditic]`, or `[plug, receptacle]` for a family facet with both variants |
| `keying` | the key code set that physically admits a mate |
| `pin_one` | the family's pin 1 rule, from which every position number is defined |
| `positions` | each position as `family.role` (`microfit3.1`, `microfit3.shell`), with contact current, voltage rating, mating order (`first`, `normal`, `last`) and the face direction of the role the position carries (`source`, `sink` or `bidir`) |
| `mate_table` | for every admitted counterpart facet, the position-to-position map (`1 <-> 1` for a straight family, the mirror rule for a hermaphroditic one) |
| `mated_height` | the stack height of a mated pair, read by hematite for mezzanines |
| `mechanical` | cycles, retention, the mating-face datum `mate_datum` (read by hematite, [hematite](../hematite/README.md)), which names the face that the header field `mate_frame` locates in footprint coordinates ([7.3b](7_3b_facet_files.md#header); a connector facet with one and not the other is `unproved: missing_fact <facet>.mate_frame` at the layout comparison), the access box a mating plug and hand need (a box on that datum), and the poses exported as datums through `board_mech` (`BoardMech@1.connectors`, [7.3](7_3_board_model.md#mechanical-block-mech)) |

`mate a.j1 <-> b.p3;` is the one connector-to-connector edge ([chapter 3, 3.6, Mates and datums](../lithos/03_syntax/3_6_shared_forms.md)). It is legal only in a `system`; a label (`mate m1: a.j1 <-> b.p3;`) names it for `system_mech.mates.m1`. Where the board declares what may be seated at a connector (`axis card: [none, ram, av_out] on j_exp;`, [7.4](7_4_case_space.md#state-axes)), the mate states the seating with `mate main.j_exp <-> ram_card.p1 case main.card.ram;`, and the system evaluates that board at that point only. The checker derives the pin map from the two facets' `mate_table`, then checks the proto faces against each other position by position. A mate is refused when the genders do not complement (`C53201 mate_gender`), the families differ (`C53202 mate_family`), the keys do not admit (`C53203 mate_keying`), three-phase sequences disagree (`C53204 phase_sequence`), a pair's skew exceeds its proto budget (`C53205 length_skew`), the characteristic impedance bands on either side do not overlap (`C53206 z_mismatch`), or a mated position joins two different roles or two faces of the same direction (a board's `vbus` meeting a harness's `gnd` through `1 <-> 1`, or two `source` faces; in a one-face kind with a `cross` record a position must join a crossed role to its partner, and one joining a crossed role to the same role is two faces of one direction, 7.6, decision N14-C84) (`C53207 mate_role_mismatch`, naming the position and both roles; a position whose facet states no face direction is `unproved: missing_fact <facet>.positions.<p>.direction`). Joining two ports of different proto kinds is `C53103 proto_kind_mismatch`. An off-board connector is checked against its mating side only where a `system` mates it: a board-only project with no `system` file gets no mate check, so a pinout change goes unseen until a system is written; a board that hands off a connector carries a minimal `system` with the harness or mating board.

## Cables and harnesses

A `cable` part facet lists conductors whose kind is one of four:

| Conductor kind | Facts |
|---|---|
| `wire` | gauge, `r` per length as a band over temperature, insulation rating, color |
| `pair(z_diff)` | two conductors, `z_diff: Band<Z>` over a frequency support, skew per length, twist |
| `coax(z0)` | center and screen, `z0: Band<Z>`, loss per length over frequency |
| `shield(coverage)` | braid or foil, coverage fraction, transfer impedance band |

A cable also carries mechanical rows exported as `cable_mech` (`CableMech@1`: outside diameter `od`, minimum bend radius `min_bend_r`, `mass_per_m`, the `length` band of each instance and the overmold box of each end, `ends: [{overmold_box}]`; [Containers](#containers), [7.17](7_17_carries.md)). Cuprite owns what a cable is; hematite owns where it goes (routes, clamps, bend proofs).

```cuprite
use lib.generic.cable_2c_12awg as pwr_cable;            // two 12 AWG (American Wire Gauge) conductors, red and black; illustrative, the facet is authoritative
use lib.amass.xt60;

harness power_harness rev a {
    cable c1: pwr_cable { length: 1.2m +/- 5cm }
    port p1: Power.dc.in on xt60.receptacle(2);
    port p2: Power.dc.out on xt60.plug(2);
    route c1.red: p1.vin -> p2.vin;                        // roles, never pad indexes; not hematite's geometric route
    route c1.black: p1.gnd -> p2.gnd;
}
```

A signal harness uses instrument cable and terminates its shields explicitly. Each pair carries one signal and its own return, so no conductor is spare; the shield of each pair is tied at the source end only, to the family's `shield` position (a role the `pins { }` map binds to position 3), and left open at the far end. A harness port's face complements the board port it mates: `p1` is the `I2c.target` face that a controller board's `I2c.controller` port meets, `p2` the `I2c.controller` face that a target board meets, and the connector genders complement likewise. `I2c.controller` and `I2c.target` are `std.ports` kinds ([chapter 3, 3.6](../lithos/03_syntax/3_6_shared_forms.md)); an unrouted conductor would still be declared with `spare c1.pairN;`.

```cuprite
use lib.belden.b8723;                          // two shielded pairs plus drain (a bare wire touching the shield)
use lib.molex.microfit3 as microfit;

harness sense_harness rev a {
    cable c1: b8723 { length: 0.8m +/- 5cm }
    port p1: I2c.target on microfit.receptacle(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }      // faces the controller board's I2c.controller port
    port p2: I2c.controller on microfit.plug(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }         // faces the target board's I2c.target port
    route c1.pair1.a: p1.sda -> p2.sda;                    // each signal travels with its own return in one pair
    route c1.pair1.b: p1.gnd -> p2.gnd;
    route c1.pair2.a: p1.scl -> p2.scl;
    route c1.pair2.b: p1.gnd -> p2.gnd;
    terminate c1.pair1.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis; low-frequency loop avoidance");
    terminate c1.pair2.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis; low-frequency loop avoidance");
}
```

`route` joins cable conductors to port roles (a wire of the harness, not PCB trace routing, which is not planned, [7.21](7_21_v0_cut_and_tiers.md), and not hematite's geometric `route`, [hematite](../hematite/README.md)); a role may also be a family position (`p1.1`), which is a role the family defines, never a pad index. The harness derives the far port's bands from the near one: `p2.v_oc` is `p1.v_oc`, `p2.z_src` is `p1.z_src` plus the series conductor bands of the route, so a voltage-drop claim at the far board reads the cable without restating it.

## Systems

```cuprite
use cuprite:main_board@b as main_board;
use cuprite:motor_board@a as motor_board;
use cuprite:power_harness@a as power_harness;

use lib.amass.xt60;                              // genders here are illustrative: a real pack puts the receptacle on the live source side

system rover rev a {
    // 6S Li-ion pack: 18.0 V empty to 25.2 V full, inside both boards' 18..30 V bands
    port pack: Power.dc.out on xt60.plug(2) { v_oc: 18Vdc..=25.2Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=20A,
                                              i_pulse: 0A..=40A for 10ms,
                                              surge: { level: 40Vdc, duration: 1ms, z_src: 2ohm } source "illustrative, not ISO 7637-2",
                                              esd: { contact: 8kV, air: 15kV } source "IEC 61000-4-2 table 1, level 4" }
    board main: main_board;
    board motor: motor_board;
    harness h1: power_harness;
    harness h2: power_harness;

    mate m1: pack <-> h1.p1;
    mate m2: h1.p2 <-> main.j_pwr;
    mate m3: main.j_mot <-> h2.p1;
    mate m4: h2.p2 <-> motor.j_in;

    ref chassis: chassis;
    bond main.gnd -> chassis at main.mh1;
    bond motor.gnd -> chassis at motor.mh1;
    assume(reference_loop, because: "gnd returns through the h2 black conductor and both boards bond at mh1; loop area < 40cm2", expires: "2027-06-30");

    // steady state: pack floor 18.0 V, less 12 A x 120 mohm (1.44 V), less 12 AWG at 6.1 mohm/m hot over the worst-case loop
    // per harness (the length band 1.2 m +/- 5 cm gives 2 x 1.25 m = 2.5 m, 15.25 mohm; 12 A x 15.25 mohm on h1 = 0.18 V,
    // 8 A x 15.25 mohm on h2 = 0.12 V) -> 16.25 V (rounded down), above 16 V. The hand sum stops there; the compiler's z_src chain also
    // carries the four mates' contact-resistance rows (facets), the main board's fuse and its j_pwr-to-j_mot copper
    // (board_netlist), so the 0.25 V shown is the margin before those terms and the claim may still refute
    require motor_supply: motor.j_in.v.during(steady).wc.lo >= 16Vdc;
    // inrush segment: 29 A x 120 mohm (3.48 V) + 29 A x 15.25 mohm (0.44 V) + 25 A x 15.25 mohm (0.38 V) -> 13.69 V (rounded down), above the
    // driver's 12 V undervoltage lockout (motor_board facet)
    require motor_inrush: motor.j_in.v.during(inrush).wc.lo >= 12Vdc;
}
```

The motor current reaches the motor board only through `main.j_mot`, so `main.j_pwr` is declared for the sum: `i: 0A..=12A` (the motor's 8A plus the main board's own load of 4A) with a 29A inrush band over 2ms (the motor board's 25A plus the 4A), which the pack's `i_pulse` rating of 40A for 10ms covers. The fuse for that branch is owned by the main board, on the `j_mot` side (an `xt60.plug(2)`, so that the receptacle end of `h2` mates it; `h1` and `h2` are two instances of one harness). A `board` or `harness` subject may be instanced any number of times in one system (`board cell_a: tile; board cell_b: tile;`: n tiles of one PCB, the two halves of a reversible board): each line is an instance with its own name, mates, mating state and axis points, all reading the one carry of the subject; an obligation of the board is proved once, and a system claim names the instance (`cell_b.j_in.v`). Instances are written one per line; there is no count form (decision N14-C137). The mate check of [7.8](7_8_port_bands_impedance.md) compares each `.out` band with the `.in` band across the mate (m2: 18..25.2V inside 18..30V); the `motor_supply` claim exercises the cable drop (`C53403 voltage_drop`) and the ampacity check (`C53402 ampacity`) reads the 12 AWG conductor rows against the 12A and the 29A inrush. `during(steady)` and `during(inrush)` select a time segment of the load current band ([7.8](7_8_port_bands_impedance.md)); a bare `.v` reads the steady segment.

`system_mech` (`SystemMech@1`, CANON K44) carries each mate as the two part identities plus the hashes of the facet rows used, never copied numbers. Hematite binds a system mate as a `Connector` mate (`mate motor_in = sys.mates.m4 as Connector { paths: [stack] }`, [hematite](../hematite/README.md)). A hematite `Connector` mate that names no system mate is hematite's `H52006 mate_not_in_system`; when the workspace holds a hematite product, a system mate that no hematite assembly binds grades `unproved: mechanical` here and blocks release; when it holds none, the mate rows are not due and the release record prints `geometry: none` ([7.20a](7_20a_manufacturing_handoff.md)). Receptacle-to-cutout fits are hematite's alone; a mezzanine slot's (`mate mezz1: main.s1 <-> mezz_board.j1`) mated height comes from the connector facet, its standoff height from hematite.

A multi-board product releases as one record: when the workspace holds a cuprite `system`, the release record's `board` field names that `system` subject, and every member board and harness revision is bound through the system's `use` lines, whose carry hashes enter the release request and the lock ([chapter 10, 10.1, Release record](../lithos/10_tools/10_1_lithos_cli.md)); with no cuprite `system` the field names the one board. The record's `system` field is the fluorite system and never a cuprite `system`.

## Stub boards

A board known only by its interface (an ICD (interface control document), a supplier's module, a board another team owns) is a board with ports and a `todo;` body. Claims over its declared ports grade `contract` ([chapter 4, 4.6](../lithos/04_regolith/4_6_obligation_spine.md)), the same grade galena gives an `impl todo;` body; the system checks every mate against the stub's port bands, and a release admits them only for stubs named in `policy { admit_contract: [..] }` (lithos 4.6). A `todo` stub is exempt from the transient declaration of its ports (`C53104 transient_undeclared`, [7.6](7_6_interface_protos.md)).

```cuprite
use lib.amass.xt60;

board motor_board rev a {
    port j_in: Power.dc.in on xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=8A,
                                                 inrush: 0A..=25A for 0ms..=2ms,
                                                 surge: { level: 40Vdc, duration: 1ms, z_src: 2ohm } source "illustrative, not ISO 7637-2",
                                                 esd: { contact: 8kV, air: 15kV } source "IEC 61000-4-2 table 1, level 4" }
    todo;
}
```

**A stub for firmware (v0; decision N14-C148, quartzite N14-Q218).** A program needs a board, and a bootloader or a first blink should not need a finished one. A `todo;` board MAY hold, beside its ports, the entries a program reads: the programmable part, its `boot` record, `identity`, `axis` lines, and the nets the program takes.

```cuprite
use lib.st.stm32g474ceu6 as mcu;

board loader_stub rev a {
    part u1: mcu;
    boot u1 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u1.nrst }
    net led: push_pull { u1.pa5 as gpio.out }      // only the nets the program names
    layout: none source "stub";
    todo;
}
```

- It exports `board_netlist` with what is written and nothing else; every fact in it has leaf class `contract`, so every quartzite row that reads it grades `contract` and a release admits it only through `policy { admit_contract: [..] }` (lithos 4.6), as for any stub. A fact the program reads and the stub lacks is the reading row's ordinary `unproved: missing_fact`.
- Checks that need only the facet run: `C52201 pin_function_missing`, `C52202 pin_function_taken`, `C53117 boot_incomplete`. No ERC row, no rail solve and no case enumeration runs (`not run: stub` in the report); a `todo;` board is never a release board for its own rows.
- A bootloader and its application are two programs over one board (stub or full): the image split is the facet's `boot_protect` and the program's own regions (quartzite s16), and the jump is quartzite's `exit to(..)` (qz 16.2). The stub adds no form for either.

A quartzite program reads one board carry (`use cuprite:<board>@<rev>.board_netlist as board;`, [quartzite, qz s16](../quartzite/README.md)). A part on a module mated to that board in a `system` (a bought sensor breakout, a stub board as above) is not reachable from firmware in v0 or v0.5: a team prototyping on a dev board with breakouts authors them as one cuprite board holding every module's parts it drives. A system-level firmware read through the mate tables is v1. A product whose boards and off-board units are drawn on one sheet (an SDR, an LNA module, a battery and an antenna beside the PCB's own parts) is a `system` of the board and one stub board per bought unit; an off-board unit that is one part with no interface of its own worth a board (a motor, a fan, a cell) is a `placement: .off_board` part of the board instead ([7.3b](7_3b_facet_files.md#header)).

Up: [cuprite index](README.md) | Prev: [7.1 Thesis](7_1_thesis.md) | Next: [7.3 Board model](7_3_board_model.md)
