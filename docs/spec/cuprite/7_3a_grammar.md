# 7.3a Grammar

Up: [cuprite index](README.md) | Prev: [7.3 Board model](7_3_board_model.md) | Next: [7.3b Facet files](7_3b_facet_files.md)

This section is the cuprite delta over the shared grammar ([lithos 3, consolidated EBNF](../lithos/03_syntax/grammar.ebnf.md)). Tokens, quantities, bands, `source`, `use`, `require`, `carry`, `assume(..)`, `assumed(..)`, `select`, `any_of`, `correlated` and `test` are the shared productions and are not repeated. Every production below is normative; the Objects table of [7.3](7_3_board_model.md#objects) is its prose index, and a form that appears in an example and has no production here is a defect of the example. A construct marked `// v0.5` or `// v1` parses in every tier and is refused below its tier with `C10001 construct_outside_tier`.

## Files

```
cup_file      := (use_decl | proto_decl | board_decl | module_decl | harness_decl | system_decl | test_decl)*      // file extension .cup
proto_decl    := "proto" type_ident "{" "electrical" record "}"      // record keys faces, roles, optional, cross: 7.6 Shipped protos (decisions N14-C41, N14-C61, N14-C83, N14-C84)
cupp_file     := facet_decl*                                                                          // file extension .cupp, 7.3b
```

## Terminators, records and enum values

```
// 1. A declaration with a "{ }" body ends at its "}". A ";" after that "}" is accepted and `lithos fmt` drops it (lithos 3, U-D67).
// 2. Every other declaration and every row ends with ";".
// 3. A body is a DECLARATION body (board, module, harness, system, plant, electrical, unmodelled, bringup, pcb_intent:
//    entries are declarations, each ended per 1 or 2), a STATEMENT body (sense_chain, valid, cal: each entry ends with ";"),
//    or a RECORD body (port, part values, testpoint, mech, stackup, ambient, boot, surge, esd, power_mode map:
//    entries are `key: value`, separated by ",", trailing "," allowed).
// 4. Trailing clauses follow the "}" of the declaration they belong to, before any ";" (required after a `leak_allowed` or `safe` trailer, rule 2): `leak_allowed: <band> source <locator>`,
//    `safe(off: low | high)`, `assumed(..)`, `source <locator>` (record-level source, decision Q791).
trailer       := leak_clause | safe_clause | assumed_sfx | source_cl
leak_clause   := "leak_allowed" ":" band source_cl
safe_clause   := "safe" "(" "off" ":" ("low" | "high") ")"
// 5. An enum value of a record field is written with a leading dot: side: .top, class: .pogo, finish: .enig, scheme: .tn_s, align: .center.
//    A clause word takes no colon and its value is dotted (decision N14-S6): ref .pad | .junction, dead_time margin <time>; the argument of safe(off: low | high) is bare.
//    Keys of a table row are bare identifiers or size codes: fr4 at 0.2mm, size: 0402 (in a board record a dielectric is the enum value `dielectric: .x7r`; in a facet the same word is bare, 7.3b).
enum_value    := "." ident
size_value    := size_code | "metric" "(" digits ")"          // size_code: lithos 3 lexical grammar; an EIA inch code of std.tables.eia_size
```

## Board, module and their entries

```
board_decl    := "board" ident "rev" rev_word "{" board_entry* "}"
rev_word      := ident | digits                                  // a, b, r1, p0, 2
module_decl   := "module" ident "(" [param_decl ("," param_decl)*] ")" [proves_clause] "{" board_entry* "}"
param_decl    := ident ":" type
proves_clause := "proves" "[" ident ("," ident)* "]" "over" record
inst_decl     := "inst" ident "=" ident "(" [named_args] ")" ";"   // a module instance; every parameter supplied (C53108 module_param_missing)

board_entry   := ambient_decl | derating_decl | layout_decl | part_decl | connector_decl | port_decl
               | net_decl | rail_decl | ground_decl | ref_decl | bond_decl | no_connect_decl | unused_decl
               | power_mode_decl | boot_decl | identity_decl | parasitic_decl | sequence_decl | correlated ";"
               | bridge_decl | fault_recovery_decl | sense_chain_decl | plant_decl | obligation_row
               | require_decl | carry_decl | assume_stmt | testpoint_decl | stackup_decl | pcb_intent_decl
               | mech_decl | bringup_decl | inst_decl | series_decl | bus_decl | "todo" ";"

ambient_decl  := "ambient" "{" "temp" ":" band source_cl "}"         // exactly one per board (C53110 board_declaration_missing)
derating_decl := "derating" ":" ("none" | package_path) ";"       // exactly one per board (`C53110 board_declaration_missing`)
layout_decl   := "layout" ":" ("none" source_cl | "kicad_pcb" "(" string "," "origin" ":" "[" quantity "," quantity "]" ")") ";"   // 7.20

part_decl     := "part" ident ["[" digits "]"] ":" part_kind [record [source_cl]] [assumed_sfx] [";"]    // ";" required when there is no record; a source after the record covers every field of it (rule 4, decisions Q791, N14-C68)
               | "part" ident "=" "select" set_ref "where" expr ["rank" "by" expr] ["from" subject_ref] ["explain"] ";"
part_kind     := ident                                             // a facet alias bound by `use .. as`
               | package_path                                      // a facet named by path (lib.generic.led_green_0603); a first segment bound by `use .. as` (px.r_2k2_0402) resolves through that binding before the package roots (decision N14-C48)
               | "generic" "." ident                               // a spec (7.3 Quantities); its record is the spec
               | "Supply"                                          // a power source not yet chosen (7.12); record { v, i, ref? } (ref: the return ground when the board has several)
               | any_of
               | "chopper" "(" "r" ":" ident "," "fet" ":" ident "," "driver" ":" ident ")"       // r: a placed resistor part
// `part q[6]: fet;` places q[0] .. q[5]. A generic record: `{ r: 2.2kohm +/- 1%, size: 0402 }`; a bound field is `i_sat: >= 1.5A`.

connector_decl := "connector" ident ":" facet_ref "{" "side" ":" enum_value "}"
facet_ref     := (ident | package_path) ["." ident ["(" digits ")"]]  // jst_ph.receptacle(3): variant and position count; xt30.receptacle: a variant with one position count; a final segment naming a variant of the facet before it is that variant (name resolution, not the parser; decision N14-C48)
port_decl     := "port" ident ":" proto_path ["on" (facet_ref | ident)] [port_record] [";"]   // `on <connector name>` binds a declared connector
proto_path    := type_ident ("." ident)*                             // Power.dc.in, I2c.target, Usb.C.sink; a proto takes no "( )" argument
port_record   := "{" (port_field ",")* [port_field] "}"
port_field    := ident ":" value [source_cl]                         // the proto's fields (7.2, 7.6, 7.8): v_oc, v_in, i, i_pulse, inrush, z_src, z_in, capacity, surge, esd, transient
               | "pins" "{" pin_bind ("," pin_bind)* [","] "}"
pin_bind      := ident ":" (pos | "[" pos ("," pos)* "]")    // one role on one position, or on several joined positions (decision N14-C60)
pos           := digits | ident                              // a position name of the connector facet: 1, a5, a4b9, shell
               | "supply_event" "from" package_path ["@" ident] "[" ident ("," ident)* "]"

net_decl      := "net" ident ":" net_type ["edge" band] ["arbitrated_by" (subject_ref | ident)] "{" [member_ref ("," member_ref)* [","]] "}" trailer*   // an empty body only when `series` lines place every pin (v0.5); edge: the required edge rate, documentation (7.3); arbitrated_by: E3, 7.11 (before the body)
net_type      := "push_pull" | "open_drain" | "analog" | "strap"
rail_decl     := "rail" ident "from" qualified "{" [member_ref ("," member_ref)* [","]] "}" trailer*   // an empty body only when `series` lines place every pin (v0.5, N14-C102)
               | "rail" ident "from" "[" qualified ("," qualified)* "]" ["arbitrated_by" qualified] "{" [member_ref ("," member_ref)* [","]] "}" trailer*   // without arbitrated_by: a diode-OR, v0 (decision N14-C65), one entry only when it is a common cathode with two feeding paths (decision N14-C79); with it: v0.5 (CU-N1)
ground_decl   := "ground" ident "{" member_ref ("," member_ref)* [","] "}"
series_decl   := "series" qualified ("->" series_part "->" qualified)+ ";"          // v0.5 (7.21); each qualified is a declared net
series_part   := indexed ["(" ident "," ident ")"]                                  // pins named in order; required for a polar part
bus_decl      := "bus" ident ":" proto_path record ["except" "[" ident ("," ident)* "]"] ";"   // v0.5 (7.21)
member_ref    := qualified ["as" qualified ["pull" "(" ("up" | "down") ")"]] ["active_low"]   // u2.pb9 as i2c1.sda; u2.pa10 as usart1.rx pull(up) (7.3 `af`, decision N14-C81); j3.1 (connector position)
no_connect_decl := "no_connect" "{" qualified ("," qualified)* "}"   // a part pin, or a role of a board port the board leaves unconnected (`usb.vbus`; 7.6, decision N14-C82)
unused_decl   := "unused" ident ["{" ident ("," ident)* [","] "}"] ":" ("analog" | "pull_down" | "drive_low") ";"   // with a pin list, exactly those pins (decision N14-C70)
ref_decl      := "ref" ident ":" ("chassis" | "pe" | "shield") ";"   // 7.7
bond_decl     := "bond" qualified "->" qualified "at" qualified ";"   // 7.7
parasitic_decl := "parasitic" qualified record [source_cl] [";"]
sequence_decl := "sequence" ident "before" ident source_cl ";"
power_mode_decl := "power_mode" mode_head (record | ";")             // power_mode run { u2: run(sysclk: 170MHz), u3: normal }
               | "power_mode" mode_head (mode_head)+ ";"             // several bodiless modes on one line (the drive modes, CU-B1)
mode_head     := ident ["(" named_args ")"]
boot_decl     := "boot" "{" boot_field ("," boot_field)* [","] "}"           // mode, debug and reset, each exactly once (C53117 boot_incomplete; decision N14-C66)
boot_field    := "mode" ":" boot_mode
               | "debug" ":" (enum_value "on" "{" qualified ("," qualified)* "}" | "none" "(" "because" ":" string ")")
               | "reset" ":" (qualified | "none")
boot_mode     := "strap" "(" ident ("," ident)* ")" "->" enum_value          // strap nets, or the rail or ground a boot pin is tied to
               | "option_bytes" "(" named_args ")" "->" enum_value
               | "fixed" "(" enum_value ")"                                  // a part with no boot pin and no boot option word
identity_decl := "identity" ":" ( "strap" "(" "[" qualified ("," qualified)* "]" "," "levels" ":" "[" ("low" | "high") ("," ("low" | "high"))* "]" ")"
                                | "otp" "(" ident "," qualified "," expr ")"
                                | "none" "(" "because" ":" string ")" ) ";"      // at most one per board; exported in board_netlist (7.3 Board identity)
```

A `power_mode` record maps part to facet power state; a part omitted from a mode is in its only state, and a part with several states omitted from a mode is `unproved: missing_fact <part>.state(<mode>)`. A board with no stateful part writes `power_mode on { }`. A bodiless mode (`power_mode brake;`, or the one-line drive list) has an empty map, so the one-line list is for a board whose parts each have one power state; a board with a stateful part (an MCU, a gate driver with a sleep state) writes one `power_mode <name>(..) { <part>: <state>, .. }` line per mode (7.19 `esc_a`).
Formatting (no grammar change): `lithos fmt` writes one member per line when a member list has more than four members, and orders members as the carry does (driver pins first, then by canonical path), so adding a member is a one-line diff and a re-sort is never a diff.

## Bridges, faults, sense chains, plants

```
bridge_decl   := "bridge" ident ":" "half_bridges" "(" "driver" ":" ident "," "high" ":" part_list "," "low" ":" part_list ")" ";"
part_list     := "[" indexed ("," indexed)* "]"
indexed       := ident ["[" digits "]"]
fault_recovery_decl := "fault_recovery" ident ":" ("spi_clear" | "enable_pulse" "(" quantity ")") source_cl ";"

sense_chain_decl := "sense_chain" ident ":" type_ident "{" chain_stmt* "}"
chain_stmt    := "stage" ident "=" stage_expr ";"
               | "ref" ident "=" qualified ";"
               | "in_modes" "[" ident ("," ident)* "]" ";"
               | "cal" "{" cal_stmt* "}" [";"]
               | "plant" ident ";"
stage_expr    := indexed | qualified "(" [stage_args] ")" | "none"    // rs[0]; drv.csa(ch: a, gain: register(..)); rc(r: r_fa, c: c_fa); divider(top:, bottom:); mcu.adc1.ch(1)
stage_args    := stage_arg ("," stage_arg)* | expr
stage_arg     := ident ":" (expr | "register" "(" qualified "," "reset" ":" expr ")")
cal_stmt      := "driver" ":" ("none" | "auto" "at" "[" qualified ("," qualified)* "]" "hold" quantity) ";"
               | "zero_current" "window" ">=" digits "samples" "in" ident "when" expr ";"

plant_decl    := "plant" ident ":" "Plant" "<" unit_symbol ">" "side" "plant" "{" plant_entry* "}"      // 7.13
plant_entry   := "interface" type_ident "=" "[" obs ("," obs)* "]" ";"
               | "input" ident ":" ident ("from" subject_ref "." ident | "at" qualified) ";"
               | "compose" ident "=" subject_ref ("." ident)+ ["#fit=" digits] ";"   // the pin follows the final ident: hematite:arm.rotor.dynamics#fit=2 (decision N14-C48); absent, R26332 fit_unpinned; the line itself is optional, 7.13
               | "electrical" "{" (ident "=" expr ";")* "}"
               | "unmodelled" ident "{" (term ",")* "}"                // term: CANON K34, verbatim (lithos 3 grammar section 7)
               | "valid" "{" (ident "in" (range | qualified) ";")* "}"
obs           := ident [":" "class" ident]
```

## Obligation rows

The seven keyworded rows (CANON K1) and the `phase_limit` export. `require` heads the four rows named by the word after it and the export; the other three rows start with their own keyword. Writing `require` before `drive_limit`, `temp_assumed` or `dead_time`, or omitting it before the others, is `R10201 syntax_unexpected` with the correct head named in the fix-it.

```
obligation_row := "require" "hard_fault" [bridge_q] ":" "bridge_off" "within" quantity source_cl proved_by [at_grade] ";"
               | "require" "heartbeat" [bridge_q] ":" "beats" "(" qualified "," "interval" ":" "<=" quantity "," "hold_off" ":" ">=" quantity ")" source_cl proved_by [at_grade] ";"
               | "require" "duty_max" "<=" qualified proved_by [at_grade] ";"
               | "require" "progress" ident ":" "on" ident "within" quantity ["when" expr] proved_by [at_grade] ";"
               | "require" "phase_limit" ":" "i_phase" "(" ident ")" "<=" quantity source_cl proved_by [at_grade] ";"
               | "drive_limit" qualified ":" band source_cl [at_grade] ";"
               | "temp_assumed" ident ":" (quantity | band) ["ref" "." ("pad" | "junction")] source_cl [at_grade] ";"
               | "dead_time" "margin" [bridge_q] quantity source_cl [at_grade] ";"
bridge_q      := "(" ident ")"                                        // v0.5; C53812 mixed_commit_owner_unsupported in v0
proved_by     := "proved_by" subject_ref
at_grade      := "at" ident                                           // lithos 4.6 (decisions N14-L2, N14-S15): absent, `proved`; the row's minimum grade (proved, estimated, assumed); the clauses after a row's head (ref, source, proved_by, at) may come in any order, each at most once except at (lithos grammar rule 7, U15)
```

A cuprite `require` may place `at rss(..)` before `over <axis>` (`.. >= 99.9% at rss(3sigma) over power_mode;`); both orders parse and `lithos fmt` writes `over` first.

## Test access, layout intent, mechanics, bring-up

```
testpoint_decl := "testpoint" ident ":" "Probe" record                 // { net, class, side, pitch?, bandwidth?, inject? }
stackup_decl  := "stackup" record [source_cl]
pcb_intent_decl := "pcb_intent" "{" intent_row* "}"                     // v0.5, 7.14
intent_row    := ("net_class" | "length_group" | "hot_loop" | "return_path") ident record
               | "sense_pair" record
               | ("clearance_standard" | "width_standard") ":" package_path ";"
mech_decl     := "mech" record                                          // fields: 7.3 Mechanical block
bringup_decl  := "bringup" "{" ("step" ident ";")* "}"                   // 7.15
```

## Harness and system (7.2, 7.7, 7.9)

```
harness_decl  := "harness" ident "rev" rev_word "{" harness_entry* "}"
harness_entry := "cable" ident ":" facet_ref record [";"]
               | port_decl
               | "route" qualified ":" qualified "->" qualified ";"
               | "spare" qualified ";"
               | "terminate" qualified term_end+ ";"
term_end      := "at" ident "->" (qualified | "open" "(" "because" ":" string ")")
system_decl   := "system" ident "rev" rev_word "{" system_entry* "}"
system_entry  := port_decl | "board" ident ":" ident ";" | "harness" ident ":" ident ";"
               | mate_system | "slot" ident "{" qualified ("," qualified)* "}"
               | ref_decl | bond_decl | "barrier" ident record | "shield" ident record
               | require_decl | assume_stmt
mate_system   := "mate" [ident ":"] qualified "<->" qualified ";"                 // 7.2; the label is optional (mate a.j1 <-> b.p3;)
// A system binds whole board and harness subjects: `use cuprite:main_board@b as main_board;` (a subject with no `.name`,
// legal only for a `board` or `harness` line of a `system`; lithos 3 use_decl).
```

Reserved in board scope (never an object name, `C53107 reserved_name`): `hard_fault`, `heartbeat`, `progress`, `duty_max`, `drive_limit`, `temp_assumed`, `dead_time`, `phase_limit`.

Up: [cuprite index](README.md) | Prev: [7.3 Board model](7_3_board_model.md) | Next: [7.3b Facet files](7_3b_facet_files.md)
