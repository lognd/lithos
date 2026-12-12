# 7.6 Interface protos

Up: [cuprite](README.md) | Prev: [7.5 ERC obligations](7_5_erc_obligations.md) | Next: [7.7 Reference layer](7_7_reference_layer.md)

The electrical layer of a proto states what every instance must satisfy, so an interface rule is written once in the proto and checked at every port.

| Proto rule | Check | Refusal |
|---|---|---|
| `Usb.C.sink` needs one `Rd` per CC pin | two CC pins sharing one pull-down resistor is not a sink | `C53101 usbc_cc_shared` |
| `I2c.target.addr` binds to a strap | the address is derived from the strap nets the facet names; a target whose address pins sit on no strap net has no address | `C53102 addr_unstrapped` (an `unproved: missing_fact` naming the strap) |
| port kinds on one mate or net agree | a `Power.dc.out` face meets a `Power.dc.in` face; a `Can` face meets a `Can` face | `C53103 proto_kind_mismatch` |
| levels, `v_oc`, `z_src`, `z_in` | band checks of 7.8 at every mate and every port-to-part connection | the 7.8 and 7.9 families |
| every external port of a board or system declares a transient (`surge`, `esd` or `transient: none(because: "..")`); a `todo` stub board is exempt, since its owning team's ICD carries the declaration | an external port with none cannot be checked against what the outside world may do to it | `C53104 transient_undeclared` |

The shipped `Usb.C.sink` proto fixes only the CC rule above. The VBUS band and the current the port accepts are the port's own `v_oc` and `i` fields, written by the author with `source` and checked by 7.8 against whatever the port mates with. v0 checks nothing on the D+ and D- pair beyond the 7.8 bands; differential impedance rows on a board are v0.5 (`pcb_intent`, 7.14). Rationale: the proto states no number it cannot source, and a charger's advertised current is a fact of the mating end.

Galena's `interface` carry (`Interface@1`, role v) imports the FPGA's pin demands as ports (`use galena:top.interface as fpga_if;`): IO standards and drive strengths are galena's statements; pin and bank assignment is cuprite's. Galena's `G90102 clock_region` (a regional clock reaching logic or pins outside its region, chapter 6) names the cuprite pin assignment as the fix site: the diagnostic lists the offending pins in `pin_map` or offers galena's `buffer global`. Galena's `clock_demands` enter cuprite as placeholder parts, `generic.crystal` for a crystal and `generic.ic` for an oscillator or clock generator (a clock-source facet section is v0.5, decision Q726), never as a `Supply` (a `Supply` is a power source, 7.12).

An `fpga_if` port binds to a ball of the FPGA part by net membership: a net that lists the member `fpga_if.<port>` also lists exactly one pin of the FPGA part the interface targets (`fpga.<ball>`), and that pin is the port's ball in `pin_map` (7.17).

```cuprite
net g_ah: push_pull { fpga_if.gate_ah, fpga.c4, drv.inha }   // illustrative ball and pin names
```

Each `fpga_if` port is a member of exactly one net. A field of `width` w > 1 is the w ports `fpga_if.<field>[0]` .. `fpga_if.<field>[w-1]`, each bound as above; `pin_map` keys them the same way. A port that is a member of no net is an unconnected pin of the interface under E1 (`C50101 unconnected_pin`, 7.5). The FPGA side of `pin_map`, the generated pin constraints (chapter 6, 6.10) and E11 read these bindings, and a routing pin swap (7.20, Layout edits in v0) edits the ball member of one net line. The CU-B2 row-2 predicate (7.3; CANON K37) reads the same binding: an MCU pin on the net bound to the `fpga_if` port that galena's `Interface@1` marks `role: heartbeat`. Rationale: a net member is the one binding form cuprite already has, so no second pin-assignment surface exists. `board.pins(mcu:, fpga:)` (chapter 1, 1.3) is the derivation of `pin_map` from these nets, not a binding form.
