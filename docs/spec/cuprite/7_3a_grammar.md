# 7.3a Grammar

Status: current

Since 1.0: [2. The grammar](../quartzite/1.0/02_grammar.md) goes before this text.

Up: [cuprite index](README.md) | Prev: [7.3 Board model](7_3_board_model.md) | Next: [7.3b Facet files](7_3b_facet_files.md)

This section is the cuprite delta over the shared grammar ([lithos 3, consolidated EBNF](../lithos/03_syntax/grammar.ebnf.md)). Tokens, quantities (a unit may be written as a suffix, `1.6mm`, or in brackets, `30[mm^2]` for a compound unit; both denote the same quantity and no behaviour differs, decision N14-L628), bands, `source`, `use`, `require` (the obligation row form included), `carry`, `assume(..)`, `assumed(..)`, `select`, `any_of`, `correlated`, `policy` and `test` are the shared productions and are not repeated. Every production below is normative; the Objects table of [7.3](7_3_board_model.md#objects) is its prose index, and a form that appears in an example and has no production here is a defect of the example. A construct marked `// v0.5` or `// v1` parses in every tier and is refused below its tier with `C10001 construct_outside_tier`.

Clause words are the kernel set only (`source proved_by at over within when because expires case`, lithos 3; decision N14-C114), plus the cuprite words `ref`, `on`, `from`, `as` and `arbitrated_by` in the positions below. Everything else a board configures is a record key, a named argument or a name of a std package.

## Files

```
cup_file      := (use_decl | policy_decl | proto_decl | board_decl | module_decl | harness_decl | system_decl | test_decl)*      // file extension .cup
proto_decl    := "proto" type_ident "{" "electrical" record "}"      // record keys faces, roles, optional, cross: 7.6 Shipped protos (decisions N14-C41, N14-C61, N14-C83, N14-C84)
cupp_file     := facet_decl*                                                                          // file extension .cupp, 7.3b
```

## Terminators, records and enum values

```
// 1. A declaration with a "{ }" body ends at its "}". A ";" after that "}" is accepted and `lithos fmt` drops it (lithos 3, U-D67).
// 2. Every other declaration and every row ends with ";".
// 3. A body is a DECLARATION body (board, module, harness, system, plant, electrical, unmodelled, bringup, pcb_intent:
//    entries are declarations, each ended per 1 or 2), a STATEMENT body (sense_chain, valid: each entry ends with ";"),
//    or a RECORD body (port, part values, testpoint, mech, stackup, boundary, boot, cal, surge, esd, power_mode map:
//    entries are `key: value`, separated by ",", trailing "," allowed).
// 4. Trailing clauses follow the "}" of the declaration they belong to, before any ";" (required after a `leak_allowed` or `safe` trailer, rule 2): `leak_allowed: <band> source <locator>`,
//    `safe(off: low | high)`, `assumed(..)`, `source <locator>` (record-level source, decision Q791). A malformed `assumed(..)` is `R10201 syntax_unexpected`; an unknown slug is `R20201 name_unresolved` (lithos 4.6; decision N14-L902).
trailer       := leak_clause | safe_clause | assumed_sfx | source_cl
leak_clause   := "leak_allowed" ":" band source_cl
safe_clause   := "safe" "(" "off" ":" ("low" | "high") ")"
// 5. An enum value of a record field is written with a leading dot: side: .top, class: .pogo, finish: .enig, scheme: .tn_s, align: .center.
//    A clause word takes no colon and its value is dotted (decision N14-S6): ref .pad | .junction; the argument of safe(off: low | high) is bare.
//    Keys of a table row are bare identifiers or size codes: fr4 at 0.2mm, size: 0402 (in a board record a dielectric is the enum value `dielectric: .x7r`; in a facet the same word is bare, 7.3b).
enum_value    := "." ident
size_value    := size_code | "metric" "(" digits ")"          // size_code: lithos 3 lexical grammar; an EIA inch code of std.tables.eia_size
```

## Value sources

One production states where a configured value comes from, at every site that needs one: `boot.mode`, `boot.loaded_by`, `identity`, a facet `settings` entry (7.3b) and a sense-chain stage argument (decision N14-C111).

```
value_src     := "strap" "(" qualified ("," qualified)* ["," "levels" ":" "[" level ("," level)* "]"] ")"   // nets or pins held at a level; levels: one per operand, in order
               | "register" "(" qualified ("," qualified)* ["," "reset" ":" expr] ")"                       // register fields (an option word is a register); reset: the value before the first write
               | "otp" "(" qualified ["," expr] ")"                                                         // a one-time-programmable field and, at `identity`, the value written at manufacture
               | "fixed" ["(" expr ")"]                                                                     // no choice exists; the value where the site needs one
               | "host" "(" qualified ["," "over" ":" qualified] ")"                                                    // written by another part of the board, over a named bus or port; `boot.loaded_by` only
level         := "low" | "high"
```

## Board, module and their entries

```
board_decl    := "board" ident "rev" rev_word "{" board_entry* "}"
rev_word      := ident | digits                                  // a, b, r1, p0, 2
module_decl   := "module" ident "(" [param_decl ("," param_decl)*] ")" [proves_clause] "{" board_entry* "}"    // an entry that speaks of the whole board is C53137 board_only_entry_in_module (7.3)
param_decl    := ident ":" type                                    // a quantity type; a parameter that names a part or a part list is `Part` or `[Part]` (std patterns in v0; a user module with such a parameter is v0.5)
proves_clause := "proves" "[" ident ("," ident)* "]" "over" record
inst_decl     := "inst" ident "=" (ident | package_path) "(" [named_args] ")" [source_cl] [assumed_sfx] ";"   // a module instance, or a std pattern (std.half_bridges, std.chopper, std.low_side_switch, std.one_shot; 7.3 Structures); every parameter supplied (C53108 module_param_missing)

board_entry   := boundary_decl | derating_decl | layout_decl | part_decl | connector_decl | port_decl
               | net_decl | rail_decl | ref_decl | bond_decl | unused_decl | axis_decl
               | power_mode_decl | boot_decl | identity_decl | parasitic_decl | sequence_decl | correlated_decl
               | sense_chain_decl | plant_decl | require_decl | carry_decl | assume_stmt
               | testpoint_decl | stackup_decl | pcb_intent_decl | mech_decl | bringup_decl
               | inst_decl | series_decl | bus_decl | refdes_decl | "todo" ";"
// correlated_decl, require_decl, carry_decl and assume_stmt are the shared productions (lithos 3); `correlated { r1.r, r2.r }` ends at its "}" (rule 1), so the earlier `correlated ";"` entry is corrected. policy_decl is the shared file-level `policy { .. }` (lithos 10.2).

boundary_decl := "boundary" "{" "temp_amb" ":" band source_cl "}"    // exactly one per board (C53110 board_declaration_missing); the word fluorite uses (decision N14-C117)
derating_decl := "derating" ":" ("none" | package_path) ";"       // exactly one per board (`C53110 board_declaration_missing`)
layout_decl   := "layout" ":" ("none" source_cl | "kicad_pcb" "(" string "," "origin" ":" "[" quantity "," quantity "]" ")") ";"   // 7.20; exactly one per board (C53110 board_declaration_missing, decision N14-C133)

part_decl     := "part" ident ["[" digits "]"] ":" part_kind [record [source_cl]] ["when" qualified] [assumed_sfx] [";"]    // ";" required when there is no record; a source after the record covers every field of it (rule 4, decisions Q791, N14-C68); when <axis>.<point>: fitted only at that point of a `.build` axis (7.4)
               | "part" ident "=" "select" set_ref "where" expr ["rank" "by" expr] ["from" subject_ref] ["explain"] ";"
part_kind     := ident                                             // a facet alias bound by `use .. as`
               | package_path                                      // a facet named by path (lib.generic.led_green_0603); a first segment bound by `use .. as` (px.r_2k2_0402) resolves through that binding before the package roots (decision N14-C48)
               | "generic" "." ident                               // a spec (7.3 Quantities); its record is the spec
               | "Supply"                                          // a power source not yet chosen (7.12); record { v, i, ref? } (ref: the return ground when the board has several)
               | any_of
// `part q[6]: fet;` places q[0] .. q[5]. A generic record: `{ r: 2.2kohm +/- 1%, size: 0402 }`; a bound field is `i_sat: >= 1.5A`.

connector_decl := "connector" ident ":" facet_ref "{" "side" ":" enum_value "}"
facet_ref     := (ident | package_path) ["." ident ["(" digits ")"]]  // jst_ph.receptacle(3): variant and position count; xt30.receptacle: a variant with one position count; a final segment naming a variant of the facet before it is that variant (name resolution, not the parser; decision N14-C48)
port_decl     := "port" ident ":" proto_path ["on" (facet_ref | ident)] [port_record] [";"]   // `on <connector name>` binds a declared connector
proto_path    := type_ident ("." ident)*                             // Power.dc.in, I2c.target, Usb.C.sink; a proto takes no "( )" argument
port_record   := "{" (port_field ",")* [port_field] "}"
port_field    := ident ":" value [source_cl]                         // the proto's fields (7.2, 7.6, 7.8): v_oc, v_in, i, i_pulse, inrush, z_src, z_in, capacity, surge, esd, transient
               | "pins" "{" pin_bind ("," pin_bind)* [","] "}"
               | "supply_event" "from" package_path ["@" ident] "[" ident ("," ident)* "]"      // 7.4; a port-body line, not a proto field (decision N14-C45)
pin_bind      := ident ":" (pos | "[" pos ("," pos)* "]")    // one role on one position, or on several joined positions (decision N14-C60)
pos           := digits | ident                              // a position name of the connector facet: 1, a5, a4b9, shell

net_decl      := "net" ident ":" net_type ["edge" band] ["arbitrated_by" (subject_ref | ident)] "{" [member_ref ("," member_ref)* [","]] "}" trailer*   // an empty body only when `series` lines place every pin (v0.5); edge: the required edge rate, documentation (7.3); arbitrated_by: E3, 7.11 (before the body)
net_type      := "push_pull" | "open_drain" | "analog" | "strap" | "inherited"    // inherited: in a module, the net outside the port says the type (7.3, Two sides of one wire)
rail_decl     := "rail" ident "from" (qualified | "[" qualified ("," qualified)* "]") ["arbitrated_by" (subject_ref | qualified)] "{" [member_ref ("," member_ref)* [","]] "}" trailer*
               // one production (decision N14-C110). A list names every feeding path; it is legal when at most one feeding path that is not a `forward` model conducts at each case point (7.3 Conduction paths, rule 5).
               // arbitrated_by: the fallback when no `when`, state or facet `one_of` fact proves that; the named subject then owes the proof. An empty body only when `series` lines place every pin (v0.5, N14-C102).
ref_decl      := "ref" ident ":" ("ground" "{" member_ref ("," member_ref)* [","] "}" | ("chassis" | "pe" | "shield") ";")   // the four reference roles of 7.7 under one head (decision N14-C119)
series_decl   := "series" qualified ("->" series_part "->" qualified)+ ";"          // v0.5 (7.21); each qualified is a declared net
series_part   := indexed ["(" ident "," ident ")"]                                  // pins named in order; required for a polar part
bus_decl      := "bus" ident ":" proto_path record ["except" "[" ident ("," ident)* "]"] [assumed_sfx] ";"   // v0.5 (7.21); on an instance or a bus only `assumed(net_unreachable, ..)` is legal (decision N14-L901)
member_ref    := qualified ["as" qualified ["pull" "(" ("up" | "down") ")"]] ["active_low"]   // u2.pb9 as i2c1.sda; u2.pa10 as usart1.rx pull(up) (7.3 `af`, decision N14-C81); j3.1 (connector position)
unused_decl   := "unused" ident ["{" ident ("," ident)* [","] "}"] ":" ("analog" | "pull_down" | "drive_low") ";"   // the unnetted `signal` pins of one part; with a pin list, exactly those pins (decision N14-C70)
               | "unused" "{" qualified ("," qualified)* [","] "}" ":" "nc" ";"                                     // left unconnected on purpose: a part pin, or a role of a port: of the board (`usb.vbus`; 7.6, decision N14-C82), of an instance, of the module itself (7.3); replaces `no_connect { }` (decision N14-C118)
bond_decl     := "bond" qualified "->" qualified "at" qualified ";"   // 7.7
parasitic_decl := "parasitic" qualified record [source_cl] [";"]
sequence_decl := "sequence" qualified "before" qualified source_cl ";"      // a path names a rail inside an instance, here and in `boot`, `host(..)` and `axis .. on` (7.3)
axis_decl     := "axis" ident ":" "[" ident ("," ident)* "]" ["on" qualified] (";" | "{" gang ("," gang)* [","] "}")   // 7.4 (decision N14-C108); on <connector>: the points name what is mated there
gang          := qualified ":" "[" ident ("," ident)* "]"      // <part>.<state> (a facet `states` entry), or <net>.level with low | high; one value per axis point, in order
power_mode_decl := "power_mode" mode_head+ (record | ";")            // power_mode run { u2: run(sysclk: 170MHz), u3: normal }; several heads share the one map (decision N14-C120)
mode_head     := ident ["(" named_args ")"]                          // a name; the parameter schema of drive, brake, coast, cranking and fault_safe is std.modes (7.3)
boot_decl     := "boot" qualified "{" boot_field ("," boot_field)* [","] "}"     // one per programmable part (decision N14-C112); mode, debug and reset each exactly once (C53117 boot_incomplete; decision N14-C66)
boot_field    := "mode" ":" (boot_row | "[" boot_row ("," boot_row)* "]")
               | "loaded_by" ":" value_src                                   // host(..): the part is configured by another part of the board
               | "debug" ":" (ident ["on" "{" qualified ("," qualified)* "}"] | "none" "(" "because" ":" string ")")   // ident: a key of the part facet's `debug` section (swd, jtag, isp, updi, sdi, uart_loader); on { }: only for a part whose debug pins remap
               | "reset" ":" (qualified | "none")
               | "done" ":" qualified                                        // the pin that reads configuration complete
boot_row      := value_src "->" enum_value ["case" qualified]                // case <axis>.<point>: the row that holds at that point (a switch-selected boot path)
identity_decl := "identity" ":" (value_src | "none" "(" "because" ":" string ")") ";"      // strap(..), otp(..) or fixed; at most one per board; exported in board_netlist (7.3 Board identity)
```

A `power_mode` record maps part to facet power state; a part omitted from a mode is in its only state, and a part with several states omitted from a mode is `unproved: missing_fact <part>.state(<mode>)`. A board with no stateful part writes `power_mode on { }`. A line with no record (`power_mode brake;`, or the one-line drive list) has an empty map; a line with several heads and a record gives every head that map (`power_mode brake coast fault_safe { mcu: run(sysclk: 170MHz), drv: active }`), so a board whose stateful parts hold one state across its drive modes writes them once (7.19 `esc_a`).
Formatting (no grammar change): `lithos fmt` writes one member per line when a member list has more than four members, and orders members as the carry does (driver pins first, then by canonical path), so adding a member is a one-line diff and a re-sort is never a diff.

## Sense chains, plants

```
part_list     := "[" indexed ("," indexed)* "]"
indexed       := ident ["[" digits "]"] ("." ident ["[" digits "]"])*         // a path into an instance: `stage shunt = ch_a.rs;`

sense_chain_decl := "sense_chain" ident ":" type_ident "{" chain_stmt* "}"
chain_stmt    := "stage" ident "=" stage_expr ";"
               | "ref" ident "=" qualified ";"
               | "in_modes" "[" ident ("," ident)* "]" ";"
               | "cal" ":" record ";"                                 // { driver: none | { at: [..], hold: <t> }, zero_current: { window: <n>, mode: <mode>, when: <expr> } } (7.3 Calibration; decision N14-C121)
               | "plant" ident ";"
stage_expr    := indexed | qualified "(" [stage_args] ")" | "none"    // rs[0]; drv.csa(ch: a, gain: register(..)); rc(r: r_fa, c: c_fa); divider(top:, bottom:); mcu.adc1.ch(1); u7.monitor(ch: 1) (7.5 Sense chains)
stage_args    := stage_arg ("," stage_arg)* | expr
stage_arg     := ident ":" (expr | value_src)

plant_decl    := "plant" ident ":" "Plant" "<" unit_symbol ">" "side" "plant" "{" plant_entry* "}"      // 7.13
plant_entry   := "interface" type_ident "=" "[" obs ("," obs)* "]" ";"
               | "input" ident ":" ident ("from" subject_ref "." ident | "at" qualified) ";"
               | "compose" ident "=" subject_ref ("." ident)+ ["#fit=" digits] ";"   // the pin follows the final ident: hematite:arm.rotor.dynamics#fit=2 (decision N14-C48); absent, R26332 fit_unpinned; the line itself is optional, 7.13
               | "electrical" "{" (ident "=" expr ";")* "}"
               | "unmodelled" ident "{" (term ",")* "}"                // term: CANON K34, verbatim (lithos 3 grammar section 7)
               | "valid" ":" record ";"                                // valid: { omega_m: 0[rad/s]..=600[rad/s], temp_amb: board.boundary.temp_amb } (the shared `valid:` key form, lithos 3; R25901 temperature_not_covered)
obs           := ident [":" "class" ident]
```

## Obligation rows

A board's obligation rows are the shared row form (lithos 3; decisions N14-C114, N14-C115), with no cuprite production:

```
require <row_kind> [<subject>]: <claim> [ref .pad | .junction] [source ".."] [proved_by <subject_ref>] [at <grade>];
```

`<row_kind>` is a name of the closed, std-registered set `std.rows` (below), not a grammar terminal; the word after `require` that is in no such set names an ordinary claim (`require budget: ..`). `<claim>` is a predicate over std functions (`off(..)`, `beats(..)`, `i_phase(..)`, `interlocked(..)`), or, where the row kind fixes the quantity of its subject, a bound on it (`<= 100degC`, `0W..=160W`, `margin >= 20ns`). The clauses after the claim may come in any order, each at most once except `at` (lithos grammar rule 7, U15); `at` absent is `proved` (lithos 4.6; decisions N14-L2, N14-S15). `ref` is the one cuprite clause word of a row, legal on `part_temp` only.

| Row kind | Line | Id (CANON K1) | 7.3, 7.5 |
|---|---|---|---|
| `hard_fault` | `require hard_fault: off(<actuator>, ..) within <t> source ".." proved_by <unit>;` | `cuprite:<board>.hard_fault` | CU-B2 row 1 |
| `heartbeat` | `require heartbeat: beats(board.<net>, interval: <= <t>, hold_off: >= <t>) source ".." proved_by <unit>;` | `cuprite:<board>.heartbeat` | CU-B2 row 2 |
| `duty_max` | `require duty_max <chain>: <= board.<chain>.duty_max_allowed proved_by <unit>;` (in a module without `board.`, 7.3) | `cuprite:<board>.duty_max.<chain>` | H1 |
| `progress` | `require progress <name>: on <obs> within <t> [when <expr>] proved_by <unit>;` | `cuprite:<board>.progress.<name>` | H14 |
| `phase_limit` | `require phase_limit: i_phase(<bridge>) <= <i> source ".." proved_by <unit>;` | `cuprite:<board>.<bridge>.phase_limit` | CU-B6 |
| `drive_limit` | `require drive_limit <port>: <band> source "..";` | `cuprite:<board>.drive_limit.<port>` | CU-B3 |
| `part_temp` | `require part_temp <part>: <= <temp> \| <band> [ref .pad \| .junction] source "..";` | `cuprite:<board>.part_temp.<part>` | CU-B4 |
| `dead_time` | `require dead_time [<bridge>]: margin >= <t> source "..";` | `cuprite:<board>.<bridge>.dead_time` (the derived row) | CU-B5, H9 |
| `one_shot` | `require one_shot <inst>: interlocked(<inst>) source ".." proved_by <unit>;` | `cuprite:<board>.one_shot.<inst>` | CU-B7 |
| `loaded` | derived, never written: one per `boot` with `loaded_by: host(..)` | `cuprite:<board>.loaded.<part>` | Power modes and boot |
| `stored` | `require stored <part>.<setting>: == <value> source ".." [proved_by <unit>] [at assumed];` | `cuprite:<board>.stored.<part>.<setting>` | Settings (N14-C150) |


Names a row reads are checked (decision N14-C164 or the number its row carries): the first word of a two-word head `require <w> <subject>:` that is in no row kind above is `R10201 syntax_unexpected` at the word (lithos grammar check 15, which no `std.rows` registry file runs yet; the closed set here is the table), while a one-word head stays a named claim. The `<subject>` of `duty_max`, `drive_limit`, `part_temp`, `dead_time` and `stored` and every bare word of a claim or of the `on` and `when` of a `progress` row (not a word after `.`, a call name, a named-argument key or a claim connective) must be a part, port, instance, net, rail, ref, mode, axis, bus, testpoint or sense chain (or one of its stages) the board declares, or one of `board`, `pcb`, `power_mode`, `mating`, `silicon_rev`, `supply_event`, `switch`; anything else is `R20201 name_unresolved` at the word, never a silent accept. The name of a `progress` row is new and is not resolved. Not checked here, open: the `proved_by` unit (a cross-product id; its absence is `C53905`-style ledger join, CANON K3), the quartzite `observe` side, an unknown sense-chain stage kind, and a hand-written `loaded`.
A bridge-qualified `hard_fault` or `heartbeat` (`require hard_fault <bridge>: ..`) is v0.5 (`C53812 mixed_commit_owner_unsupported` in v0). A cuprite `require` may place `at rss(..)` before `over <axis>` (`.. >= 99.9% at rss(3sigma) over power_mode;`); both orders parse and `lithos fmt` writes `over` first.

Retired spellings, each rewritten by `lithos fmt` and refused with the new line as the fix-it (lithos 3.A; decisions N14-C108 to N14-C121): `ambient { temp: .. }` (`boundary { temp_amb: .. }`); `ground g { .. }` (`ref g: ground { .. }`); `no_connect { .. }` (`unused { .. }: nc;`); `boot { .. }` with no part (`boot <part> { .. }`); `option_bytes(k: v) -> .s` (`register(k, ..) -> .s`); `fixed(.s)` at `boot.mode` (`fixed -> .s`); `debug: .swd on { .. }` (`debug: swd`); `identity: strap([..], levels: [..])` (`strap(.., levels: [..])`); `bridge b: half_bridges(..)` (`inst b = std.half_bridges(..)`); `part p: chopper(..)` (`inst p = std.chopper(..)`); `fault_recovery d: ..` (the `recovery:` argument of the pattern); `bridge_off` (`off(<bridge>)`); `require duty_max <= x` (`require duty_max <chain>: <= x`); `drive_limit p: ..`, `temp_assumed p: ..`, `dead_time margin ..` (the `require` rows above); `cal { .. }` (`cal: { .. };`); `valid { x in r; }` (`valid: { x: r };`); a second `power_mode` production; `rail .. from [..]` as a separate production.

## Test access, layout intent, mechanics, bring-up

```
testpoint_decl := "testpoint" ident ":" "Probe" record                 // { net, class, side, pitch?, bandwidth?, inject? }
refdes_decl   := "refdes" "{" ["by_class" ":" record] [","] ["parts" ":" record] [","] "}"   // class -> prefix string; instance path -> reference string; at most one per board (7.20, N14-C149)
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
system_entry  := port_decl | "board" ident ":" ident ";" | "harness" ident ":" ident ";"      // several lines may name one board or harness subject: each is an instance (7.2, decision N14-C137)
               | mate_system | "slot" ident "{" qualified ("," qualified)* "}"
               | ref_decl | bond_decl | "barrier" ident record | "shield" ident record
               | require_decl | assume_stmt
mate_system   := "mate" [ident ":"] qualified "<->" qualified ["case" qualified] ";"       // 7.2; the label is optional (mate a.j1 <-> b.p3;); case <board>.<axis>.<point>: the point of an `axis .. on <connector>` this mate seats (7.4)
// A system binds whole board and harness subjects: `use cuprite:main_board@b as main_board;` (a subject with no `.name`,
// legal only for a `board` or `harness` line of a `system`; lithos 3 use_decl).
```

Reserved in board scope (never an object name, `C53107 reserved_name`): the row kinds of `std.rows`, `hard_fault`, `heartbeat`, `progress`, `duty_max`, `drive_limit`, `part_temp`, `dead_time`, `phase_limit`, `one_shot`, `loaded`. They are std names, not keywords: the reservation exists so that `Obligation@1` ids parse (CANON K1).

Up: [cuprite index](README.md) | Prev: [7.3 Board model](7_3_board_model.md) | Next: [7.3b Facet files](7_3b_facet_files.md)
