# Ticket ~5E5KJS4: board-study re-check findings 1-9 -- proposed rows for DECISIONS and CODES

Status: current

Source: the nine "new findings" of the correction pass in [board_study/SUMMARY.md](../../../board_study/SUMMARY.md#correction-pass-against-n14-c60c76-2026-12-12-ticket-zapjjdt).
Edits are on branch `ticket/5E5KJS4` in `docs/spec/cuprite/` (7.2, 7.3, 7.3a, 7.3b, 7.5, 7.6, 7.10, 7.11, 7.18, 7.22, CARDS),
the fixture file `conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp` (5 facets) and 9 new cases under `conformance/cuprite/`.
DECISIONS.md and CODES.md were not edited; the ids N14-C77..C85 are provisional (the next free after N14-C76 on main at
d=2026-12-12) and are cited by those ids in the spec text and the 7.22 index. No compiler exists; no case was run.

## Finding to decision

| # | finding (SUMMARY) | boards | decision | case |
|---|---|---|---|---|
| 1 | switch node holding a catch diode | vesc6, rc_helicopter | N14-C77 | `C50401_rail_source__catch_diode` |
| 2 | dual common-cathode diode-OR | bldc_driver | N14-C79 | `C50401_rail_source__dual_diode_or` |
| 3 | resistor-array elements split nets | cynthion | N14-C78 | `C50303_net_type_mismatch__resistor_array` |
| 4 | level-shifter FET typed by the MCU drive | coffeecaller | N14-C80 | `C50303_net_type_mismatch__level_shifter` |
| 5 | peripheral input with a program pull | lin_to_can_gateway | N14-C81 | `C50302_pull_path_count__peripheral_pull` |
| 6 | `Usb.device` that never reads VBUS | vesc6 | N14-C82 | `C50101_unconnected_pin__port_role` |
| 7 | project-proto power role loads nothing | dc_ups | N14-C83 | `C50601_current_rating__project_power_role` |
| 8 | one-face proto cannot cross tx/rx | moteus | N14-C84 | `C53207_mate_role_mismatch__crossed_roles` |
| 9 | `Signal` port line has no role name | stm32_plc | N14-C85 | `C50101_unconnected_pin__module_signal_role` |

## Decision rows (append after N14-C76)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-c77"></a>N14-C77 | A converter switch node (N14-C64) may also hold the cathode of a `diode` part or element whose anode is on a ground (an asynchronous converter's catch diode); the diode is in no inline solve and E6 reads its `i_f` rating against the regulator's `i_max`. A single `from` entry that is none of the 7.3 sources is `C50401 rail_source` note `from_not_source`. | vesc6 and rc_helicopter bucks kept a `Supply` placeholder; an illegal `from` entry had no stated refusal | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md) |
| <a id="n14-c78"></a>N14-C78 | A `resistor`, `capacitor`, `diode`, `led` or `tvs` facet with more than two pins lists `elements: [(<pin>, <pin>), ..]`; each element is a two-terminal part of the class for the series path, rail sources, the diode-OR, E4, 7.10 and E6; value rows over role pins hold per element; `generic.resistor { elements: n }` has pins `p1..p<2n>`, element `i` joining `p<i>` and `p<2n+1-i>`; such a part is not two-terminal for a `series` line. | 0 ohm and 22 ohm arrays split ULPI nets (cynthion) | [cuprite 7.3b](../../spec/cuprite/7_3b_facet_files.md#multi-element-parts), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#quantities-and-tolerance), [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md) |
| <a id="n14-c79"></a>N14-C79 | A diode-OR entry may be the common cathode of several elements; it feeds the rail once per element whose anode is on a rail, so `from [d1.k]` is a diode-OR with two feeding paths, and `from d1.k` over such a part is a count mismatch at E4. Amends N14-C65 (the list takes one entry). | BAT54C-style ORs have one cathode pin (bldc_driver) | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md), [cuprite 7.5](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c80"></a>N14-C80 | A series-path FET whose gate is a member of a rail or ground passes only the low level: the near driver counts as `open_drain` across it, the far net needs its own pull, and E8 reads the far `voh` from that pull's rail and `vol` as the near `vol_max` plus the channel drop. Amends N14-C62. | E8 read the MCU's high level on a 5 V line pulled up behind a 2N7002 (coffeecaller) | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5 E8](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c81"></a>N14-C81 | A member bound to an input-capable `af` row may take `pull(up)` / `pull(down)` (`u2.pa10 as usart1.rx pull(up)`), counted and configured as `gpio.in_pu` / `gpio.in_pd` (which are `gpio.in pull(..)`); on `gpio.out`, `gpio.od` or `analog` it is `C52201 af_illegal`. Amends N14-C70. | a UART RX behind an open-drain transceiver had no pull form (lin_to_can_gateway) | [cuprite 7.3 af](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |
| <a id="n14-c82"></a>N14-C82 | A required role of a board port the board leaves unconnected is a member of `no_connect`; it then sources and loads nothing and joins no check. A required role (board port or module instance port) in no net, rail, ground or `no_connect` is `C50101 unconnected_pin`. | a self-powered `Usb.device` with VBUS not fitted had no form (vesc6) | [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md), [cuprite 7.5 E1](../../spec/cuprite/7_5_erc_obligations.md), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |
| <a id="n14-c83"></a>N14-C83 | A project proto's `power` role takes `from: <face>`, the face that supplies it: on a port of that face the role is a load member (7.11 adds the port's `i` and `i_pulse`), on another face a source role (E4, legal after `from`); without `from` it is neither and prints `unbudgeted: <port>.<role> on <rail>`. The shipped roles read the same way (`Power.dc` `vin` from `out`, `Usb` `vbus` from `host`). Amends N14-C69. | a Type-C source port loaded nothing (dc_ups) | [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md), [cuprite 7.11](../../spec/cuprite/7_11_power_budget_by_mode.md), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#objects), [cuprite 7.5 E4](../../spec/cuprite/7_5_erc_obligations.md) |
| <a id="n14-c84"></a>N14-C84 | A one-face kind may write `from: peer` on a `signal` role and the record key `cross: { <role>: <role>, .. }`; a mate of two such ports joins each crossed role to its partner; one joining a crossed role to the same role is `C53207 mate_role_mismatch` (two faces of one direction). | RS-422 full duplex could not mate as a one-face proto (moteus) | [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md), [cuprite 7.2](../../spec/cuprite/7_2_system_scope.md#connector-family-facets-and-the-mate-table), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |
| <a id="n14-c85"></a>N14-C85 | `Signal<T>` has the role `sig` (driven by `.out`; net type from its driver, `analog` for an analog `T`) and the optional role `gnd`; an instance's port is the member `<inst>.<port>.sig`. | a module's signal edge needed a project proto (stm32_plc) | [cuprite 7.6](../../spec/cuprite/7_6_interface_protos.md) |

## CODES rows (meaning cells; no new code)

1. `C50101 unconnected_pin` old: "pin `<pin>` of `<part>` is connected to nothing, or is the only member of a net with no `testpoint` (..)"
   new: "pin `<pin>` of `<part>`, or required role `<role>` of port `<port>`, is connected to nothing, or is the only member of a net with no `testpoint` (..)"
2. `C50401 rail_source` new: append "; note `from_not_source` when the single `from` entry is none of the 7.3 sources; a common cathode counts once per element whose anode is on a rail"
3. `C52201 af_illegal` new: append "or a `pull(..)` suffix on an output or `analog` row"
4. `C53207 mate_role_mismatch` new: "(or two faces of direction `<dir>`, a crossed role joined to itself included)"

The 7.18 template cells already carry these texts. A qualified case is never listed in CODES.md (conformance README rule 5).

## Other registry rows (outside this ticket's scope)

- `docs/spec/lithos/registry/keywords.tsv`: add `cuprite pull C clause net member` ("`as <row> pull(up|down)`: a program-enabled internal pull on an input row (N14-C81)"), then regenerate the keywords.md block. `up`/`down` are bare words of the clause; `peer` and `cross` are record values/keys, not keywords.
- `conformance/cuprite/examples/index.toml`: unchanged; no fence was added or moved (7.6 text was added only after its indexed fence).

## Follow-ups (no id assigned)

- quartzite s05 / 16.1: configure the pull of a member bound `as <row> pull(..)` at startup and refuse a program that clears it (as N14-Q165 does for `gpio.in_pu`).
- lithos 3.6 Protocols: optionally restate that `Signal<T>` has the role `sig` (3.6 defers roles to 7.6, so nothing is wrong today).
- board_study: re-check vesc6 and rc_helicopter v5 (switch node), bldc_driver (`from [d1.k]`), cynthion ULPI arrays, coffeecaller rgb_din (`open_drain`), lin_to_can_gateway LIN RX, vesc6 `no_connect { usb.vbus }`, dc_ups `UsbCSource` (`from: source` on `vbus`), moteus `Rs422` (`cross`), stm32_plc DI edge (`Signal.in`).
- The project-proto face name `source` (dc_ups) collides with the `source` keyword; the case uses `supply`. Whether a face may be named `source` is not stated.
- Cross-file visibility of a project `proto` inside one workspace is not stated; the crossed-roles case keeps the proto and both boards in one file.

## Not verified

- No case was parsed or run; expected diagnostics are read from the spec text.
- Gates run on the worktree: codes_lint, codes_index, link_check, ascii_check, keywords_check rc=0; conformance_lint rc=1 at the main baseline (same counts, no finding on the new cases).
