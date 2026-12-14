# ROWS-B-C -- package B-C (ticket DAGZFH1, r3 plan Wave B, cuprite)
Status: current

Files edited: docs/spec/cuprite/7_1, 7_2, 7_3, 7_3a (rewritten), 7_3b, 7_4, 7_5, 7_6, 7_7, 7_11, 7_12, 7_13, 7_15, 7_17,
7_18, 7_19, 7_20, 7_20a, 7_21. Not edited: cuprite README.md, 7_22 (decision index), cards/, DECISIONS.md, CODES.md,
CANON, 3_a, keywords.tsv, conformance/, board_study/ (Wave C). No git operation. No gate, parser or grammar check
was run on the cuprite text; every fence is hand-checked against 7.3a only. ASCII and fence balance were checked
by script.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| N14-C109 | `models.pass` conflicts with `paths` | NO CONFLICT | `models.pass` is a PWL row over two pins (7.3b). A `paths` row names it with `model: pass`; a facet with the model and no `paths` row gets the implied row, so old facets read as before |
| N14-C109 | `internal_nodes`, `throws`, `hiz_when` are three live tables | PARTLY | only `internal_nodes` existed; `throws` and `hiz_when` were v0.5 plans named in 7.21. `internal_nodes` becomes `{ join: [..] }` rows; the other two are not added |
| N14-C110 | charger load sharing and a power mux are covered by "`when` proves exclusivity" | NOT as worded | load sharing (diode beside a P-FET gated by the other source) has no `when`: the FET is a `gate` row read by 7.10. A mux that selects by an internal comparator has no select pin. Rule written instead: at most one non-`forward` feeding path conducts per case point; exclusivity from `when`, a part state, the 7.10 channel read, or a facet `one_of` fact |
| N14-C111 | five sites, eleven alternatives | CONFIRMED, plus a defect | `setting <name>: <type> from ..` had no production in 7.3a or 7.3b (SUMMARY gap 12). It is now the facet section `settings`, and `value_src` is a `facet_value` |
| N14-C112 | v0 has one `boot` per board | CONFIRMED | 7.3 old "v0 has one `boot` record per board, for its one `mcu` part" |
| N14-C116 | `param_decl` admits part references | NOT CONFIRMED | `param_decl := ident ":" type`; every example parameter is a quantity. Written: `Part` and `[Part]` parameter types exist for std patterns (compiler intrinsics in v0); a user module with one is v0.5 |
| N14-C116 | `chopper(.., fet: <facet>)` can become an `inst` unchanged | FALSE | it placed two anonymous FETs behind five pins. The pattern places nothing: 7.19 `esc_a` gains `part q_br[2]` and its nets name FET pins. Net roles and row ids are unchanged |
| N14-C122 | "three affine terms on data the facet already has" | PARTLY | the facet had `v_out` only. `v_ref`, `fb`, `i_fb` are new `regulator` fields; the arithmetic is affine |
| N14-C123 | rating groups collide with A-C's `io_banks` | NO | `groups` shares fields between pins; `io_banks` is a supply and a standards table. Both kept; `io_banks.<b>.pins` may use ranges |
| N14-C131 | SUMMARY findings 6..9 are open | FALSE | already decided: N14-C82 (VBUS-less `Usb.device`), C83 (project-proto power load), C84 (`cross`), C85 (`Signal` role `sig`). Only the `no_connect` spelling changed. No row |
| N14-C133 | missing `layout:` is invisible | CONFIRMED | old rule: absent line is `C53602` only at release. Note: `layout: none source ".."` does not block release (N14-C39); only the missing line moved to `C53110` |
| N14-C137 | a system cannot instance one board twice | FALSE | 7.2 already instanced one harness twice (`h1`, `h2`); the `board` line has the same form. Stated, no grammar change |
| plan 11 | no pyro, RF power, copper element or 3-phase port form | CONFIRMED | grep of docs/spec/cuprite: no `pyro`, `squib`, `eirp`; a motor output was "a project proto" (7.2) |
| plan 12 | a module with carrier-set VCCO has no readable bank rail | CONFIRMED | E11 read the solved band of the `vccio` pin; a port-fed rail's band is the port `v_oc`, which nothing required |
| plan 10 | 7.3a vs shared grammar on `correlated ;` and `supply_event` | CONFIRMED | `correlated ";"` in `board_entry`; `supply_event` was an alternative of `pos`. Both fixed |
| A-C open 4 | E11 and GA-38 refuse one fault twice | RESOLVED | cuprite ERC runs first; galena's refusal is what a design built against a carry alone sees (7.5 E11) |
| A-C open 5 | N14-C100 "none enters v0" | now false | reworded in 7.21 |

## 2. Decision rows (for DECISIONS.md and 7.22)

| Id | Decision | Where |
|---|---|---|
| N14-C108 | `axis <name>: [points] [on <connector>] [{ gangs }]`; facet `states: { <s>: [..], set_by: .user \| .pin \| .program \| .mate \| .build }`; unganged states multiply, an axis gangs them; gang entries `<part>.<state>` or `<net>.level`; `part .. when <axis>.<point>` for `.build`; `mate .. case <board>.<axis>.<point>`; export `board_netlist.axes`; `.program` rows `unproved: program_select(<axis>)` until quartzite binds; cap `cases.max` (default 4096, editor's choice pending O10). Retires the `switch` axis as a construct, the `throws` axis, the v1 not-fitted axis; amends N14-C63, Q329 | 7.4 State axes, 7.3a, 7.3b, 7.20, 7.20a |
| N14-C109 | facet `paths` (`a, b, r, model, dir, gate, when, one_of`, `join`) and `logic` (`fn, of, sel, when`); generic class default rows; five conduction rules; `internal_nodes` retired, `throws` and `hiz_when` never added; v0 cut: `when` reads states and tied levels | 7.3 Conduction paths, 7.3b |
| N14-C110 | one `rail_decl` production; a `from` list is legal when at most one non-`forward` feeding path conducts per case point; `arbitrated_by` is the fallback; E4 note `sources_not_exclusive`. `i_reverse` stays v0.5 | 7.3 Objects, 7.5 E4 |
| N14-C111 | `value_src := strap \| register \| otp \| fixed \| host` at `boot.mode`, `boot.loaded_by`, `identity`, facet `settings`, stage arguments; `option_bytes` retired (an option word is a register) | 7.3a Value sources |
| N14-C112 | `boot <part> { }` per programmable part, v0; FPGA configuration, `loaded_by: host(<part>[, over <bus>])`, `done`; `mode` may be a list of rows bound by `case` (switch-selected boot path); derived row `cuprite:<board>.loaded.<part>`; a host outside quartzite needs a counted waiver | 7.3 Power modes and boot |
| N14-C113 | debug kinds are keys of the facet `debug` section; board writes `debug: swd`; `on { }` kept as an override for remappable pins; `std.debug` names the kinds the bench knows; facet `boot: { sources, pins, done, word }` | 7.3, 7.3b |
| N14-C114 | every board obligation is `require <row_kind> [<subject>]: <claim> ..`; row kinds are `std.rows` names; `off(<actuator>, ..)` replaces `bridge_off` and takes any part with `paths` rows; in v0 row 1 names every bridge; `duty_max <chain>`, `drive_limit <port>`, `dead_time [<bridge>]: margin >= t` | 7.3a Obligation rows, 7.3 |
| N14-C115 | `require part_temp <part>: <= t \| band [ref ..]` replaces `temp_assumed`; id segment `part_temp` (one hash change, K1, K61) | 7.3 Thermal assumption |
| N14-C116 | structures are `inst` of std patterns: `std.half_bridges` (with `recovery:`), `std.chopper(r, high, low, driver)`, `std.low_side_switch`, `std.one_shot`; a pattern places no part; named for v0.5: `std.cell_stack`, `std.triac_stage`, `std.poe_pd`, a bridge over a part's own outputs. Amends N14-C24 | 7.3 Structures |
| N14-C117 | `boundary { temp_amb: .. }` replaces `ambient { temp: .. }`; read as `board.boundary.temp_amb`. The K61 field name `bounds.ambient` is kept | 7.3, 7.3a, 7.4 |
| N14-C118 | `unused { .. }: nc;` replaces `no_connect { .. }` | 7.3a |
| N14-C119 | `ref g: ground { .. }` replaces `ground g { .. }` | 7.3a, 7.7 |
| N14-C120 | one `power_mode` production, `mode_head+ (record \| ";")`: several heads share one map; drive mode names are `std.modes` names | 7.3a, 7.3 |
| N14-C121 | `cal: { driver: none \| { at, hold }, zero_current: { window, mode, when } };` | 7.3a, 7.3, 7.5 |
| N14-C122 | divider-derived `v_out = v_ref * (1 + r_top / r_bot) + i_fb * r_top`, v0; facet `v_ref`, `fb`, `i_fb`, `v_out_range`; amends N14-C36 | 7.3 Typed part facts |
| N14-C123 | `.cupp` pin ranges `x[a..=b]` and `groups`, expanded before hashing | 7.3b |
| N14-C124 | `std.tables.package` alias table for package equality | 7.3b |
| N14-C125 | FPGA facet excerpt; `power_states { unconfigured, configuring, configured }` | 7.3b |
| N14-C126 | port field `far_ref: .line \| .earth \| .floating`; a `.line` reference reaching an `.earth` one with no barrier is `C53302 reference_loop`, note `line_to_earth` | 7.7 |
| N14-C127 | mains in v0: AC entry port, triac and opto rows may be written; every row needing a distance or `std.facility` is `unproved: creepage_unchecked`, blocks release | 7.7, 7.21 |
| N14-C128 | `regulator.tracks: { pin, ratio, offset }` and `i_sink` | 7.3 |
| N14-C129 | facet sections `monitor` (stage `u.monitor(ch:)`, v0), `amp`, `ntc` (class `thermistor`; recorded in v0, analog stage forms v0.5) | 7.3, 7.5 |
| N14-C130 | `theta_*` accept `[K/W]`; stored as conductance, outward rounding | 7.3, 7.3b |
| N14-C132 | hand-review checklist `lithos check --review`, generated from the Not-checked table; `eta` margin note | 7.21, 7.11 |
| N14-C133 | `layout:` is a required board line (`C53110`); `generic.` glossed as grade `sketch` in the Objects table | 7.3 |
| N14-C134 | freewheel rule: a switched path in series with an inductive part needs a `forward` row across it or `ratings.e_as`, else `unproved: clamp_missing(<load>)`; `std.low_side_switch` names the stage | 7.3 Conduction paths |
| N14-C135 | a link between two programmable parts: v0 is its nets; the v0.5 `bus` form binds both faces and exports `board_netlist.buses`. `bus` was NOT moved to v0 | 7.6, 7.21 |
| N14-C136 | `Audio.speaker` named for a later std release | 7.2, 7.6 |
| N14-C137 | a `system` may instance one board or harness subject any number of times, one line each | 7.2 |
| N14-C138 (new) | converter with an external switch, controller possibly `.off_board` across a mate: switch-node rule extended to the `drain` of a FET gated by a `switch_gate` pin | 7.3 Objects, 7.2 |
| N14-C139 (new) | CU-B7 one-shot outputs: proto `OneShot.out`, `std.one_shot(load, fire, arm, sense)`, rules two-element, no-fire, all-fire, continuity, interlock row `require one_shot <inst>: interlocked(<inst>)`; v0 | 7.3, 7.6 |
| N14-C140 (new) | a PCB-copper element is a part with `mpn: none`, an authored value band; never derived from layout | 7.3b |
| N14-C141 (new) | a `slot` may span connectors: one insertion, one `mating` point | 7.2 |
| N14-C142 (new) | a rail a module does not regulate is a `Power.dc.in` role with `v_oc`; E11 reads the whole range, a system narrows it; export `board_netlist.io_banks.<bank>.vccio` (pairs with GA-53) | 7.2, 7.5 E11 |
| N14-C143 (new) | proto `Motor.bldc` `.drive` / `.motor`, roles `u`, `v`, `w` | 7.6 |
| N14-C144 (new) | `rf` port fields `f`, `z0`, `p_out`, `antenna.gain`; `eirp` arithmetic only; regulatory limit is an authored `require` plus a `test` row | 7.6 |
| N14-C145 (new) | plain `V` facet rating bounds the instantaneous voltage; `Vrms` bands convert to `Vpk` | 7.3 Quantities |
| N14-M233 | 7.19: `ldo_led` and `tiny_mcu` (ATtiny412 facet, numbers illustrative) added; v0.5 lines of the sensor board moved to a second fence; walkthrough "From a datasheet to a facet" in 7.3b | 7.19, 7.3b |

Section 11 and 12 items: VCCO range C142; split converter C138; module on two connectors C141; switch-selected boot
C112; pyro C139; RF C144; copper elements C140; 3-phase port C143; multi-source rails C110.

## 3. Codes (for CODES.md; 7.18 already carries them)

| Code | Change |
|---|---|
| `C53118 axis_malformed` | new, v0, cuprite elaboration |
| `C53119 case_space_exceeds_cap` | new, v0, cuprite check |
| `C53816 one_shot_unsafe` | new, v0, notes `single_point`, `no_fire`, `under_fire`; not waivable on `no_fire` (hard limit) |
| `C53817 one_shot_row_missing` | new, v0 |
| `C50401 rail_source` | notes `sources_not_exclusive`, text rewritten |
| `C53110 board_declaration_missing` | `<what>` gains `layout`; `ambient` -> `boundary` |
| `C53602 layout_unchecked` | no longer raised for a missing line |
| `C53117 boot_incomplete` | `<what>` gains `kind_unknown`, `case_uncovered`, `no_done_pin` |
| `C53108 module_param_missing` | also a std pattern; a `Part` argument that is no placed part |
| `C53302 reference_loop` | note `line_to_earth` |
| `C53116 regulator_envelope` | note `v_out` (derived band outside `v_out_range`) |
| `C53603 layout_netlist_mismatch` | note `not_fitted` also per `.build` point |
| `C51102 io_standard_illegal` | 7.18 row moved to v0 (A-C left it), message widened for a port-fed range |

Free numbers were read from CODES.md (C53117, C53815 were the maxima). New `unproved` reasons, for the N14-L357
table: `program_select(<axis or net>)`, `clamp_missing(<load>)`, `creepage_unchecked`, `layout_variant(<point>)`.

## 4. Registry rows (C-2)

- keywords.tsv, remove cuprite: heads `ambient`, `ground`, `no_connect`, `bridge`, `fault_recovery`, `drive_limit`,
  `temp_assumed`, `dead_time`; kind `chopper`; callees `half_bridges`, `option_bytes`, `bridge_off`; clause words
  `margin`, `auto`, `hold`, `window`, `samples`; facet key `internal_nodes`. `spi_clear`, `enable_pulse` become std
  pattern argument values.
- add cuprite: head `axis`; head `boundary` (shared with fluorite); callee `host`; disposition `nc`; facet keys
  `states`, `set_by`, `paths`, `join`, `gate`, `one_of`, `logic`, `fn`, `settings`, `groups`, `debug`, `boot`,
  `monitor`, `amp`, `ntc`, `tracks`; boot keys `loaded_by`, `done`; port keys `far_ref`, `p_out`, `antenna`.
- `board_entry` alternatives 36 -> 32. No recount of distinct words was scripted.
- `registry/row_kinds.tsv` (B-L1 lists 8): add `phase_limit` (existing export) and `one_shot`.
- std packages named, not written: `std.rows`, `std.modes`, `std.debug`, `std.tables.package`, `std.half_bridges`,
  `std.chopper`, `std.low_side_switch`, `std.one_shot`; std predicates `off`, `interlocked`.
- lithos 3.6 `std.ports` list: add `Motor.bldc.drive|motor`, `OneShot.out|load`; port field list: `far_ref`,
  `r_bridge`, `i_no_fire`, `i_all_fire`, `t_fire`, `f`, `z0`, `p_out`, `antenna`, `i_phase`.

## 5. Retired spellings (3.A rows; one conformance case each)

`ambient { temp: }` -> `boundary { temp_amb: }`; `ground g { }` -> `ref g: ground { }`; `no_connect { }` ->
`unused { }: nc;`; `boot { }` -> `boot <part> { }`; `option_bytes(k: v) ->` -> `register(k, .., reset: v) ->`;
`fixed(.s)` -> `fixed -> .s`; `debug: .swd on { .. }` -> `debug: swd`; `identity: strap([..], levels:)` ->
`strap(.., levels:)`; `otp(part, field, v)` -> `otp(part.field, v)`; `bridge b: half_bridges(..)` ->
`inst b = std.half_bridges(..)`; `part p: chopper(r:, fet:, driver:)` -> two `part` lines and `inst p = std.chopper(..)`
(not a pure respelling: fmt cannot invent the FET nets); `fault_recovery d: x source` -> `recovery: x` on the
pattern line; `bridge_off` -> `off(<bridges>)`; `require duty_max <= board.c.duty_max_allowed` ->
`require duty_max c: <= ..`; `drive_limit p: b` -> `require drive_limit p: b`; `temp_assumed p: t` ->
`require part_temp p: <= t`; `dead_time margin t` -> `require dead_time: margin >= t`; `cal { .. }` ->
`cal: { .. };`; plant `valid { x in r; }` -> `valid: { x: r };`; facet `internal_nodes: [[..]]` -> `paths` `join`
rows; facet `setting n: T from ..` -> `settings: { n: { from: .. } }`; facet `theta_jp: 0.02[W/K]` stays legal.

## 6. Stale text outside this package (owners)

- cuprite README.md and 7_22: keyword tables, decision index rows C108..C145 (C-1, C-2).
- cuprite cards/, conformance/, board_study/: every retired spelling above (C-3).
- CANON K1 ("seven keyworded rows"), K37 (`bridge_off`), K61 (`temp_assumed`; `bounds.ambient` kept), K8 (C-1).
- galena 6.11 and 6.15 (`esc_f`, kit boards) and quartzite text that write `boot { }`, `bridge`, `chopper(..)`,
  `temp_assumed`, `power pm.x`, `board.ambient` (B-G, B-Q, else C-3).
- fluorite `use cuprite:<board>@<rev>.temp_assumed` import and `F51103` text (B-F).
- lithos 3.6 port field list and `std.ports` list; lithos 10.2 policy key `cases.max` (B-L1, B-L2).

## 7. Refused or not done

- `bus` not moved to v0 for inter-processor links (N14-C135): a tier move the plan did not decide.
- No count form for program-enabled loads (plan 4a): superset rule kept, one Not-checked row.
- No dedicated-config-pin or identity-EEPROM form (plan 4a says none in this revision).
- BLDC fixture facets (`drv8323rs`, `stm32g4`, ..) still unprinted (7.3b); kit board packages still unwritten.
- `bounds.ambient` not renamed (CANON K61 field; would be a second hash change).

## 8. Open

1. `interlocked(<inst>)` and the derived `loaded` row must match quartzite's arm/fire and loader forms (B-Q); not
   cross-read.
2. `cases.max` default 4096 and the `C53119` cap behaviour are an editor's choice (owner item O10).
3. `H_phys` and the lock under a `.build` axis: stated as one netlist listing each point's parts; 7.12 not edited.
4. Layout comparison per build point relies on KiCad `variant` nodes named as axis points; unverified against a
   KiCad file.
5. `Part` parameter type needs a lithos 3.5 row (B-L1).
6. `tiny_mcu` facet numbers are illustrative; the pinout is from memory of the data sheet and unreviewed.
7. Toolchain note in 7.21 ("provers are `v0 (0.2)` producers") rests on lithos 14.1 crate rows only.
8. `far_ref`, `Motor.bldc`, `OneShot` and the `rf` fields are cuprite-side until lithos 3.6 lists them.
