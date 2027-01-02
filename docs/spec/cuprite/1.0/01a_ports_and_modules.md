# 1a. Ports and modules

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A port is the place where a supply or a bus enters or leaves. A module is a piece of a board that is drawn once and placed as often as it is needed; it meets the rest of the board at its ports and nowhere else. This page has the kinds of ports and their lines, and the rules that keep a wire the same wire on both sides of a module.

## 1a.1 What you write and what you read

```cuprite
module channel(r_sense: Resistance) {
    port vin: Power.dc.in { v_oc: 11Vdc..=13Vdc, i: 0A..=1A }
    port vout: Power.dc.out { i: 0A..=1A }
    part rs: generic.resistor { r: r_sense, size: 1206 }
    ref g: ground { vin.gnd, vout.gnd }
    rail vin_r from vin.vin { rs.p1 }
    rail vout_r from rs.p2 { vout.vin }
}

board supply rev a {
    port j1: Power.dc.in on lib.generic.hdr_2p { v_oc: 11Vdc..=13Vdc, i: 0A..=2A, pins { vin: 1, gnd: 2 } }
    inst a = channel(r_sense: 50mohm +/- 1%);
    ref gnd: ground { j1.gnd, a.vin.gnd, a.vout.gnd }
    rail v12 from j1.vin { a.vin.vin }
    rail out from a.vout.vin { c1.p1 }
}
```

The commonest mistake is a line of a port that nobody has thought of:

```text
C50101 unconnected_pin: `a.vout.gnd` stands in no net
  = fix: put it into a net, or write `unused { a.vout.gnd }: nc;`
```

## 1a.2 The kinds of ports

`port <name>: <kind> ..` has one line for each role of its kind. A role in brackets may be left out.

| Kind | Roles | |
|---|---|---|
| `Power.dc.in`, `Power.dc.out` | `vin gnd` | `.in` brings a supply to this board or module, `.out` takes one away |
| `Signal.in`, `Signal.out` | `sig [gnd]` | one signal |
| `Uart.dte`, `Uart.dce` | `txd rxd gnd [rts cts]` | named as the side `.dte` sees them |
| `I2c.controller`, `I2c.target` | `sda scl gnd` | |
| `Spi.controller`, `Spi.target` | `sck mosi miso cs gnd` | |
| `Can.node` | `can_h can_l [gnd]` | |
| `Usb.device`, `Usb.host` | `vbus gnd dp dn` | |
| `Usb.C.sink` | `vbus gnd cc1 cc2 [dp dn]` | 6.8 |
| `Motor.bldc.drive` | `u v w` | 6.2 |
| `OneShot.out` | `fire rtn` | 6.9 |

- A member of a net is one role, `j1.vin`. Every role that is not in brackets stands in a net or in `unused { .. }: nc;`, else it is `C50101 unconnected_pin`.
- **At the edge of the board** a port is `on` a connector, and `pins { vin: 1, gnd: 2 }` gives each role its positions, several as a list: `vin: [1, 3]`. A role without a position, a position for two roles, one that the connector does not have, or one that also stands in a net by itself is `C53115 port_pins_wrong`.
- A port `on` a connector inside a module is at the edge of the board too. It is no port of the module, and nobody reaches it from outside.

## 1a.3 Placing a module

- `inst a = channel(r_sense: 50mohm +/- 1%);` gives every parameter once. One that is missing, unknown or there twice is `C53108 module_param_missing`.
- Outside, a member names a role of a port, `a.vin.vin`. Reaching for a part, `a.rs.p1`, is `C53135 reach_into_block`. What has to be reached is made a port.
- No module holds itself, also not through others: `C53131 module_recursive`.
- Lines about the whole board stand on the board: `boundary`, `derating`, `layout`, `power_mode`, `identity`, `mech`, `refdes` and `plant` in a module are `C53137 board_only_entry_in_module`.
- A module and the boards that use it stand in one file.

## 1a.4 A wire with two sides

A role is one wire. What holds it outside and what holds it inside is one net. Each rule is judged once for a module, however often it is placed.

- **Both sides say where it goes:** a net, or `unused { .. }: nc;`. A role in brackets may be left out on both sides, not on one: `C50101`.
- **A module joins nothing in secret.** Roles that one net holds inside stand in one net outside, or are left open there; else it is `C53133 nets_joined_by_block`. The board may join two roles that are apart inside, for then it says so itself.
- **One kind.** Both sides write the same kind, else it is `C53136 net_kind_conflict`, or the inner side writes `net d: inherited { .. }` and takes what the outer one says. That is how a module lets a transistor switch its ground. An `inherited` that no net outside answers, as on the board itself, is `C53138 net_type_missing`.
- **One source.** Behind `from` may stand a role of an instance, then the source lies inside it, or one of the module's own port, then it lies outside. In the end each supply has one source or one list of cathodes, else it is `C50401 supply_back_fed` (5.8).
- **What asks may stand on either side.** `safe(off: low)` holds for the whole net; two that differ are `C53140 net_clauses_differ`.
- **What excuses stands outside.** `leak_allowed` and `assumed(..)` at a net that leaves its module are `C53139 board_only_clause_in_module`.
- `as`, `pull(..)` and `active_low` speak of a pin. Behind a role they are `C53141 suffix_on_port_role`.
- **A role that is left open outside leaves its pin open.** A net inside that then has one pin is as if this pin stood in `unused`. A supply pin is then `C50402 supply_pin_unfed`; a ground pin, a gate or an enable may not be left open either, `C50101`. With more pins the net stays, and the rules of page 4 look at it.

## 1a.5 The flat board

Everything else is judged, exported and told to a program on the *flat board*: each instance is replaced by what its module holds, its parts named `a.rs`. A net has the name that its outermost side gives it; one that stays inside is `a.sense`. The voltages and currents that a port of a module states are compared with nothing: the parts behind it are.

## 1a.6 What this rests on

- `ref/nets.py` is the reference for this page and for what 1.3 and 1.4 say about pins and nets. It reads a board file and gives the nets of the flat board, or what is wrong. `ref/nets.txt` has 536 boards with their answers.
- `ref/nets_attack.py` has no rule for a module. It draws the whole board as one graph, every pin and every role a point and every net a few wires, and looks at what is joined. It gave the same answers for 115,000 random boards of up to three modules inside each other, and with each of 33 wrong versions it differed.
- On 72 boards of the repository that were written for these codes before the reference was, it gives the code that was expected, or none where none was. Of these codes the compiler lacks `C53115` today.
- Why each module can be judged alone: if no module joins two of the nets around it, the same holds one step further out, so what stands apart in a text is apart on the board.

Not claimed: that two connectors which are plugged together fit; that a module works on every board, for its numbers are judged anew at each place.
