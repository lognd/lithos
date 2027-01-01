# FLUORITE SPECIFICATION (v22) -- part 2 of 3: keywords and grammar, carries, diagnostics, worked examples

Status: current

(Part 1: `FLUORITE_SPEC.md`, sections 0-4. Part 3: `FLUORITE_SPEC_part3.md`, sections 9-13 and appendices.)

## 5. Keywords and grammar

<a id="51-grammar-ebnf"></a>

### 5.1 Grammar (delta)
This section is the fluorite delta over the shared grammar ([lithos 3, consolidated EBNF](../lithos/03_syntax/grammar.ebnf.md)), in the style of cuprite 7.3a (decision N14-F63). Tokens, quantities, bands, distributions (`x +/- d ~ uniform | ~ norm(<k>sigma)`), values, records, lists, calls, `use`, `source`, `carry`, `require`, `policy`, `assume(..)`, `assumed(..)`, the spread `..x`, `drift(..)`, `derived`, `unmodelled` with the CANON K34 `term`, and `test` (3.10) are the shared productions and are not repeated; a fluorite restriction on one of them is a row of the table below and nothing else is. Names used and not defined here (`use_decl`, `policy_block`, `carry_decl`, `require_row`, `test_decl`, `unmodelled`, `value`, `band`, `quantity`, `expr`, `call`, `spread`, `ident`, `int`, `string`) are shared; `src` abbreviates the shared `"source" locator`, and `waiver` the shared `"assumed" "(" slug "," "because" ":" string "," "expires" ":" string ")"`.
Notation: `:=` defines, `|` alternates, `[x]` optional, `x*` zero or more, `x+` one or more, quoted strings are terminals. A group written `(X ",")*` or `(X ",")+` is a comma-separated list whose last comma is optional. A `src` may follow the `}` of any record or element and covers the fields inside that have none (2.1).
```
file           := use_decl* [policy_block] system_decl                     // one system per file; policy keys: waivers, min_grade, affinity_ratio (2.9)
system_decl    := "system" ident "{" boundary_decl medium_decl* demand_decl+ (flownet_decl | thermal_decl | shared_element)+ carry_decl* test_decl* "}"
boundary_decl  := "boundary" "{" (boundary_entry ",")* "}" | "boundary" "from" pkg_row_ref ";"
pkg_row_ref    := "std" "." ident "." ident "@" ident
boundary_entry := "p_ref" ":" quantity src
                | ("temp_amb" | "life" | "absorbed_flux") ":" band src         // absorbed_flux: required by any radiate edge
                | "sinks" ":" "{" (ident ":" band src ",")* "}"             // read as boundary.sinks.<name>
                | "states" ":" "[" state ("," state)* "]"
                | "events" ":" "{" (event ",")* "}"
                | ident ":" band src                                        // continuous axis: <pump>_speed, airflow_<x>
state          := ident | ident ":" "{" (state_field ",")* "}"
state_field    := field_path ":" value                                     // element override: throttle.pos: 0, p1.speed: 0rpm
                | "case" ":" (case_ref | "[" case_ref ("," case_ref)* "]")   // 2.7
                | "holds_for" ":" quantity src
case_ref       := ident "." ident                                          // <obligation alias>.<power_mode>
field_path     := ident "." ident ("." ident)*
event          := ident ":" ident "->" ident "{" field_path ":" value "->" value "within" (quantity | band) src "}"
medium_decl    := "medium" ident ":" "Medium" "from" ident "{" "formulation" ":" formulation ","
                  "implementation" ":" impl_pin "," "valid" ":" "{" "temp" ":" band "," "p" ":" band "}"
                  ["," "composition" ":" band src] [","] "}"
formulation    := ".iapws95" | ".if97" | ".incomp" "(" ident ")"
impl_pin       := ident "(" string ["," "slope" ":" value src] ")"          // coolprop("6.6.0") | table("pao.csv", slope: { rho: .., cp: .., mu: .., p_sat: .. } source "..") | bounds("<set>") (2.6, N14-F78)
demand_decl    := "demand" ident ":" "Demand" "over" "boundary.states" "{" (demand_row ";")+ "}"
demand_row     := "cool" ":" obl_set ["at" node_ref] [bound]                // a bound here is always F51102 limit_restated
                | "hold" ":" obl_set "at" node_set [bound]                  // idem
                | "hold" ":" ("<=" quantity | band) "at" node_set           // authored limit (3.1)
                | "sink" ":" sink_ref [waiver]
                | "flow" ":" (">=" quantity | band) "at" ident
                | "dp" ":" "<=" quantity ["via" ident] [at_eval]
                | "power" ":" "<=" quantity [at_eval]
                | "power" ":" ident "." port_path "at" ident                // <drive_limit alias>.<port> at <pump>
                | "surge" ":" "<=" quantity "over" "boundary.events"
                | "medium" ":" ident
at_eval        := "at" ("wc" | "rss" "(" int "sigma" ")")                   // restriction, table below
obl_set        := ident | ident "." part_ref | ident "[" part_ref ("," part_ref)* "]"
part_ref       := ident ["[" int "]"]                                      // a bare array name means every index
port_path      := ident ("." ident)*
bound          := ("<=" | ">=") quantity | band
sink_ref       := "boundary.temp_amb" | "boundary.sinks." ident | ident "@" node_ref
node_ref       := ident ("." ident)* ["[" int "]"] ("." ident)*            // plate.die, tab, die.u1.junction, k_mech.p.nodes
node_set       := node_ref | "[" node_ref ("," node_ref)* "]"
flownet_decl   := "flownet" ident ":" "Hydraulic" "(" "medium" ":" ident "," "p_kind" ":" (".gauge" | ".absolute") ")"
                  "refines" ident "{" chain ";" (require_row ";")* [unmodelled] "}"   // require <name>: <expr> (3.2): npsh_a(..), velocity(..), subcooling(..), dp(a -> b [via e]), <valve>.cv_required, <valve>.choked
chain          := chain_item ("->" chain_item)* "->" ident                  // closes on the Tank's name
chain_item     := element_decl | ident ":" "Join" | ident ":" "Split" | ident "." ("hot" | "cold")
                | "[" chain_branch ("," chain_branch)* "]" [share_clause]
chain_branch   := chain_item ("->" chain_item)*
shared_element := element_decl ";"                                          // system scope: Exchanger2 only
element_decl   := ident ":" kind "{" [spread ","] (element_field ",")* "}" [src]   // spread: ..<element of the same kind> (2.2)
kind           := "Tank" | "Pipe" | "Valve" | "CheckValve" | "Pump" | "Exchanger" | "Exchanger2" | "Mixer" | "Meter"
element_field  := ident ":" value [src]                                    // the kind's keys (2.2); passage, dp, ua, sizing, positions are record values
                | "shaft" ":" subject "." port_path                         // subject: the shared carry subject id
                | "fittings" ":" "[" fitting ("," fitting)* "]"
                | "heat" ":" ("wall" "->" "out" | "out" "->" "wall")
                | "sides" ":" "{" "hot" ":" ident "," "cold" ":" ident "}"
fitting        := ident ["*" int]                                           // std.fittings row word: elbow90 * 4, tee_run, air_vent
share_clause   := "share" ".equal" ["coupling" ".common_shaft"
                | "controlled_by" subject "in_modes" "[" ident ("," ident)* "]"]   // neither: F50606 share_unowned
thermal_decl   := "thermal" ident ["refines" ident] "{" (node_decl ";")* (isolate ";")* (tstmt ";")* [unmodelled] "}"   // no tstmt: F51401 thermal_chain_unsunk
node_decl      := "node" ident ["{" node_field ("," node_field)* "}"]
node_field     := ("c" | "q" | "heat_gain") ":" band src                    // heat_gain: required on a node of a cold net (3.3)
isolate        := "assume" "(" "thermally_isolated" "," "nodes" ":" "[" node_ref ("," node_ref)+ "]" "," "because" ":" string "," "expires" ":" string ")"   // 2.4
tstmt          := titem ("->" titem)+ | ident "=" sink_ref
titem          := obl_set | node_ref | sink_ref | tedge_call
tedge_call     := ("g" | "r") "(" (band src | call) ["," "valid" ":" edge_box] ["," "fit_gen" ":" int] ["," waiver] ")"   // g in [W/K], r in [K/W] (2.4); call: std.jedec.theta_ja("<package>")
                | "convect" "(" "area" ":" band ["," "of" ":" surface_ref] "," "h" ":" (band src | "natural" "(" row_ref "," "l" ":" quantity ")") "," "valid" ":" edge_box ")"   // natural: 2.4, N14-F77; its box is a d_temp box
                | "radiate" "(" "area" ":" band ["," "of" ":" surface_ref] "," "emissivity" ":" band "," "view" ":" band src "," "to" ":" "boundary.temp_amb" ")"
edge_box       := "{" ("d_temp" ":" band | "airflow" ":" "boundary" "." ident) ["," "p" ":" band] "}"
surface_ref    := surface_path | "[" surface_path ("," surface_path)* "]"   // 2.4 Surface binding; above the export: F51409 area_exceeds_surface
surface_path   := ident "." ident ["." ident]                               // <MassProps@1 alias>.<part>[.<Plane datum>]
```
Restrictions on shared forms. A shared form not listed is admitted whole. The local copies of `use_decl`, `source`, `carry_decl` and the value forms that this section carried before N14-F63 were narrower than lithos 3 by staleness, not by decision, and are gone.
| Shared form | fluorite admits | Rule |
|---|---|---|
| evaluation clause `at wc`, `at rss(<k>sigma)`, `at q(p)` | `at wc` and `at rss(<k>sigma)`, on a `dp` or `power: <= <W>` row only | 3.1; no `hard_limit` field in v0 (CUT-FL-5, F-D91) |
| grade clause `at <grade>` | on no fluorite row; the minimum of an inline row is `min_grade` (`policy`, `[policy]`) | 3.1, 2.9 |
| `require` clauses `over`, `evidence`, `proved_by`, `proves`, `given`, either `at` | none on a flownet `require`: a name and a claim | 3.2; the cross-product rows are `cool`, `hold` and `power` |
| `assume(<slug>, ..);` statement | `thermally_isolated` with `nodes: [..]`, inside a `thermal` net | 2.4 |
| `assumed(<slug>, ..)` suffix | the slugs of 2.9 at the sites their rules name; `nodes:` never (`R10201 syntax_unexpected`) | 2.9 |
| spread `..x` | first entry of an element body (2.2) and of `policy` | 2.2 |
| `carry` | the shared form; a system declares `instruments`, `<pump>.dynamics` and producer carries (`derived feldspar.<pack>..`) | elaboration, below |
| `policy { .. }` | keys `waivers`, `min_grade`, `affinity_ratio`; one block, before `system` | 2.9 |
| file | exactly one `system` | 2.1 |

Elaboration rules the grammar leaves to name resolution:
- In a `tstmt`, a `node_ref` of the form `a.b` is an edge when it names a `Conductances@1` path of an imported alias (`k_mech.die_to_plate`), an exchanger's `ua` (`plate.ua`) or a part's `theta_jp` (`u1.theta_jp`); otherwise it is a node (`plate.wall`). An `ident` that is an alias of an imported `Obligation@1` set, or an `obl_set` form of one, is a source set.
- A `tstmt` alternates node, edge, node; a source set may only open a statement and is followed by a node or an edge; two adjacent nodes are `F51403 thermal_edge_missing`; two adjacent edges are a parse error.
- A bare `ident` in node position must be a `node` declared in the same net; anything else is the kernel refusal `R20201 name_unresolved` naming it (a misspelt node never becomes a new node). Element ports (`plate.wall`), flownet nodes (`<flownet>@<node>`), sinks, the interior `nodes` of a path and the derived per-part and `<edge>.in` nodes need no declaration.
- A `use` line without `as` binds the last segment of its path as the alias (`use std.media.water;` binds `water`); a `use` through which the file reads a package row of origin `.assumed` ends in `assumed` (`use std.media.water assumed;`, lithos 3.6, `R26347 assumed_import_unmarked`).
- A `carry` named `<pump>.dynamics` exports `Dynamics@1` at `fluorite:<system>.<pump>.dynamics`; the right side is `pump_dynamics(<flownet>.<pump>)`. `thermal_result`, `pressure_envelope` (when a flownet exists) and `surge_cases` (when `boundary.events` exists) are exported by every system without a declaration.
- A pressure-difference observable in a `require` row is `dp(<a> -> <b>)`, or `dp(<a> -> <b> via <element>)` when two or more paths join the points (`F50206 path_ambiguous` otherwise).
- A `Valve` opening per state is `positions: { <state>: <fraction>, .. } source ".."` or a state override `<valve>.pos`; a state with neither is `F52501 required_field_missing`.

### 5.2 Keyword table
N = guess from the word alone by a reader with no thermal knowledge (pass, weak, fail); V = reaction of a practising thermal-fluids engineer; collision = another lithos meaning.
| Word | Meaning | N | V | Collision | Ruling |
|---|---|---|---|---|---|
| `system` | the fluorite unit | pass | fine | cuprite `system` (a mates container): different file, same everyday sense | keep |
| `boundary` | environment and case-axis record | pass | fine | hematite `boundary`, same meaning | keep |
| `p_ref`, `temp_amb`, `life`, `states`, `events` | as named | pass | fine | `t_` means time only | keep |
| `medium` | the fluid | weak | fine | none | keep; glossary |
| `formulation`, `implementation`, `valid` | property source, pinned producer, domain box | pass | fine | `valid` box as cuprite | keep |
| `demand` | what the system must do | pass | fine (trade word "duty point"; `duty` is PWM in lithos) | none | keep |
| `cool:` | keep these parts at or under their assumed temperature | pass | fine | none | keep |
| `hold:` | keep these nodes inside a bound (authored, or a hematite `part_temp` band) | pass | fine | quartzite `hold` in a rate contract (different block) | keep |
| `sink:` | where the heat ends up | fail (reads as the heatsink part; glossary) | fine | "heatsink" part: a sink is a temperature, a heatsink is an element or edge (glossary) | keep |
| `flow`, `dp`, `power`, `surge`, `medium` rows | as named | pass (`dp` weak: glossed "pressure difference") | fine | none | keep |
| `flownet` | the hydraulic implementation | pass | fine | none | keep |
| `refines` | the implementation meets the specification | pass | fine | kernel relation (same meaning) | keep |
| `Tank`, `Pipe`, `Valve`, `CheckValve`, `Pump`, `Mixer`, `Meter`, `Join`, `Split` | elements and junctions | pass | fine | none | keep |
| `Exchanger`, `Exchanger2` | heat exchanger with one fluid side and a wall; with two fluid sides | pass / weak (glossed "two fluid sides") | expects "HX"; accepts | none | keep |
| `passage:` | wetted length and flow area used by the surge laws | pass | fine | none | keep |
| `sizing:` | a pump with no part yet | pass | fine | none | keep |
| `curve`, `speed`, `shaft`, `inertia` | pump fields | pass | fine | none | keep |
| `rise` | elevation change | weak (the prose also says temperature rise; glossary) | fine | none | keep |
| `fittings`, `rating`, `roughness`, `d_inner`, `length`, `wave_speed` | pipe fields | pass | fine | none | keep |
| `cv`, `kv`, `fl`, `xt` | valve coefficients | fail | required | none | keep; glossary; kinds refuse a swap |
| `fd`, `size` | valve style modifier (IEC 60534-2-1) and nominal size, read by the Reynolds-number check (3.2) | fail / pass | standard | none | keep; glossary |
| `characteristic`, `rangeability`, `positions` | valve | weak / fail / pass | standard | none | keep; glossary |
| `ua`, `area`, `fouling`, `heat:` | exchanger | fail / pass / pass / pass | standard | none | keep; glossary |
| `direction: .forward | .either | .zero_flow_ok` | admitted flow sign | pass | fine | none | keep |
| `regime: .worst_case` | take both friction branches | weak | fine | none | keep; glossary |
| `require <name>: <claim>;` in a `flownet` | an implementation-side physics limit (3.2) | pass | fine | kernel `require` (same meaning) | kernel form; replaces `rule` (N14-F64) |
| `npsh_a`, `npsh_r`, `subcooling`, `velocity`, `cv_required`, `choked` | claim functions of a flownet `require` | fail / fail / weak / pass / pass / pass | standard | none | keep; glossary |
| `thermal` | a heat net | pass | fine | none | keep |
| `node` | a named thermal node | pass | fine | kernel node (same sense) | keep |
| `g(..)`, `r(..)` | a sourced edge written as a conductance or as a thermal resistance | weak | fine; datasheets print K/W | none | keep both; the unit at the call (`[W/K]`, `[K/W]`) disambiguates and a swap is refused with the fix-it |
| `of:` | the body surface an `area` lies on (2.4, Surface binding) | pass | fine | none | keep |
| `convect(..)`, `radiate(..)` | film and radiation edges | pass | fine | none | keep |
| `valid: { d_temp: .. }` | the box an `h` or `g` band holds over | pass | fine | none | keep |
| `holds_for` | how long a no-flow state is tolerated | pass | fine | none | keep |
| `sinks: { <name>: .. }` | further sink temperatures (facility water, a chiller outlet) | pass (follows `sink:`) | fine | none | keep |
| `absorbed_flux` | radiation a surface absorbs from sun or a hotter neighbour, per area | pass | says "absorbed irradiance"; accepts | none | keep |
| `sink_capacity` | capacity rate of the stream a rejector gives its heat to | weak (glossary) | says "C_min side"; accepts | none | keep |
| `heat_gain` | heat an element, or all the nodes of a cold thermal net together, takes from warmer surroundings, in W (required on every element of a loop that can run below `temp_amb` and in a `node` record of a cold net, 3.3) | pass | fine | not `gain` (an `unmodelled` term kind) | keep |
| `view` | view factor of a radiating surface | weak (glossary) | standard | lithos `view` verb (a CLI word, never in source) | keep |
| `measures: .flow | .pressure | .temp` | what a meter reads | pass | fine | none | keep |
| `slope` | bound on a tabulated property's change per kelvin | weak (glossary) | fine | none | keep |
| `<alias>.rest` | the board's remaining heat: `bounds.board_heat[<mode>]` less the alias's rows, lower value 0, upper value `board_heat.hi` less the rows' `heat.hi` (2.4) | weak (glossary) | fine | a cuprite part named `rest` is written `<alias>[rest]` | keep |
| `table(..)`, `coolprop(..)` | medium implementations: a supplier property table with slope bounds; the pinned CoolProp producer (2.6) | pass | fine | none | keep |
| `case: ta.run` (state key) | the `power_mode` of an imported board this state runs | pass | fine | kernel `case <axis>.<point>` (same meaning) | kernel word; replaces the `cases { .. }` clause and the `<alias>: <mode>` key (N14-F67) |
| `policy { waivers: 2 }` | file-level ceilings | pass | fine | kernel `policy` | kernel form (N14-F68) |
| `share .equal`, `coupling .common_shaft`, `controlled_by`, `in_modes` | parallel pumps | pass | fine | quartzite `in_modes` (same sense: the modes a fact holds in) | keep |
| `within` | an event's duration | pass | fine | kernel `within` (inside a bound) | keep |
| `use .. as`, `carry .. role value` | kernel forms | pass | fine | kernel | keep |
| `derived std.pumps.band(..)` | a locked producer or package read | weak | fine | kernel `derived` | keep |
| `assumed(<slug>, because:, expires:)` suffix, `assume(thermally_isolated, nodes:, ..);` statement | counted waiver | pass | fine | kernel | keep; kernel forms |
| `drift(a ..= b over boundary.life)` | a value that drifts over service life | pass | fine | none | keep |
| `air_vent`, `elbow90`, `tee_run` | fitting rows | pass | fine | none | keep (package words) |
| `.iso9906_2b` | pump acceptance grade | fail | expected | none | keep (package word); glossary |
| `proved(bound)`, `unproved: trace`, `refuted(..)` | outcomes | weak | fine | kernel | keep |
Retired spellings (never accepted): `duty` (now `demand`), `remove:` (`cool:`), `column:` (`passage:`), `Hx` and `Hx2` (`Exchanger`, `Exchanger2`), `t_amb` (`temp_amb`), `t_assumed` (then `temp_assumed`, now cuprite's `part_temp`), pump `demand:` (`sizing:`), `.stagnant_ok` (`.zero_flow_ok`); by this revision (lithos 3.A rows): flownet `rule` (`require`), the `cases { <mode>: <state> }` clause and the `<alias>: <mode>` state key (`case: <alias>.<mode>`), the statement `assumed(thermally_isolated, ..);` (`assume(..)`), cuprite's `temp_assumed` (`part_temp`), `delta(<q>)` (the plain literal). fluorite never spells `carries` in source; the kernel keyword is `carry`.

### 5.3 Domain words that stay jargon
`npsh`, `cv`/`kv`, `fd`, `ua`, epsilon-NTU, Colebrook, Joukowsky, ISO 9906 grade, IAPWS-95 and IF97, `fouling`, `rangeability`, `choked`, `subcooling`, affinity laws. Each has a glossary line (Appendix B) and a unit at the call; renaming a trade quantity would cost the practising engineer more than the gloss costs the newcomer.

---

## 6. Carries and kernel integration

### 6.1 Edge table (CANON K4, K43, K61-K68; roles v | i | p)
| Edge | Carry (schema) | Role | Owner / producer | Hash and `computed_from` |
|---|---|---|---|---|
| cuprite -> fluorite | `part_temp.<part>` (`Obligation@1`, the row cuprite writes `require part_temp <part>: <= <limit> ref .pad | .junction ..`; text `temp(<part>) <= <limit.hi>`; `bounds: { limit, heat: { <power_mode>: Band<W>, .. }, board_heat: { <power_mode>: Band<W>, .. }, ambient, ref: .pad | .junction [, theta_jp] }`; `named_carries: []`) | i | cuprite | `expr_hash` per the CANON K8 map rule (every `bounds` entry the text does not inline enters `expr_hash` as the hash of its canonical form), so a changed `heat` republishes the row (CANON K61) |
| cuprite -> fluorite | `drive_limit.<port>` (`Obligation@1`; text `shaft_power(<port>) <= <limit.hi>`; `bounds: { limit }`) | i | cuprite | CANON K8 |
| fluorite -> cuprite | `Proof@1 thermal_intent` per row, id `fluorite:<system>.proof.thermal_intent.<keyword>.<arg>` | p | fluorite | `proves` = row `expr_hash`; `method` per the 2.10 table; `leaves` = every leaf below `proved` read outside a carry (inline facts, package rows, waivers, hypotheses); `inputs` = `<carry id>@<hash>` of every carry read, each with the sorted field paths read (an obligation row as `<id>@<expr_hash>`); outcome per 3.4 (CANON K8, decision N14-L59) |
| hematite -> fluorite | `conductances` (`Conductances@1`, schema and producer hematite, CANON K44); fluorite reads `g`, `bound`, `nodes`, `from`, `to`, `valid`, `hypotheses` and restates no field | v | hematite | hematite's rule: `[cuprite:<board>@<rev>.board_mech]` when a bulk segment reads the board's `k_z`, else `[]` |
| hematite -> fluorite | `mass_props` (`MassProps@1`: `mass`, `c: Band<J/K>`, `valid: { temp }`, `surface: { area, faces }`, ..); fluorite reads `c` (3.3, Capacitance) and, through an `of:` argument, `surface.area.hi` and `surface.faces.<datum>.hi` (2.4, Surface binding; hematite decision N14-H56) | v | hematite (producer feldspar) | `computed_from = [<body>]` (CANON K41) |
| hematite -> fluorite | `part_temp.<part>` (`Obligation@1`; text `temp(<part>) within <lo>..=<hi>`; `bounds: { limit }` two-sided; `named_carries: []`; `proved_by fluorite:<system>`) | i | hematite | CANON K8, K45 |
| fluorite -> hematite | `Proof@1 thermal_intent` on each `part_temp.<part>` row | p | fluorite | refuted `H52401 part_temp_refuted` (emitter fluorite), absent `H52402 part_temp_unproved` (kernel ledger join) |
| fluorite -> hematite | `surge_cases` (`SurgeCases@1`: per event and element of its two surge columns (3.8; the event's own element and a `Tank` have no entry) `{ p_hi, p_lo, marker: proved(bound) \| simulated \| unbounded }`; an element and event whose bound is not proved (3.8) has the entry `{ marker: unbounded }` with no `p_hi`, `p_lo` and no `leaf_grades`: a hematite load case that reads it leaves each row over that case `unproved: missing_evidence` (note `surge_unbounded <element>.<event>`; a path naming no entry of the carry is `R20201 name_unresolved`), and the `surge` row that left it open refuses the release, 2.9), `pressure_envelope` (`PressureEnvelope@1`: per wetted element `{ p: Band }` over states); both record `leaf_grades` per element field, as every inline-derived carry does (lithos 4.8, CANON K8): the leaves the pressure was computed from (2.10), for a `simulated` entry the trace among them (class `model`); a trace sets `simulated` only where it supplies the entry (3.8) | v | fluorite | `computed_from` = `PropertyEnvelope@1`, the operating-point record (`NetworkOp@1` or the inline record), `Trace@1` (CANON K63) |
| fluorite -> hematite (views only) | `thermal_result` (`ThermalResult@1`: per state `{ nodes: {id: Band<degC>}, edges: {id: Band<W>}, sens: {(node, edge): dT/dg} }`) | v | fluorite | `computed_from` = every carry the nets read; never a hematite proof input or `evidence` (`H51101 fea_in_proof`) |
| fluorite -> cuprite | `<pump>.dynamics` (`Dynamics@1` at `fluorite:<system>.<pump>.dynamics#fit=<n>`: `load_torque(omega): Band<N*m>`, `inertia: Band<kg*m^2>`, `valid { omega }`, `unmodelled`, `#fit` chain) | v | fluorite; fits by `lithos identify` | `computed_from` = the `std.pumps` row, `PropertyEnvelope@1` (density), the current `Fit@1` (CANON K64) |
| fluorite -> quartzite | `instruments` (`Instruments@1`: per `Meter` `{ name, measures, accuracy, node }`) | v | fluorite | `computed_from: []` (authored) |
| fluorite -> quartzite | `speed_sync` (`Obligation@1`, id `fluorite:<system>.speed_sync.<flownet>.<pump>`, one per parallel list) | i | fluorite | CANON K8, K65 |
| quartzite -> fluorite | `Proof@1` on `speed_sync` | p | quartzite | refuted `F50607 speed_sync_refuted` (emitter quartzite), absent `F50608 speed_sync_unproved` (kernel ledger join) |
| feldspar -> fluorite | `property_envelope` (`PropertyEnvelope@1`), `network_op` (`NetworkOp@1`), `trace` (`Trace@1`), `cfd_result` (`CfdResult@1`); `electrothermal_op` is v0.5 | v (producer) | feldspar packs via `lithos derive`; checkers per 4.6 | request-hashed; `engine_hash` (CANON K20) |
| std packages -> fluorite | `std.media`, `std.pumps`, `std.fittings` (K rows and the `correlations` table), `std.meters` (vocabulary), `std.valves`, `std.jedec`, `std.faults.fluorite`, `std.sites` rows | package rows | magnetite packages, pinned by hash | rows enter `canonical_body` as `(package@hash, row_id)`; `R25902 capability_expired`, `R25903 row_without_source` |
| bench -> fluorite | `bench_result` (`TestResult@2` with `Trace@1`) | v (measured) | bench runner | CANON K8 |
| lithos identify -> fluorite | `fit` (`Fit@1`) on element, edge and pump `dynamics` subjects | v | owner fluorite | CANON K8 `fit` row |
| lithos CLI | `bench_procedure` | not a carry | lithos CLI | a generated document |
Deleted or never present: `fluorite -> cuprite: shaft_power` (shaft power is proved against `drive_limit`); `cuprite -> fluorite: thermal_load` (cuprite-internal; its content reaches fluorite as `bounds.heat`); a direct `fluorite -> quartzite: dynamics` edge (cuprite composes `Dynamics@1` by name, CANON K4).

### 6.2 Cycle check (CANON K36)
`thermal_result`, `surge_cases`, `pressure_envelope`, `dynamics` and `instruments` list `computed_from`. The only inbound v carries are hematite's `conductances` and `mass_props` and producer carries; cuprite reads only proofs (p) and `dynamics` (v), whose `computed_from` never names a cuprite carry (the pump band is package data; the obligation rows are i). No strongly connected component can form: cuprite -> fluorite is i only; fluorite -> cuprite is p plus one v that depends on no cuprite carry. The electro-thermal loop (dissipation depends on temperature) is broken by cuprite's `part_temp` row, an authored intent; the shaft-power loop (motor losses heat the same loop) by `drive_limit`. A cycle that does form (an authored mistake) is `R26205 carry_cycle`; a v carry exported without `computed_from` is `R26337 computed_from_missing`.

### 6.3 Subjects and ids (CANON K1, K60)
- `fluorite:<system>`: the unit, unrevisioned; a `use fluorite:<system>.<carry>` line pins by ledger generation.
- `fluorite:<system>.<element>` and `fluorite:<system>.<edge>`: `Fit@1` landing subjects, read as `..#fit=<n>`; the `Fit@1` carry id is `<subject>.fit`. Edge names: an authored edge's subject segment is its two node names joined by `__` (`hs__temp_amb`; a sink is spelled `temp_amb` or `<flownet>.<node>`); a second edge between the same two nodes in source order takes `__2`, then `__3` (`wall__temp_amb__2` for the `radiate` edge beside a `convect` edge).
- `fluorite:<system>.<pump>.dynamics#fit=<n>`: the dynamics subject.
- Proof ids: `fluorite:<system>.proof.thermal_intent.<keyword>.<arg>` with `<keyword>` in `part_temp | drive_limit` and `<arg>` the part reference with its index (`q[0]`), the port path with its dots (`motor_a.port`) or the hematite part name; when two rows proved by this system would share an id, the id gains `<owner product>.<owner subject>[@<rev>]` before `<keyword>` (`fluorite:<system>.proof.thermal_intent.cuprite.esc_a.part_temp.u1`, CANON K1 N14-L27; a cuprite part and a hematite part of one name now meet this rule, both keywords being `part_temp`); `fluorite:<system>.proof.<name>` for a proof on a term.
- The fluorite obligation id: `fluorite:<system>.speed_sync.<flownet>.<pump>` (keyword `speed_sync`, `<arg>` the flownet and the first pump of the parallel list in source order, 3.9).
- Ledger names of inline rows (not carries): a demand row is `<demand>.<keyword>` for the first row of that keyword in the demand and `<demand>.<keyword>__2`, `__3` for later ones in source order (the edge convention above; `keep_cool.cool__2` in 8.2); a flownet `require` row is `<flownet>.<name>` (`primary.npsh`); an implicit rule is `<flownet>.<rule>(<element>)` (`primary.rating(supply)`). `lithos why`, `F52010 row_unproved` and the release report use these names.
- No other `#key=` exists.

### 6.4 Hashing of fluorite exports (CANON K8, K63)
`ThermalResult@1`, `SurgeCases@1`, `PressureEnvelope@1`, `Instruments@1` and fluorite's `Dynamics@1` are v rows under the CANON K8 hash rule: `hash = sha256(len_prefixed(type@schema, canonical_body, sorted(computed_from hashes)))`, `canonical_body` the JCS canonical JSON of the parsed carry with exact decimals. The fluorite compiler writes `computed_from` as every carry the system read (`Conductances@1`, `MassProps@1`, `PropertyEnvelope@1`, `NetworkOp@1`, `Trace@1`, the current `Fit@1` of any element it reads); package rows enter `canonical_body` by `(package@hash, row_id)`; obligation rows are i and may be listed (no in-edges, never a cycle). `Instruments@1` is authored: `computed_from: []`.

---

## 7. Diagnostics
Severity: `error` (static refusal), `report` (printed; the row stays `unproved`), `refuted` (witness printed). Layer: the compiler pass or product that emits it. `<..>` are filled by the emitter. Every code has one conformance case (`CARDS.md`; CANON K3: the emitter's suite holds it). Numbers never move; retired numbers are never reused.

### 7.1 fluorite codes
| Code slug | Message template | Sev | Layer / emitter | Tier |
|---|---|---|---|---|
| `F10001 construct_outside_tier` | "`<construct>` is fluorite `<tier>`; this workspace pins fluorite `<tier0>`" | error | parse/tier, fluorite | v0 |
| `F50201 flow_reference_missing` | "`<value>` is a standard volumetric flow with no reference conditions; declare them or give mass flow" | error | kinds, fluorite | v0 |
| `F50202 gauge_reference_missing` | "flownet `<n>` is gauge and `boundary` has no `p_ref`; add `p_ref: <absolute pressure> source ".."` or write `p_kind: .absolute`" | error | boundary, fluorite | v0 |
| `F50203 datum_element_missing` | "flownet `<n>` has no `Tank`; nothing fixes elevation zero or the pressure reference; start and end the chain at a `Tank` (a sealed loop's expansion vessel)" | error | topology, fluorite | v0 |
| `F50204 chain_open` | "flownet `<n>` does not return to `<tank>`; an open end has no boundary condition; end the chain with `-> <tank>`" | error | topology, fluorite | v0 |
| `F50205 elevation_not_closed` | "the `rise` values of `<n>` sum to `<band>`, which excludes zero; a loop returns to its start height: check the sign of each `rise`" | error | topology, fluorite | v0 |
| `F50206 path_ambiguous` | "`dp(<a> -> <b>)` has `<k>` paths; write `via <element>`" | error | topology, fluorite | v0 |
| `F50207 high_point_unvented` | "`<pipe>` tops at `<z>` with no `air_vent`; add it or `assumed(high_point_vented, ..)`" | error | topology, fluorite | v0 |
| `F50301 regime_undecided` | "Re of `<pipe>` is `<band>` across the transition at `<state>`; write `regime: .worst_case` or narrow the state (the fix-it inserts `regime: .worst_case`)" | error | hydraulic, fluorite | v0 |
| `F50302 flow_reversal_undeclared` | "flow through `<e>` is `<band>` at `<state>`, outside its `direction: <word>`; write `direction: .either` if reverse flow is intended, else add a `CheckValve` or a `share` clause" | error | hydraulic, fluorite | v0 |
| `F50303 phase_kind_mismatch` | "node `<node>` can be `<kind>` at `<state>` (box `<p>`, `<t>`), outside `<e>` `accepts`; narrow `<medium>.valid` or the states until the box stays `.liquid`, or raise the node pressure" | error | phase, fluorite | v0 |
| `F50304 mach_exceeds_incompressible` | "gas flow at `<e>` reaches Mach `<band>` at `<state>`, above the low-Mach hypothesis" | error | hydraulic, fluorite | v0.5 (gas media) |
| `F50401 correlation_out_of_range` | "`<row or edge>` is valid over `<box>`; the proved `<Re \| Pr \| d_temp \| airflow \| speed ratio \| temp>` is `<band>` at `<state>`; source a band valid over the proved range, or change the design so the range falls inside the box" | error | correlations, fluorite | v0 |
| `F50501 pump_curve_nominal` | "`<pump>` has a nominal curve or a point `sizing`; give a grade, a band, or a bounded `sizing`" | error | pumps, fluorite | v0 |
| `F50502 shaft_port_unbound` | "`drive_limit <port>` is imported but no `Pump` writes `shaft: <port>`" or "`<pump>.shaft` names `<port>`, which has no imported `drive_limit` row" | error | pumps, fluorite | v0 |
| `F50601 op_point_not_unique` | "no unique operating point is proved for `<n>` at `<state>` (reason: `head_not_falling`): the pump `<pump>` is stopped beside a running one or its row `<row>` does not fall strictly to zero head; choose a row whose band falls, or run every pump of the cycle in `<state>`" | error | operating point, fluorite | v0 |
| `F50602 no_steady_state` | "state `<s>` has no fixed point (inline or a `network_op` carry) and no usable `holds_for` (reason: `<no_capacitance \| no_passage \| step_unpriced \| net_not_chain \| hold_chained \| no_flow>`); give the state a fixed point, a `holds_for`, an authored `node { c: .. }`, a pump `passage`, or a `trace` carry (`no_flow`: a `holds_for` on that state, or, where its `Q_in.hi` is 0, a state in which a pump runs, 3.7)" | error | states, fluorite | v0 |
| `F50603 event_unbounded` | "event `<e>`: `<hypothesis>` failed at `<element>`; entries no law proved stay `marker: unbounded` (fluorite 3.8); add what the hypothesis names (3.8; nothing for `no reverse flow`) or a `trace` carry that supplies them" | report | events, fluorite | v0 |
| `F50604 event_from_two_phase` | "event `<e>`: the downsurge bound reaches vapour pressure at `<node>` (`<p>`); this is a bound, not a prediction, and `surge` and the `rating` rules of both columns read `unproved: bound(<row>)`; slow the event (`within`) or raise the static pressure (a valve event only: no v0 law proves a pump trip, 3.8), or add a `trace` carry (a trace that supplies the entries closes those rows, fluorite 3.8; a hematite strength row over the traced entry does not release, hematite 14.4)" | report | events, fluorite | v0 |
| `F50605 trace_discretisation_unconverged` | "`<trace>` rerun with `2n` nodes moves `<obs>` by `<d>` > `grid_tol` `<tol>`; raise `nodes`" | error | producer check, fluorite | v0 |
| `F50606 share_unowned` | "parallel pumps `<set>` have `share` with neither `coupling` nor `controlled_by`; add `coupling .common_shaft` or `controlled_by quartzite:<program> in_modes [..]`" | error | pumps, fluorite | v0 |
| `F50607 speed_sync_refuted` | "`<program>` breaks `<row>` in mode `<m>` (`split_port`): the speed inputs of `<pumps>` are not driven from one port live in `<m>`; drive every listed speed input from one port in every listed mode"; or "`<program>` breaks `<row>` in mode `<m>` (`unlisted_mode`): `<m>` is not in `in_modes [..]` and drives `<pump>`; write the driving task (if not `background`) in the `stops [..]` of `<m>` (its port keeps its last duty there, quartzite 20.6), or add `<m>` to `in_modes`" | refuted | owner fluorite; emitter quartzite (prover) | v0 |
| `F50608 speed_sync_unproved` | "`fluorite:<system>.speed_sync.<flownet>.<pump>` has no `proved` or `refuted` proof from `<program>` (`<what>`); build `<program>` so it publishes the proof" | error | owner fluorite; emitter kernel ledger join | v0 |
| `F50801 medium_without_mixer` | "`<m1>` meets `<m2>` at `<node>` with no `Mixer`; add a `Mixer` at `<node>`" | error | media, fluorite | v0 |
| `F50901 moist_air_pressure_missing` | "moist-air use `<use>` has no pressure for its psychrometric state" | error | media, fluorite | v0.5 (psychrometrics) |
| `F50902 barometric_pressure_missing` | "`<use>` needs barometric pressure and `boundary` has no `p_ref`" | error | boundary, fluorite | v0 |
| `F51001 table_without_bound` | "`<row>` is a table with no derivative bound; add `slope: { rho: <band>, cp: <band>, mu: <band>, p_sat: <band> } source ".."` to the `table(..)` call, or use `coolprop(..)`" | error | media, fluorite | v0 |
| `F51002 property_error` | "`<property>(<p>, <t>)` returned `<error>` for `<medium>` at `<state>`; narrow `<medium>.valid` away from the point or change `formulation`" | error | media, fluorite | v0 |
| `F51102 limit_restated` | "`<row>` writes a temperature limit for `<part>`, which has an imported `part_temp` row; the bound lives in `<cuprite \| hematite>`: delete it here (`cool: <alias> at <node>;`) or change it there" | error | demand, fluorite | v0 |
| `F51103 ambient_uncovered` | "`boundary.temp_amb` `<band>` does not cover `<board>` `ambient` `<band>`; widen it where the medium admits, or `assumed(ambient_uncovered, ..)` on `sink`" (`<board>` `ambient` is the band the board writes as `boundary.temp_amb`) | error | exchange, fluorite | v0 |
| `F51201 theta_ja_unwaived` | "edge `<e>` (`g` or `r`) is sourced from a JEDEC `theta_ja`; it describes a test board, not this assembly; source the edge from this assembly, or add `assumed(theta_ja_unwaived, ..)` to the edge" | error | thermal, fluorite | v0 |
| `F51301 fouling_missing` | "`<ex>` has no `fouling`; write a value, a `drift(..)`, or `0 .. assumed(fouling_zero, ..)`" | error | exchangers, fluorite | v0 |
| `F51401 thermal_chain_unsunk` | "thermal net `<t>` has no sink; end a chain at `boundary.temp_amb`, `boundary.sinks.<name>` or `<flownet>@<node>`" | error | thermal, fluorite | v0 |
| `F51402 heat_direction` | "`<t>` crosses `<ex>.ua` against its `heat: <dir>`; reverse the chain or the element's `heat:` word" | error | thermal, fluorite | v0 |
| `F51403 thermal_edge_missing` | "`<a>` and `<b>` are adjacent in `<t>` with no edge; write an edge between them: `g(..)`, `r(..)`, `convect(..)`, `radiate(..)`, `<k>.<path>` (`<k>` the `Conductances@1` alias), `<ex>.ua` or `<part>.theta_jp`" | error | thermal, fluorite | v0 |
| `F51404 thermal_reference_mismatch` | "`<part>` is junction-referenced (`bounds.ref: .junction`) and `<t>` has no `<part>.theta_jp` edge" | error | thermal, fluorite | v0 |
| `F51405 sink_path_unguaranteed` | "node `<node>` carries heat and has no path of `.lo > 0` conductances to a sink at `<state>` (after `below_box` widening of `<edges>`); each widened edge's temperature difference fell below its `valid.d_temp` floor: source a band valid at smaller differences, or add an unboxed path (a `k_mech` path, `radiate`) to the sink" | error | thermal, fluorite | v0 |
| `F51406 conductance_not_lower` | "`<edge>` is `bound: .upper`; rows reading `<nodes>` are `unproved: conductance_upper(<edge>)`" | report | thermal, fluorite | v0 |
| `F51407 lower_records_exceeded` | "thermal net `<t>` has `<k>` distinct `bound: .lower` edges after the parallel merge (`<n>` records); the merge hull admits `lower_edge_combos_max` (`<m>`); split the net or source two-sided records" | error | thermal, fluorite | v0 |
| `F51408 coupling_undeclared` | "`<a>` and `<b>` in `<t>` both carry heat of board `<board>` and no edge joins them directly; write an edge between them (`<a> -> g(..) -> <b>`, or a hematite path) or, after the `node` lines of the net, one `assume(thermally_isolated, nodes: [<every unjoined node of the board>], because: "..", expires: "..");` (one statement counts once whatever its length; the unjoined nodes are `<list>`)" | error | thermal, fluorite | v0 |
| `F51409 area_exceeds_surface` | "`<edge>` claims `area` up to `<a>`, above the `<limit>` that `<surfaces>` publish (`MassProps@1.surface`, `.hi`); lower the area, name the faces it really lies on, or correct the body in hematite" (per-kind form: "the `<convect|radiate>` edges of `<system>` bound to `<surfaces>` claim `<a>` in all, above `<limit>`") | error | thermal, fluorite | v0 |
| `F52001 demand_counterexample` | "`<row>` escapes at `<state>`, corner `<corner>`: `<box>` against `<bound>`" | refuted | demand, fluorite | v0 |
| `F52002 demand_row_unbound` | "`<row>` names `<node \| element>`, which no refining net reaches; add the node to a net that `refines` this demand" | error | demand, fluorite | v0 |
| `F52003 demand_restated` | "`require` row `<r>` restates demand row `<row>`; one bound, one place" | error | demand, fluorite | v0 |
| `F52004 heat_unrejected` | "`<n>` takes `<Q_in.hi>` at `<state>` (sources `<list>`, running pumps `<list>`: a running pump's shaft power is heat) and has no rejecting element reaching the sink; add an `Exchanger { heat: out -> wall }` whose wall net ends at the `sink`" | error | energy, fluorite | v0 |
| `F52005 hold_nodes_incomplete` | "`hold` omits `<node>`, which stands for `<part>` (`<path>`); add `<node>` to the node set (`at [.., <node>]`)" | error | demand, fluorite | v0 |
| `F52006 hold_reference_mismatch` | "`<row>` is a junction limit read at the pad node `<node>.<part>`; write `at <node>` (reads `<node>.<part>.junction`)" | error | demand, fluorite | v0 |
| `F52007 demand_axis_mismatch` | "state `<s>` writes `case: <alias>.<m>`, and `<m>` is not a `heat` key of `<alias>` (its modes are `<list>`)" or "state `<s>` binds `<alias>` twice (`<m1>`, `<m2>`); a state runs one mode of a board" | error | demand, fluorite | v0 |
| `F52008 obligation_unnamed` | "imported `<row id>` is named by no `cool`, `hold` or `power` row; its absence is refused at the ledger join" | report | demand, fluorite | v0 |
| `F52009 rule_counterexample` | "`require` row `<r>` fails at `<state>`, corner `<corner>`: `<value>` against `<bound>`" (written or implicit; the slug keeps the retired head's word, numbers and slugs never move) | refuted | rules, fluorite | v0 |
| `F52010 row_unproved` | "`<row>` is `unproved: <what>`" (report at `check`; error under `check --release`) | report / error at release | demand and `require` rows, fluorite | v0 |
| `F52101 demand_uninspectable` | "`<row>` is observed by no `Meter` or bench step (release policy `inspect: required`)" | error at release | views, fluorite | v0.5 (release gate) |
| `F52301 dynamics_inputs_missing` | "`<pump>` exports `dynamics` without `inertia`, or its band row has no power curve" | error | carries, fluorite | v0 |
| `F52501 required_field_missing` | "`<element \| edge \| thermal net \| boundary \| medium>` `<name>` has no `<field>`, which `<kind \| rule \| drift>` requires; add `<field>: <value> source ".."` (for a thermal net: in a `node` record, `node <n> { heat_gain: <band> source ".." };`)"; for a demand: "`demand <d>` has no `sink`, which its `<cool \| hold>` row (or the refining flownet `<n>`) requires; add `sink: boundary.temp_amb;` (or `boundary.sinks.<name>`, `<flownet>@<node>`; a `sink:` row takes no `source`)" | error | declarations, fluorite | v0 |
| `F52502 field_unsourced` | "`<name>.<field>` is a literal with no `source`; write `source ".."` after the value (`q: 0W..=5W source "datasheet"`)" | error | declarations, fluorite | v0 |
Retired, never reused: `F50701 npsh_at_nominal` (the NPSH rule is always evaluated at the box's upper temperature edge), `F51101 thermal_assumption_exceeded` (its finding is `C53904 thermal_intent_refuted`), the former fit-box identify code (CODES.md keeps the retired row; its finding is the kernel code `R26326 fit_escapes_envelope`: one code for a fit outside its box in every product). Slugs from the earlier `duty` spelling, numbers unchanged: `F51102 limit_restated` (was `heat_budget_collision`), `F52001 demand_counterexample`, `F52002 demand_row_unbound`, `F52003 demand_restated`, `F52101 demand_uninspectable`.

### 7.2 Codes fluorite emits for other owners, and kernel codes it meets
| Code slug | Owner | Emitter | When |
|---|---|---|---|
| `C53904 thermal_intent_refuted` | cuprite | fluorite (prover) | a cuprite `part_temp` row's reference node exceeds `limit.hi`, or a pump's shaft power exceeds a `drive_limit` row, at a witness corner (3.1, 3.4) |
| `C53905 thermal_intent_unproved` | cuprite | kernel ledger join | a cuprite `part_temp` or `drive_limit` row has no `proved` or `refuted` proof (CANON K3) |
| `H52401 part_temp_refuted` | hematite | fluorite (prover) | a node standing for a part exceeds the hematite `part_temp` band's upper end at a witness corner (3.1, 3.5; no lower refutation in v0) |
| `H52402 part_temp_unproved` | hematite | kernel ledger join | a hematite `part_temp` row has no `proved` or `refuted` proof |
| `H51101 fea_in_proof` | hematite | hematite | a hematite proof position or `evidence` clause reads `thermal_result` |
| `C53901 plant_restates_foreign` | cuprite | cuprite | a cuprite plant restates a number of fluorite's `dynamics` |
Kernel codes cited: `R10201 syntax_unexpected`, `R25301 kind_mismatch`, `R25302 gauge_absolute_mixed`, `R25901 outside_validity_domain`, `R25902 capability_expired`, `R25903 row_without_source`, `R26101 case_space_unmapped`, `R26204 proof_hand_written`, `R26205 carry_cycle`, `R26306 unspecified_at_release`, `R26308 sketch_at_release`, `R26310 proof_stale`, `R26326 fit_escapes_envelope`, `R26327 widening_unretirable`, `R26328 widening_zero`, `R26330 narrow_not_enclosed`, `R26331 fit_serials_short`, `R26332 fit_unpinned`, `R26336 premise_reason_unchecked`, `R26337 computed_from_missing`, `R00803 kind_unregistered`, `R10317 bracket_as_interval`, `R20201 name_unresolved`, `R26302 export_refuted_or_undergraded`, `R26347 assumed_import_unmarked`, `R26348 assumed_import_mark_unused`, `M00120 engine_missing`. The two a first program meets most, as fluorite fills them: `R25901 outside_validity_domain` ("`<node>` at `<state>` has `<p | temp>` `<band>`, outside `<medium>.valid` `<box>`; widen the box where the formulation holds, or change the design so the node stays inside") and `R26101 case_space_unmapped` ("state `<s>` reaches no `power_mode` of `<alias>`; give the state a `case: <alias>.<mode>` key").
Near words (`R10204 keyword_foreign`, `R10212 keyword_near_miss`): a fluorite `demand` is a requirement block (`demand <name>: Demand over ..`); the cuprite power source with no part yet is `Supply`, and `Demand` written in a cuprite file is `R10212 keyword_near_miss`.
Code-owner rule (CANON K3, K69): `C53904 thermal_intent_refuted`, `H52401 part_temp_refuted` and `F50607 speed_sync_refuted` are owned by the product owning the protected fact and emitted by the prover; each emitter's suite holds the test.

---

## 8. Worked examples
Final syntax. All loads, flows and property values are illustrative. Fixture facts of other products are stated in comments on the `use` lines. Every expected diagnostic below is derived from the rules of sections 2-4; the hand numbers are reproduced so a conformance run can compare them (parity, 10). The hand-calculation parity of section 10 includes the area check: every `convect` and `radiate` `area` of 8.0 to 8.5 that has an `of:` is compared with the exported surface it names, and each area-check edit row is a conformance case (decision N14-F62). The numbers of 8.2 and 8.2b are reproduced by vertex enumeration of the bands under the rules of 3.3, not by hand. Reading order for a newcomer: 8.0, 8.0b, 8.2 with 8.2b, 8.1.

### 8.0 The smallest system: one chip, one heatsink, no imports
A regulator dissipates up to 5 W; its heatsink datasheet gives 1.8 to 2.4 K/W in still air, written as printed in an `r` edge; the room is 0 to 40 degC; the chip must stay at or under 85 degC. No board and no assembly exist yet, so the limit is an authored `hold` row (3.1) and the heat an authored `q`.
```fluorite
system chip_check {
    boundary {
        temp_amb: 0degC..=40degC source "room spec r1",
        states: [on],
    }
    demand keep: Demand over boundary.states {
        hold: <= 85degC at chip;
        sink: boundary.temp_amb;
    }
    thermal path refines keep {
        node chip { q: 0W..=5W source "regulator datasheet, worst-case dissipation" };
        chip -> r(1.8[K/W]..=2.4[K/W] source "heatsink datasheet, natural convection") -> boundary.temp_amb;
    }
}
```
Reading it. `boundary` is the outside world and the list of operating states. `demand` says what must hold: the node `chip` at or under 85 degC, with the room air as the `sink` (the temperature that takes the heat; not the heatsink part). `thermal` is the thing that does it: one node carrying the heat `q`, one edge `r` (a thermal resistance, kelvin per watt, the figure a heatsink datasheet prints; `g(..)` is the same edge written as a conductance in W/K, and the compiler turns one into the other, 2.4) ending at the sink. `refines` ties the net to the demand. Every number that describes the world carries a `source`; the bound of the `hold` row does not, because it states what must hold, not what is.

Compile. One state, two `temp_amb` corners. The upper enclosure takes the sink edge at its weakest (the upper resistance, 2.4 K/W) and the heat at its upper value: 40 + 5 * 2.4 = 52.0. The kernel works on the conductance `1 / 2.4` rounded down, so its enclosure ends a rounding step above 52.0 and the outward print is 52.1degC <= 85degC. The lower enclosure is `temp_amb.lo` = 0degC (the heat may be zero). The row prints
```text
keep.hold  proved grade=assumed [authored]  chip 52.1degC <= 85degC (on, temp_amb 40degC)
```
The grade is `assumed` with cause `authored` because the conductance and the heat are numbers the author typed (2.10); `lithos why` lists them. Expected diagnostics: none. To run it: in a git clone, `lithos init` then `lithos init --member cool --product fluorite` (lithos 1.7; it creates `cool/` and adds it to `members`; neither a member manifest nor a `[fluorite]` table is needed, lithos 10.2), save the listing as `cool/chip_check.flu`, and run `lithos check`. It imports nothing, so the lock pins no package.

Edits (each applied alone):
| Edit | Result |
|---|---|
| write the figure in a `g` call: `g(1.8[K/W]..=2.4[K/W] source "..")` | `R25301 kind_mismatch` (a resistance where a conductance is expected); the fix-it rewrites the call as `r(..)`. The hand-inverted `g(0.4166[W/K]..=0.5556[W/K] source "..")` is legal and gives the same row (40 + 5 / 0.4166 = 52.002, printed 52.1degC) |
| `hold: <= 50degC at chip;` | `F52001 demand_counterexample` at state `on`, corner `temp_amb` 40degC, `q` 5W, `r` 2.4 K/W: 52.1degC against 50degC |
| delete the `chip -> r(..) -> boundary.temp_amb;` statement | `F51401 thermal_chain_unsunk` |
| write `chp -> r(..) -> boundary.temp_amb;` | `R20201 name_unresolved` naming `chp` (a misspelt node is never a new node) |
| delete `source ".."` on `q` | `F52502 field_unsourced` |
| delete `sink: boundary.temp_amb;` | `F52501 required_field_missing` (`demand keep` has no `sink`, 3.1) |
| add `use cuprite:reg_board@a.part_temp as ta;`, `ta.u1 -> chip;` and keep the `hold` row | `F51102 limit_restated` (`chip` now carries a part whose limit lives in cuprite), `R26101 case_space_unmapped` (state `on` maps no `power_mode` of `ta`) and `F52008 obligation_unnamed` (report: no `cool` row names `ta.u1`). The fix: delete the `hold` row, write `cool: ta.u1 at chip;`, give the state its mode (`states: [on: { case: ta.on }]`), and delete the authored `q` when it was the same heat (fixture `cuprite:reg_board@a`: one row `u1`, limit 85degC written `at assumed`, `ref .pad`, `heat { on: 0W..=5W }`, `board_heat` the same, board `temp_amb` 0degC..=40degC). On another board three more things are needed: every `heat` key needs a state (else `unproved: mode_unmapped(<mode>)`, 2.7); the cuprite row must be written `at assumed` for the join to admit a proof graded `assumed` (3.4); `temp_amb` must cover the board's `ambient` (`F51103 ambient_uncovered`); and heat the board lists on no row is placed by `ta.rest -> chip;` (3.4) |
| add the mounting interface as its own edge: `node hs;`, `chip -> r(0.5[K/W]..=1.0[K/W] source "insulating pad datasheet") -> hs;`, `hs -> r(1.8[K/W]..=2.4[K/W] source "..") -> boundary.temp_amb;` | a series chain, resistances add: 40 + 5 * (2.4 + 1.0) = 57.0, printed `chip 57.1degC <= 85degC` (outward, as the listing): proved, 5 K hotter than the listing |
| write the figure as a single rated point with its box: `r(1.8[K/W]..=2.4[K/W] source "heatsink datasheet, at 75 K rise", valid: { d_temp: 60K..=80K })` | the rise here is at most 12.1 K, under the 60 K edge. The edge is a cut edge (all 5 W crosses it, 3.3), so it is not widened and its difference is bounded by `max(60 K, 5 W * 2.4 K/W)` = 60 K: `chip` at most 100.0degC > 85degC, a bound and not a witness: `keep.hold` reads `unproved: bound(keep.hold)`, note `below_box(chip__temp_amb)` |

Three things the listing does not say (decision N14-F60).
- Interface resistance. The one `r` edge is the heatsink's own figure, heatsink to air. Between the point the 85degC limit is stated at and the heatsink lie the package (junction to case) and the mounting interface (pad, grease or a bare joint); each is a further series edge and each raises `chip`. As written, `chip` is the heatsink's mounting face, so the `hold` row bounds that face and not the die. Write the interface as an edge (edit row above) or name the node for what it is; a limit stated at the junction needs the junction-to-case edge as well.
- Datasheet rise validity. A natural-convection resistance is quoted at a stated rise, often 75 K, and is larger at a smaller rise (the film coefficient falls with the difference). The band 1.8..2.4 K/W is credited here at a rise of at most 12.1 K, which is sound only if the datasheet curve was read at that rise; the `source` string says where the number came from and nothing checks it. A figure known at one rise only is written with its `valid: { d_temp: .. }` box (edit row above), and the row then stops proving until a band valid at the smaller rise is sourced.
- `assumed` still passes. `proved grade=assumed [authored]` is a pass of `lithos check`: the outcome is `proved` and the grade is `assumed`. The grade says what the proof rests on, here two typed numbers, and it is the release gate that reads it: `lithos check --release` admits the row only where `[policy] min_grade` admits `assumed` (lithos 4.6). A better grade comes from a better leaf (a measured or producer-backed conductance, 4.6), never from a different spelling of the same number.

### 8.0b The smallest liquid loop: one pump, one water block, one radiator
The same chip question with water in between, standing alone: no board, no assembly, and a pump that is in no std package (decision N14-M236). The workspace is three files beside the source.
```toml
# lithos.toml (workspace root; `lithos init`, then `lithos init --member cool --product fluorite`, then the two [dependencies] lines by hand)
edition = "0.1"

[workspace]
members = ["cool"]

[toolchain]
lithos = "0.2.0"
build  = { "x86_64-linux" = "sha256:<install manifest hash>" }

[dependencies]
"std.media" = "0.1"
"aq"        = { version = "0.1", path = "pkgs/aq" }

[fluorite]
version = "0"

[policy]
waivers = 2
dep_waivers = 0
retire_waivers = 0
```
```toml
# pkgs/aq/lithos.toml
[package]
name     = "aq"
version  = "0.1"
products = ["fluorite"]
```
```toml
# pkgs/aq/pumps.toml -- one pump row: the nine fields of 2.2, plus the because/expires an .assumed row carries
[pumps."d5_12v"]
rated_speed = "3000rpm"
head_hi     = "3.0m - 40m * pow(Q / 1[L/s], 2)"      # the upper line of the seller's chart, widened
head_lo     = "2.5m - 50m * pow(Q / 1[L/s], 2)"      # the lower line; both fall strictly with Q (3.2)
shutoff     = "2.5m..=3.0m"
power       = "5W..=18W"
npsh_r      = "0.3m..=0.8m"
valid       = { viscosity = "0.3mPa*s..=2.0mPa*s" }
origin      = "assumed"
because     = "curve read off the seller's chart and widened by hand; no guaranteed limit"
expires     = "2027-06-30"
source      = "pump listing, flow chart"
```
```fluorite
// cool/small_loop.flu
use std.media.water assumed;
use aq.pumps assumed;                        // binds `pumps`; the row read below is of origin .assumed

policy { waivers: 2 }

system small_loop {
    boundary {
        p_ref: 101.3kPa source "weather service, station pressure",
        temp_amb: 15degC..=30degC source "room spec r1",
        states: [on],
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }, }

    demand want: Demand over boundary.states {
        hold: <= 60degC at chip;
        flow: >= 0.1[L/s] at block;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines want {
        res: Tank { level: 0.05m..=0.10m source "reservoir drawing", vented: true }
        -> p: Pump { curve: derived pumps.band("d5_12v"), speed: 3000rpm source "pump label" }
        -> block: Exchanger { dp: { rated: 4kPa..=6kPa, at: 0.1[L/s] }, ua: { rated: 40[W/K]..=50[W/K], valid: { flow: 0.05[L/s]..=0.3[L/s] } },
                              area: 0.004[m^2], heat: wall -> out, fouling: 0[m^2*K/W]..=2e-5[m^2*K/W] } source "water block datasheet"
        -> rad: Exchanger { dp: { rated: 2kPa..=3kPa, at: 0.1[L/s] }, ua: { rated: 25[W/K]..=35[W/K], valid: { flow: 0.05[L/s]..=0.3[L/s] } },
                            area: 0.3[m^2], heat: out -> wall, sink_capacity: 60[W/K]..=80[W/K], fouling: 0[m^2*K/W]..=2e-5[m^2*K/W] } source "radiator datasheet, with its fan"
        -> res;
        require npsh: npsh_a(res -> p.in) - p.npsh_r >= 0.5m;
    }
    thermal chip_path { node chip { q: 0W..=50W source "chip datasheet, worst-case dissipation" };
                        chip -> r(0.10[K/W]..=0.20[K/W] source "block datasheet: base and paste") -> block.wall -> block.ua -> loop@block.out; }
    thermal reject { loop@rad.out -> rad.ua -> boundary.temp_amb; }
}
```
What a loop needs that 8.0 did not. A reference pressure (`p_ref`: the loop is written in gauge pressure, pressure above the surrounding air, and a vented `Tank` sits at `p_ref`; glossary, gauge and absolute). A `medium` with a pinned implementation and the box it is used over; `lithos derive` writes its property envelope, and the lock needs the `feldspar-media` engine line (`lithos update engine:feldspar-media`, lithos 10.1). A `Tank`, which fixes height zero and the pressure datum. A rejecting exchanger with its wall net: a running pump's shaft power is heat, so even a loop with no chip must give heat up (3.7). The hoses are inside the two rated `dp` records here, so no `Pipe` is written.

Compile, by hand (water over 5..40 degC: `rho` 992..1000 kg/m^3, `cp.lo` 4178 J/(kg*K), vapour pressure 7.4 kPa at 40degC; the 8.1 fixture values).
- Flow. The loop is one cycle, so the operating point is inline (3.2). Lower edge: the lower head line against the highest resistance, `992 * 9.80665 * (2.5 - 50 Q^2)` Pa = `(6 + 3) kPa * (Q / 0.1)^2`, `Q` in L/s: `Q` = 0.1324 (head 1.62 m, 15.8 kPa), printed 0.13 L/s. Upper edge: the upper head line against the lowest resistance, `1000 * 9.81 * (3.0 - 40 Q^2)` Pa = `(4 + 2) kPa * (Q / 0.1)` (above the rated flow the lower hull of 2.2 is the linear branch): `Q` = 0.2079, printed 0.21 L/s. The enclosure 0.13..=0.21 L/s is inside both `valid.flow` boxes and `flow: >= 0.1[L/s]` is proved.
- Loop temperature (3.7). `Q_in.hi` = 50 W chip + 18 W pump = 68 W. `C.lo` = 992 * 0.1324e-3 * 4178 = 548.9 W/K. Radiator `UA_eff.lo` = 1 / (1/25 + 2e-5/0.3) = 24.95 W/K; `s.hi` = 1/548.9 + 1/60 = 0.018488 K/W; `G_rej.lo` = (1 - exp(-24.95 * 0.018488)) / 0.018488 = 19.99 W/K; `T_in.hi` = 30 + 68 / 19.99 = 33.40, printed 33.5degC, inside `valid.temp`.
- Chip. Block `UA_eff.lo` = 1 / (1/40 + 2e-5/0.004) = 33.33 W/K: wall 33.40 + 50 / 33.33 = 34.90degC. The `r` edge at its upper end: 34.90 + 50 * 0.20 = 44.90, printed 45.0degC <= 60degC.
- `npsh`: (101.3 - 7.4) kPa / (1000 kg/m^3 * 9.81 m/s^2) + 0.05 m = 9.62 m available (the tank feeds the pump directly: no suction loss), less the upper `npsh_r` 0.8 m, leaves 8.82 m >= 0.5 m.
- Pressures run from `p_ref` to at most 101.3 + 1000 * 9.81 * (0.10 + 3.0) / 1000 = 131.8 kPa absolute, inside `valid.p`; every node is `.liquid`.
```text
want.hold  proved grade=assumed [authored]         chip 45.0degC <= 60degC (on, temp_amb 30degC)
want.flow  proved(bound) grade=assumed [authored]  block 0.13[L/s] >= 0.1[L/s] (on)
loop.npsh  proved(bound) grade=assumed [authored]  8.82m >= 0.5m (on)
```
Expected diagnostics: none once `lithos derive` has written the `cw` envelope. Two counted waivers (slug `assumed_row`): `std.media` `water` and `aq` `d5_12v`, each marked on its `use` line; the file's `policy` admits two and so does the workspace.

Edits (each applied alone):
| Edit | Result |
|---|---|
| `q: 0W..=120W` | `Q_in.hi` 138 W: `T_in.hi` = 30 + 138 / 19.99 = 36.90; wall 36.90 + 120 / 33.33 = 40.50; chip 40.50 + 120 * 0.20 = 64.50, printed 64.6degC > 60degC at a written-band corner: `F52001 demand_counterexample` on `want.hold` (state `on`) |
| `flow: >= 0.15[L/s] at block;` | the lower flow edge is 0.13 L/s, attained with the lower head line, the upper `dp` records and `rho.lo`: `F52001 demand_counterexample` on `want.flow` |
| delete `rad` and the `reject` net | `F52004 heat_unrejected` on `loop` ("takes 68 W at `on`; no rejecting element reaching the sink") |
| delete `p_ref` | `F50202 gauge_reference_missing` |
| `use aq.pumps;` (no `assumed`) | `R26347 assumed_import_unmarked` naming the row `d5_12v` |
| `policy { waivers: 1 }` | two counted waivers against a file ceiling of one: `R26344 waiver_ceiling_exceeded` (lithos 4.11, 10.2) |
| `curve: 3.0m - 40m * pow(Q / 1[L/s], 2)` written inline | `F50501 pump_curve_nominal` (one line is not a band) |
| delete `source "radiator datasheet, with its fan"` after the `}` | `F52502 field_unsourced`, one per field of `rad` that has no `source` of its own |

### 8.1 Liquid-cooled board through a cold plate
```fluorite
use std.media.water assumed;                     // the std 0.1 row `water` is of origin .assumed: the mark is required (lithos 3.6)
use cuprite:sensor_board@c.part_temp as ta;      // row ta.u1: <= 85degC ref .pad at assumed, heat { run: 0W..=45W, sleep: 0W..=3W }, board_heat { run: 0W..=46W, sleep: 0W..=4W } (1 W above u1's row in each mode, listed on no row: `ta.rest`, placed below), board temp_amb 15degC..=35degC
use hematite:bracket.conductances as k_mech;     // path die_to_plate: g 1.07[W/K]..=2.01[W/K], bound: .lower, nodes [lug], to: cold_plate.face, valid.temp -40degC..=85degC
use hematite:bracket.part_temp as pt;            // rows pt.lug, pt.cold_plate: -40degC..=85degC at assumed, proved_by fluorite:chiller_loop
use hematite:bracket.mass_props as m_mech;       // lug: c 450[J/K]
use cuprite:esc_a@r1.drive_limit as dl;          // row dl.motor_a.port: shaft power of motor_a (the esc_a BLDC motor that turns p1), limit 0W..=160W at assumed

policy { waivers: 6 }                            // the six .assumed package rows this system reads (2.9)

system chiller_loop {
    boundary {
        p_ref: 101.3kPa source "site survey 2026-05",
        temp_amb: 15degC..=35degC source "enclosure spec r1 (floor); ASHRAE 2021 2A cooling design day (ceiling)",
        states: [idle: { case: ta.sleep }, full: { case: ta.run },
                 shut: { throttle.pos: 0, case: ta.run, holds_for: 8s source "valve restart procedure r2" }],
        events: { slam: full -> shut { throttle.pos: 0.8 -> 0 within 6s source "actuator datasheet r3" } },
        life: 0h..=80_000h source "service plan r2",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=40degC, p: 20kPa..=600kPa }, }

    demand cool_board: Demand over boundary.states {
        cool: ta at die;                      // proves cuprite:sensor_board.part_temp.u1
        sink: boundary.temp_amb;
        dp: <= 360kPa;                        // dp: is a difference slot, so 360kPa is a pressure drop (lithos 3.4)
        power: <= 1.2kW;
        power: dl.motor_a.port at p1;         // proves cuprite:esc_a.drive_limit.motor_a.port
        surge: <= 10bar over boundary.events;
        hold: pt at [k_mech.die_to_plate.nodes, plate.wall];         // proves hematite:bracket.part_temp.lug and .cold_plate
        medium: cw;
    }

    flownet primary: Hydraulic(medium: cw, p_kind: .gauge) refines cool_board {
        res: Tank { level: 1.5m..=1.8m source "tank drawing r1", vented: true }
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "motor nameplate",
                      shaft: cuprite:esc_a@r1.motor_a.port, inertia: 2.0e-4[kg*m^2]..=3.2e-4[kg*m^2] source "pump ds r2",
                      passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> pg1: Meter { kind: .pressure_gauge, accuracy: 1%, dp: 0kPa..=0.1kPa, passage: { length: 0.1m, area: 5.5e-4[m^2] } } source "gauge datasheet"
        -> fm: Meter { kind: .magnetic, accuracy: 0.5%, dp: 0kPa..=2kPa, passage: { length: 0.3m, area: 5.5e-4[m^2] } } source "meter datasheet"
        -> supply: Pipe { ..ret, fittings: [elbow90 * 4, air_vent], rise: 2m source "layout r2", direction: .forward }   // the twin of ret (2.2)
        -> throttle: Valve { cv: 5.0Cv, characteristic: .linear, positions: { idle: 0.3, full: 0.8 } source "commissioning plan r1",
                             fl: 0.90, xt: 0.70, fd: 0.46, size: 25mm } source "valve datasheet"
        -> plate: Exchanger { dp: { rated: 4kPa..=6kPa, at: 0.5[L/s] }, ua: { rated: 200[W/K] +/- 10% ~ norm(2sigma), valid: { flow: 0.2[L/s]..=1.0[L/s] } },
                              area: 0.05[m^2], heat: wall -> out, passage: { length: 0.4m, area: 3.0e-4[m^2], wave_speed: 1000[m/s]..=1400[m/s] },
                              fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "TEMA closed-loop treated water" } source "cold plate datasheet"
        -> ret: Pipe { length: 12m +/- 0.1m ~ uniform source "layout r2", d_inner: 26.6mm +/- 0.1mm ~ norm(3sigma) source "ASME B36.10 DN25 sch40",
                       roughness: 0.0015mm..=0.007mm source "new commercial steel, Moody chart range", rise: -2m source "layout r2",
                       rating: 16barg source "pipe spec r1", wave_speed: 1200[m/s]..=1400[m/s] source "steel pipe, water, Wylie-Streeter table" }
        -> dry_cooler: Exchanger { dp: { rated: 8kPa..=12kPa, at: 0.5[L/s] },
                                   ua: { rated: 120[W/K] +/- 10% ~ norm(2sigma), valid: { flow: 0.2[L/s]..=1.0[L/s] } } source "dry cooler datasheet, water-to-air at rated fan speed",
                                   sink_capacity: 300[W/K]..=400[W/K] source "dry cooler datasheet, air side at rated fan speed",
                                   area: 2.0[m^2], heat: out -> wall, passage: { length: 1.5m, area: 4.0e-4[m^2] },
                                   fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life) source "TEMA closed-loop treated water" } source "dry cooler datasheet"
        -> pg2: Meter { ..pg1 }
        -> res;
        require npsh: npsh_a(res -> p1.in) - p1.npsh_r >= 1.0m;
        require fast: velocity(supply) <= 2.5[m/s];
        require sub: subcooling(plate.out) >= 5K;
        require cv_margin: throttle.cv_required <= 0.8 * throttle.cv;
        require not_choked: throttle.choked == false;
    }
    thermal plate_path { node die; ta -> die -> k_mech.die_to_plate -> plate.wall -> plate.ua -> primary@plate.out;  ta.rest -> plate.wall; }
    thermal reject { primary@dry_cooler.out -> dry_cooler.ua -> boundary.temp_amb; }

    carry instruments: Instruments role value = primary.meters();
    carry p1.dynamics: Dynamics role value = pump_dynamics(primary.p1);
}
```
The same file before the shared forms took 47 `source` clauses where this one takes 26, wrote `supply` and `pg2` out in full, and mapped modes in a `cases` clause; nothing it said is gone: every field still has one source (2.1), `supply` and `ret` are still two pipes with two sets of leaves (2.2), and each state names its board mode where the state is declared (2.7).

The two `thermal` nets carry no `refines`: a thermal net that shares a node with a flownet serves every demand that flownet refines (3.1). The loop is named for the board it chills; its rejector is a dry cooler, so the fluid never runs below ambient (a facility-water rejector is the last edit row). `ta.rest -> plate.wall;` places the heat the board lists on no row, at most 1 W in each mode (2.4, 3.4) (at the plate wall this is the hypothesis `rest_at(plate.wall)`; attached at `die` it would cross the lug: 37.67 + 46 / 1.07 = 80.66, printed 80.7degC, still inside 85degC): without it the nets would place 45 W of the board's 46 W and every `ta` row would read `unproved: heat_unplaced(run)`.

What the compile does. Nodes and phase kinds: every node `.liquid` over the `valid` box. Operating point per state: inline (single cycle). Its upper flow edge at `full` pairs the pump's upper head band `H.hi(Q) = 36m - 50m * pow(Q / 1[L/s], 2)` (package band, illustrative) with the lowest system resistance (the valve alone at `Cv` 0.8 * 5.0 = 4.0; every other loss, the exchanger records included, only lowers the flow): at the shutoff dp 353.2 kPa a 4.0 Cv valve passes 1.806e-3 m^3/s, and `36 - 50 Q^2 = 36 (Q / 1.806)^2` gives `Q0.hi` = 0.768, printed 0.77 L/s; the lower flow edge pairs the lower head band `H.lo(Q) = 32m - 55m * pow(Q / 1[L/s], 2)` with the highest system resistance (every loss at its upper band, `rho.hi`, the viscosity at 5degC, Colebrook times the upper end 1.10 of its `scatter`): at `idle` the valve at `Cv` 1.5 takes 165.9 kPa of the 196.2 kPa the pump supplies at 0.464 L/s (pipes and fittings 11.5, the two exchangers 16.7 by the upper hull of 2.2, meters 2.2), printed 0.46 L/s; at `full` (`Cv` 4.0) 0.636, printed 0.63 L/s. The flow enclosures are 0.46..=0.53 L/s (`idle`) and 0.63..=0.77 L/s (`full`), inside both exchangers' `valid.flow`. The lowest pipe Reynolds number is 14,400 (`idle`, 5degC) and the highest about 57,000: above `transition_re` and inside the fitting rows' `1e4..=1e6` range, so neither `F50301 regime_undecided` nor `F50401 correlation_out_of_range` arises. The `throttle` Reynolds number (3.2: `fd` 0.46, `fl` 0.90, `size` 25 mm, `nu.hi` at 5degC) is at least 27,600 (`full`; 32,800 at `idle`), above 10,000. Shaft power 50..=150 W in every state (the fixture band does not depend on flow): `power: <= 1.2kW` proved. The same band proves the `drive_limit` row through `p1`'s `shaft:` binding: `shaft_power(p1).hi` 150 W <= `bounds.limit.hi` 160 W in every state (10 W margin; the band's 150 W covers the curve's largest hydraulic power, 115 W at 0.49 L/s and 24 m). The loop pressure drop at the operating point equals the pump head there, at most the shutoff head 353.2 kPa: `dp` proved (6.8 kPa margin; at `idle` the throttled valve takes nearly all of it). The `require` rows: `fast`, 0.77 L/s / 5.5155e-4 m^2 = 1.40 m/s <= 2.5 m/s; `cv_margin`, 4.0 <= 4.0 (3.2); `npsh`, (101.3 - 7.4) kPa / (1000 kg/m^3 * 9.81 m/s^2) + 1.5 m = 11.07 m available at 40degC, less the upper `npsh_r` 2.5 m, leaves 8.57 m >= 1.0 m; `sub` and `not_choked` hold with margin (`lithos why primary.sub` prints the terms).

Energy rule (3.7), `rho.lo` 992 kg/m^3, `cp.lo` 4178 J/(kg*K), dry cooler `UA_eff.lo = 1 / (1/108 + 2e-4/2.0)` = 106.8 W/K, `sink_capacity.lo` 300 W/K, `temp_amb.hi` 35degC (`s.hi = 1/C.lo + 1/300`, `G_rej.lo = (1 - exp(-106.8 * s.hi)) / s.hi`):
| State | `Q_in.hi` | `C.lo` | `G_rej.lo` | `T_in.hi` |
|---|---|---|---|---|
| `idle` | 3 + 1 + 150 = 154 W | 1906 W/K (0.46 L/s) | 87.5 W/K | 35 + 154 / 87.5 = 36.76, printed 36.8degC |
| `full` | 45 + 1 + 150 = 196 W | 2611 W/K (0.63 L/s) | 88.1 W/K | 35 + 196 / 88.1 = 37.23, printed 37.3degC |
Both inside `valid.temp`. Plate wall at `full` (the 45 W of `u1` and the 1 W of `ta.rest` enter it): 37.23 + 46 / 104.65 = 37.67degC (plate `UA_eff.lo = 1 / (1/180 + 2e-4/0.05)` = 104.65 W/K; the plate's wall is a solid, so it has no `sink_capacity`). Die: `k_mech.die_to_plate` is `bound: .lower`, so in this series chain `g.lo` = 1.07 W/K bounds the rise of the 45 W that cross it: 37.67 + 45 / 1.07 = 79.73, printed 79.8degC <= 85degC: `cool` proved at `full` (5.2 K margin).

`shut` (8 s, no flow, RC bound, 3.6): the net reachable from `ta` is a series chain. `t0.hi` = the `full` steady values (`slam` leaves `full`); `case: ta.run` in both states, so no step-up term. `q.hi` = 46 W board (`u1` and `ta.rest`) + 150 W pump (running against the closed valve) = 196 W. `c.lo` = 450 J/K (lug, `m_mech`) + plate water `0.4 * 3.0e-4 * 992 * 4178` = 497 J/K, printed 940 J/K (rounded down from 947). Source side: 79.73 + 196 * 8 / 940 = 81.40, printed 81.4degC <= 85degC. Wall side: `c_wall.lo` = 497 J/K (the lug lies inside the path), `q_wall.hi` = 46 W: 37.67 + 46 * 8 / 497 = 38.42degC, inside `valid.temp`. Both bounds credit the plate water under `well_mixed(plate)` (cause `authored well_mixed(plate)`, note `well_mixed_unverified(plate)`); without the credit the source side is 79.73 + 196 * 8 / 450 = 83.21degC. Pump water: `c_pump.lo` = 0.3 * 8.0e-4 * 992 * 4178 = 994 J/K; 37.23 + 150 * 8 / 994 = 38.44, printed 38.5degC, inside `valid.temp`. In `shut` the rows that read flow (`fast`, `cv_margin`, `not_choked`) are not evaluated; `sub` is, at the wall bound; `npsh` on the running pump at its passage bound.

`hold`: `pt.lug` stands at the interior node `lug` of `die_to_plate` (enclosed by the hull of `die` and `plate.wall`), `pt.cold_plate` at `plate.wall` (the path's `to` datum is on `cold_plate`). Upper enclosures at most 81.4degC (`shut`); lower enclosures `temp_amb.lo` 15degC; both inside -40..=85: proved. The nodes of `die_to_plate` (`die`, `lug`, `plate.wall`) stay inside its `valid.temp` -40..=85 in every state, so the path box rule (3.3) passes.

Surge for `slam` (window law, 3.8). Areas: `d_inner.lo` 26.5 mm gives 5.5155e-4 m^2, `d_inner.hi` 26.7 mm gives 5.599e-4 m^2; meters 5.5e-4, `plate` 3.0e-4, `p1` 8.0e-4 m^2. `dp0` = 1000 * 9.81 * 36 = 353.2 kPa (`g0` rounded up to 9.81, sound for an upper bound; 9.80665 gives 353.1 kPa).
| Side | Terms `L_i / A_i` (1/m) | Sum | `A_ref` | `L_eff` | `a.lo` | Window |
|---|---|---|---|---|---|---|
| upstream | `supply` 12.1 / 5.5155e-4 = 21,938.4; `p1` 375.0; `pg1` 181.8; `fm` 545.5 | 23,040.7 | 8.0e-4 (`p1`) | 18.43 m | 1200 m/s (the `Pipe` band, borrowed by `p1`, `pg1`, `fm`) | 30.7 ms |
| downstream | `plate` 1,333.3; `ret` 21,938.4; `dry_cooler` 3,750.0; `pg2` 181.8 | 27,203.5 | 5.599e-4 (`ret`) | 15.23 m | 1000 m/s (`plate`'s own band) | 30.5 ms |
Last window: `x_w` = 0.8 * w / 6 s = 0.004096 (up), 0.004062 (down); `Cv(x_w)` 0.02048, 0.02031. With the density term of 3.8, `sqrt(rho_ref / rho.lo)` = sqrt(999 / 992) = 1.0036: `k_up` = 1.257, `k_down` = 2.285 (kPa^0.5), `k` = 3.542, `sqrt(dp_v.hi)` = 20.65, `dp_v.hi` = 426.4 kPa. `x*` = 0.309 lies far above `x_w`, so the last window is the largest: `dQ_w` = 1.020e-5 m^3/s (up), 1.011e-5 m^3/s (down). `dv_w` = 1.020e-5 / 5.5e-4 = 0.01854 m/s (up), 1.011e-5 / 3.0e-4 = 0.03370 m/s (down). Steps `rho.hi * a.hi * dv_w` = 25.96 kPa and 47.18 kPa, printed 26.0 and 47.2 kPa (both satisfy `F(s) <= s`; 47.1 does not). Under 10 bar and 16 barg: `proved(bound)`. Lowest absolute pressure at `ret.in`: 101.3 + 1000 * 9.81 * (1.5 - 2) / 1000 = 96.4 kPa; after the downsurge 96.4 - 47.2 = 49.2 kPa, above the `valid.p` floor (20 kPa) and above vapour pressure at 40degC (7.4 kPa). The vent on `supply` is upstream of the throttle, so with the pump running its pressure is the high-point hydrostatic value plus every loss downstream of it: at least 96.4 + 42 = 138 kPa (`full`, the valve alone at the lower flow); in `shut` the lower shutoff head adds 311 kPa; after the reflection `slam` also lowers it by the upstream step (3.8), to at least 138 - 26.0 = 112 kPa. The downstream rebound raises `ret.in` by 47.2 kPa, far under 16 barg. `vent_positive(supply)` holds in every state (8.4 adds a pump-off state, where it does not until the tank is raised).

Pump dynamics (`carry p1.dynamics`, CANON K64). `p1` runs at the one speed 2900 rpm (303.7 rad/s) in every state, so `valid { omega }` is that speed and `load_torque` is `P_shaft / omega` over the states: 50 W / 303.7 = 0.165 to 150 W / 303.7 = 0.494, printed `0.16[N*m]..=0.50[N*m]` (outward). `inertia` is the field band `2.0e-4..=3.2e-4 kg*m^2` plus the `fluid_inertia` term (4.2; `dyn` on `p1.dynamics`, retire `identify(spin_down)`). `computed_from` = the `std.pumps` row `grundfos.cm3-4`, the `cw` `PropertyEnvelope@1`; no `Fit@1` yet. The export lands at `fluorite:chiller_loop.p1.dynamics`; cuprite 7.19 composes it as `compose load = fluorite:chiller_loop.p1.dynamics#fit=0;`, the pre-fit generation: the export derived from the package row and the field bands, before any fit, so the board can compose its load before a bench exists (the first `identify(spin_down)` fit writes `#fit=1`; `R26332 fit_unpinned` on an unpinned read). Beside the hematite 15.6 rotor (`hematite:arm.rotor.dynamics`, `valid { omega: 0rpm..=6000rpm }`) the composed shaft is physical: 2900 rpm lies inside the rotor's box, the load torque stays below the motor's 0.527 N*m at 160 W and 2900 rpm, and the pump dominates the shaft inertia, as on any direct-drive pump.

Emits `Proof@1 thermal_intent` (outcome `proved`, `method: proved`, and `leaves` from which the join computes grade `assumed`, cause `authored`: the exchanger records, the valve coefficient, the roughness, `holds_for`, and the fixture's package rows of origin `.assumed`) for `cuprite:sensor_board.part_temp.u1`, `cuprite:esc_a.drive_limit.motor_a.port`, `hematite:bracket.part_temp.lug`, `hematite:bracket.part_temp.cold_plate`; exports `thermal_result`, `surge_cases`, `pressure_envelope`, `instruments`, `p1.dynamics`. The ledger line for the cuprite row:
```text
cuprite:esc_a.drive_limit.motor_a.port  proved grade=assumed [authored]  fluorite:chiller_loop.proof.thermal_intent.drive_limit.motor_a.port  shaft_power(p1).hi 150W <= 160W (full)
```

Expected diagnostics: none once `lithos derive` has written the `cw` envelope. Six counted waivers (slug `assumed_row`, 2.10 Waiver count), one per `.assumed` fixture row read: `std.media` `water` (`Medium from water`), `std.pumps` `grundfos.cm3-4` (`p1`), `std.fittings` `elbow90` and `air_vent` (`supply`), the `std.fittings` correlation row `colebrook` (`supply`, first reader; `ret` adds none) and `std.valves` `constants` (`throttle`). The `kind:` words of `pg1`, `pg2` and `fm` are `std.meters` vocabulary (class `scope`, 2.10): no leaf, no count. The file's `policy { waivers: 6 }` holds this system to exactly these six, and the workspace sets `[policy] waivers = 6` or higher (2.9, lithos 10.2); a seventh `.assumed` row read is refused at the file before the workspace total is reached. The tour reads the same six `.assumed` std rows and counts the same six (lithos 14.5.8: `[policy] waivers = 6`, `grades.waivers: 8` with the two waivers of its other members; decision N14-L63). Every row prints `proved grade=assumed [authored]`, except that the inline rows that read the operating point, a surge law or an RC bound (`dp`, `power: <= 1.2kW`, `surge`, the `require` rows `npsh`, `fast`, `sub`, `not_choked` and the implicit `vent_positive(supply)` and `rating` rules) print `proved(bound) grade=assumed [authored]` (2.9, 2.10); every row is admitted: the cuprite and hematite rows are written `at assumed` and the fluorite rows meet `[policy] min_grade`. The `drive_limit` row reads only the pump row's power band; with a `std.pumps` row of origin `.vendor` whose band is the supplier's guaranteed limit it alone prints bare `proved`.

Edits (each applied alone to the file above):
| Edit | Result |
|---|---|
| delete `res` and close the chain on `p1` | `F50203 datum_element_missing` |
| delete `p_ref` | `F50202 gauge_reference_missing` |
| `valid.temp` to `5degC..=130degC` and `temp_amb` to `15degC..=110degC` | `F50303 phase_kind_mismatch` on `plate` (the `plate.out` box reaches saturation, so it can be `.two_phase`) |
| `valid.temp` to `5degC..=30degC` | `R25901 outside_validity_domain` at `idle`, the first state (3.1): `T_in.hi` is 36.8degC there, one per loop node above 30degC |
| `valid.p` to `80kPa..=600kPa` | `R25901 outside_validity_domain` after `slam`, one per downstream element below 80kPa: `plate` and `ret` (96.4 - 47.2 = 49.2 kPa), `dry_cooler` and `pg2` (116.0 - 47.2 = 68.8 kPa, the 0 m nodes) |
| delete `refines cool_board` | `cool_board` grades `unspecified` (its rows are not evaluated; `R26306 unspecified_at_release` at release); no proofs are emitted, so the join prints `C53905 thermal_intent_unproved` (`u1`) and `H52402 part_temp_unproved` (`lug`, `cold_plate`) |
| add `require dp: dp(p1.out -> p1.in) <= 360kPa;` | `F52003 demand_restated` |
| write `states: [idle, full, shut: { .. }]` (no `case:` on `idle` and `full`) | `R26101 case_space_unmapped`, one per unbound state (`idle` and `full` run no mode of `ta`; `shut` keeps its key); the rows of `ta` are not evaluated (2.7), so `u1` has no proof and the join prints `C53905 thermal_intent_unproved` (`u1`) |
| write `case: ta.park` on `idle` | `F52007 demand_axis_mismatch` (`park` is not a `heat` key of `ta`; its modes are `run`, `sleep`) |
| write `policy { waivers: 5 }` | the six `assumed_row` waivers exceed the file ceiling: `R26344 waiver_ceiling_exceeded` (lithos 4.11, 10.2) names the file's block, although the workspace admits 6; a file block written `waivers: 7` above the workspace `[policy]` value of 6 is `M00128 policy_exceeds_workspace` instead (lithos 10.2, decision N14-L356) |
| write `use std.media.water;` (no `assumed`) | `R26347 assumed_import_unmarked` naming the `water` row (lithos 3.6) |
| cuprite raises `u1` `heat.run` to `0W..=60W` | the row republishes (new `expr_hash`) and the same `check` re-derives the proof: `T_in.hi` = 35 + 211 / 88.1 = 37.40, wall 37.40 + 61 / 104.65 = 37.99, die 37.99 + 60 / 1.07 = 94.07, printed 94.1degC > 85degC: `C53904 thermal_intent_refuted` on `cuprite:sensor_board.part_temp.u1` (state `full`); the node `lug` (hull of `die` and `plate.wall`) is bounded by 94.1degC > 85degC, not attained: `pt.lug` reads `unproved: bound(cool_board.hold)`, printed at the join as `H52402 part_temp_unproved` on `hematite:bracket.part_temp.lug` (state `full`) |
| cuprite lowers `drive_limit motor_a.port` to `0W..=120W` | the row republishes (new `expr_hash`) and the same `check` re-derives the proof: `C53904 thermal_intent_refuted` on `cuprite:esc_a.drive_limit.motor_a.port`: `shaft_power(p1).hi` 150 W > 120 W at `full`; remedies: a smaller pump row, a speed axis `1450rpm..=2500rpm` (power scales with the cube of speed), or cuprite raises the limit |
| delete `shaft:` on `p1` | `F50502 shaft_port_unbound` (`drive_limit motor_a.port` is imported and named by `power`, and no `Pump` binds the port) |
| delete `inertia` on `p1` | `F52301 dynamics_inputs_missing` (`p1` exports `dynamics`) |
| write `hold: pt at plate.wall;` | `F52005 hold_nodes_incomplete` (`lug`, of `die_to_plate.nodes`, stands for `pt.lug`) |
| write `ta -> die -> plate.wall -> plate.ua -> primary@plate.out` (drop `k_mech.die_to_plate`) | `F51403 thermal_edge_missing` between `die` and `plate.wall` |
| remove `air_vent` | `F50207 high_point_unvented` on `supply` |
| `slam` `within 50ms` | the closure is no longer slow against the 30.5 ms window and the flow bound reaches `Q0.hi`: downstream step about 3.6 MPa; the downsurge bound reaches vapour pressure at `ret.in`: `F50604 event_from_two_phase` (report: a bound, not a prediction); the `surge` row and the implicit `rating` rules read `unproved: bound` (`F52010 row_unproved`) |
| cuprite republishes `u1` as `<= 110degC ref .junction` with `theta_jp: 0.34[K/W]..=0.5[K/W]` (cuprite writes it in K/W, N14-C130; the row carries the conductance `2[W/K]..=2.95[W/K]`, lower end 1 / 0.5), chain `ta -> u1.theta_jp -> die -> ..` | `cool` reads `die.u1.junction` = 79.73 + 45 / 2 = 102.23, printed 102.3degC <= 110degC: proved; the same republished row with the chain unchanged (no `theta_jp` edge) is `F51404 thermal_reference_mismatch` |
| delete `node die;` | `R20201 name_unresolved` naming `die` |
| delete `sink_capacity` on `dry_cooler` | `F52501 required_field_missing` (a rejecting element whose `ua` edge ends at a sink) |
| `plate` `ua` with `valid: { flow: 0.5[L/s]..=1.0[L/s] }` | `F50401 correlation_out_of_range` at `idle` (flow 0.46..=0.53 L/s) |
| reject to facility water: add `sinks: { chw: 7degC..=12degC source "site utilities r3" },` to `boundary`, write `sink: boundary.sinks.chw;`, replace `dry_cooler` by `chw_hx` (the same record with `ua: { rated: 400[W/K] +/- 10% ~ norm(2sigma), valid: { flow: 0.2[L/s]..=1.0[L/s] } } source "plate exchanger datasheet"`, `area: 0.5[m^2]` and `sink_capacity: 2000[W/K]..=4000[W/K] source "site utilities r3, facility water 0.5..=1.0 L/s"`) and end the `reject` net at `boundary.sinks.chw` | the loop can run below `temp_amb`: `F52501 required_field_missing` on every element (`heat_gain`, 2.2) and on the net `plate_path` (a cold net, 3.3). With `node die { heat_gain: 0W..=2W source "insulation spec r1" };` in `plate_path` and `heat_gain` on each element (`res` 0W..=40W, `supply` and `ret` 0W..=20W each, `p1` 0W..=10W, `chw_hx` 0W..=10W, `plate` 0W..=5W, `throttle` 0W..=3W, each meter 0W..=2W; 114 W in all, source "insulation spec r1"): `chw_hx` `UA_eff.lo` = 1 / (1/360 + 2e-4/0.5) = 314.6 W/K; `full`: `Q_in.hi` = 196 + 114 + 2 = 312 W, `s.hi` = 1/2611 + 1/2000, `G_rej.lo` = 274.7 W/K, `T_in.hi` = 12 + 312 / 274.7 = 13.14, printed 13.2degC (`idle` 13.1degC); die 13.14 + (46 + 5 + 2) / 104.65 + (45 + 2) / 1.07 = 57.58, printed 57.6degC (the `plate` gain enters at its wall, 3.7, and the net's 2 W is kept whole at the node read, 3.3; `shut` 57.58 + 312 * 8 / 940 = 60.24, printed 60.3degC, `q.hi` keeping the 116 W of gain whole, 3.6) <= 85degC; `lug`, an interior node of `die_to_plate`, adds at most 2 / (4 * 1.07) = 0.47 K to the hull of its ends (3.3); lower enclosures 7degC, inside `valid.temp`; notes `condensation_unchecked(primary)` and `condensation_unchecked(plate_path)` (7degC is below the dew point of 35degC air above about 18% relative humidity, Magnus form); `temp_amb` still covers the board's `ambient` |

### 8.2 BLDC inverter heatsink in a sealed enclosure (thermal only): the negative case
This listing is refuted, on purpose: it is the worked negative case, and 8.2b is the same file with the cooling it needs, every row proved.

Fixtures. The cuprite board `esc_a@r1` publishes `part_temp` rows (`require part_temp q[0]: <= 100degC ref .pad at assumed;` and so on): `q[0]` .. `q[5]` (the six FETs, limit 100degC, `ref .pad`), `drv` (105degC), `mcu` (85degC), every row written `at assumed`; `bounds.heat` per `power_mode`: each FET `drive` 0W..=2.5W (the `fet_40v_2m5` row cuprite 7.19 reads at `phase_limit` 30 A; cuprite 7.19 checks the row's locked-rotor corner by hand at 2.31 W (centred SVM, hot `rds_on` 3.6 mohm); the edit table shows a 5 W row), `brake` 0W..=2.5W (regeneration at `phase_limit` dissipates what driving does, cuprite 7.3), `coast` 0W..=0.05W, `fault_safe` 0W; `drv` 0W..=0.6W / 0.5W / 0.1W / 0.1W; `mcu` 0W..=0.4W in every mode; `board_heat` per mode is the sum of the rows (`drive` 0W..=16W: gate resistors, shunts and the bus capacitor are budgeted inside the `drv` row); board `temp_amb` -20degC..=50degC. The hematite assembly `esc_sink` (the heatsink-wall variant of hematite 15.5's `esc_box`: the same board on four bosses, lid and mates, with the FET heat leaving through a gap pad to a heatsink section of the wall instead of six pedestals; its listing is hematite 15.5a, which computes the eight paths and declares the `part_temp.pad` row below) publishes eight `bound: .lower` paths: `q0_to_sink` .. `q5_to_sink` (one per FET: thermal pad through the board's via array and the gap pad `pad` to the heatsink core, 0.0941[W/K]..=0.1843[W/K] each (0.094187..=0.184275 before display rounding, hematite 15.5a), `nodes [pcb, pad]`, `to: sink.base`) (in these hematite names `sink` is the heatsink part; the fluorite `sink:` row is the outside air), `sink_to_wall` (heatsink flange on the enclosure floor, 2.0153[W/K]..=3.9317[W/K], `nodes [sink]`, `from: sink.flange_top`, `to: base.floor`), `pcb_to_wall` (board to floor through one thermal standoff, 0.5155[W/K]..=0.9952[W/K], `nodes [standoff]`, `from: pcb.far_face`, `to: base.floor`); and `part_temp.pad: -40degC..=120degC`. Its `mass_props` carry publishes the `surface` entries the two wall films and the radiation edge are bound to (hematite decision N14-H56): `base.surface.area` 0[m^2]..=0.0128[m^2] (exact fragment: the boundaries of its floor block, window block and four bosses at their upper sizes sum to 12728 mm^2) and `lid.surface.area` 0.0205[m^2] (the CAD producer's value; the lid is a STEP body, and under hematite 1.3 (decision N14-H73) no reader exists in v0 or v0.5, so until the lid is drawn in exact primitives hematite publishes no `surface` for it and an `of:` naming `m.lid` has nothing to read: the lid figures below are the contract for a toolchain with a reader; an open box 84.4 x 54.4 x 22.2 mm outside and 79.6 x 49.6 x 19.8 mm inside has 20462 mm^2 with its rim). The enclosure is that lid on that floor: 0.0144 m^2 faces outside air (the lid's five outer faces 10754 mm^2, the floor's outer face less the window 3718 mm^2) and 0.0109 m^2 faces the sealed air (the lid's five inner faces 9064 mm^2, the free inner floor 1888 mm^2). The board is cuprite's `esc_a@r1`, outline 80 x 50 mm (cuprite 7.19): 0.008 m^2 over both faces. The heatsink is part of the enclosure wall: its fins face outside air; the board sits in sealed internal air. The heatsink is drawn in hematite as its 28 x 28 mm envelope, so its fin area is in no export; its film is the datasheet `g` edge (2.4, Surface binding).
```fluorite
use cuprite:esc_a@r1.part_temp as ta;
use hematite:esc_sink.conductances as k_mech;
use hematite:esc_sink.part_temp as pt;
use hematite:esc_sink.mass_props as m;      // surface areas of base and lid (2.4, Surface binding)

system esc_cooling {
    boundary {
        temp_amb: -20degC..=50degC source "product spec 4.2 (outside air)",
        absorbed_flux: 0[W/m^2] source "product spec 4.2: shaded mounting, no direct sun and no hot neighbour",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;           // the six FETs (the cuprite part array is named q, for transistor; not the heat field q: of 8.0) lumped on the node tab (hypothesis lumped(tab)); each is read at tab.q[k], which coincides with tab
        cool: ta[drv, mcu] at pcb;    // board parts on the board node
        hold: pt.pad at [k_mech.q0_to_sink.nodes, k_mech.q1_to_sink.nodes, k_mech.q2_to_sink.nodes,
                         k_mech.q3_to_sink.nodes, k_mech.q4_to_sink.nodes, k_mech.q5_to_sink.nodes];
        sink: boundary.temp_amb;
    }
    thermal housing refines keep_cool {
        node tab;  node hs;  node pcb;  node air;  node wall;
        assume(thermally_isolated, nodes: [tab, pcb], because: "power copper and logic copper are separated by a routed slot, layout r1; lateral path under 0.02 W/K by hand estimate", expires: "2027-06-30");
        ta[q] -> tab;
        tab -> k_mech.q0_to_sink -> hs;  tab -> k_mech.q1_to_sink -> hs;  tab -> k_mech.q2_to_sink -> hs;   // six parallel paths,
        tab -> k_mech.q3_to_sink -> hs;  tab -> k_mech.q4_to_sink -> hs;  tab -> k_mech.q5_to_sink -> hs;   // one per FET column
        hs -> g(0.30[W/K]..=0.50[W/K] source "heatsink datasheet fig 2, natural convection, vertical fins, 5..80 K rise", valid: { d_temp: 5K..=80K }) -> boundary.temp_amb;
        hs -> k_mech.sink_to_wall -> wall;
        ta[drv, mcu] -> pcb;
        pcb -> convect(area: 0.008[m^2], h: 2.0[W/(m^2*K)]..=3.0[W/(m^2*K)] source "board 80 x 50 mm, both faces (cuprite board_mech outline); h from vendor app note, still air in a closed box", valid: { d_temp: 1K..=40K }) -> air;   // the board is no hematite part: no of:, note area_unbound
        pcb -> k_mech.pcb_to_wall -> wall;
        air -> convect(area: 0.010[m^2], of: [m.base, m.lid], h: 1.0[W/(m^2*K)]..=7.0[W/(m^2*K)] source "natural convection, vertical plate band, 0.5..60 K; inside faces from enclosure drawing r1", valid: { d_temp: 0.5K..=60K }) -> wall;
        wall -> convect(area: 0.014[m^2], of: [m.base, m.lid], h: 1.0[W/(m^2*K)]..=7.0[W/(m^2*K)] source "as above; outside faces", valid: { d_temp: 0.5K..=60K }) -> boundary.temp_amb;
        wall -> radiate(area: 0.014[m^2], of: [m.base, m.lid], emissivity: 0.85..=0.90, view: 1.0 source "black anodised, hematite finish row; convex wall with no facing surface, enclosure drawing r1", to: boundary.temp_amb) -> boundary.temp_amb;
    }
}
```
Compile. The area check runs first (2.4): each wall film is at or below 0.0128 + 0.0205 = 0.0333 m^2, the two `convect` edges with an `of:` sum to 0.024 m^2 and the one `radiate` edge is 0.014 m^2, all at or below 0.0333 m^2; `pcb__air` names no surface and prints `area_unbound(pcb__air)`. The net has junctions (`tab` and `hs` joined by six parallel paths, `wall` joining three paths, `pcb` two) and is solved by the interval linear solve with the merge hull over the `bound: .lower` records. The six FET records join the same two nodes, so they merge into one lower edge of 6 * 0.094187 = 0.5651 W/K (3.3, Parallel merge); with `sink_to_wall` and `pcb_to_wall` that leaves k = 3 lower edges and 8 combinations per corner (the eight records unmerged took 256 and gave the same hull; `lower_edge_combos_max` is 8 edges, CANON K72, and a ninth distinct lower edge would be `F51407 lower_records_exceeded`). Each path's interior nodes are qualified by the path (`k_mech.q0_to_sink.pcb`, `k_mech.q0_to_sink.pad`), so the via column `pcb` of a path is not the net's node `pcb`. Upper enclosures (computed temperature ranges, not the housing) are evaluated at both corners of `temp_amb`; the maximum is at 50degC (at -20degC the radiation lower value is 0.0437 W/K and the rise is 71.4 K against 66.5 K, far less than the 70 K between the corners; the outer film difference reaches 44.8 K there, inside its 60 K edge). Radiation lower value `0.85 * 4 * 5.67e-8 * (323.15 K)^3 * 0.014 m^2` = 0.0910 W/K; upper value from the first pass's wall bound 89.5degC: `0.90 * 5.67e-8 * 0.014 * (362.65^2 + 323.15^2) * (362.65 + 323.15)` = 0.1156 W/K. The board film is 0.008 m^2 * 2..3 W/(m^2*K) = 0.016..=0.024 W/K; the inner wall film 0.010..=0.070 W/K; the outer wall film 0.014..=0.098 W/K. Heat per state: `drive` 15 W at `tab`, 1.0 W at `pcb`; `brake` 15 W, 0.9 W; `coast` 0.3 W, 0.5 W; `safe` 0 W, 0.5 W. The table is the `temp_amb` 50degC corner, in degC.
| State | `tab` (`tab.q[k]`) | `hs` | `pcb` (`pcb.drv`, `pcb.mcu`) | `air` | `wall` | Widened edges (`below_box`) |
|---|---|---|---|---|---|---|
| `drive` | 116.5 | 89.9 | 91.5 | 91.5 | 89.5 | `pcb__air`, `air__wall` (their enclosed differences reach 0 at the merge corners of `pcb_to_wall`); heatsink dT 22.42..=39.9 K and outer convect dT 21.19..=39.5 K inside their boxes |
| `brake` | 116.2 | 89.7 | 91.0 | 91.0 | 89.3 | `pcb__air`, `air__wall` (as `drive`); heatsink dT 22.28..=39.7 K and outer convect dT 21.03..=39.3 K inside their boxes |
| `coast` | 58.3 | 57.8 | 58.6 | 58.6 | 57.7 | `pcb__air`, `air__wall`, `hs__temp_amb` (heatsink dT reaches 1.11 K, under its 5 K edge); outer convect dT 1.14..=7.62 K inside its box, so `wall__temp_amb` is not widened |
| `safe` | 54.8 | 54.8 | 55.8 | 55.8 | 54.8 | as `coast` (heatsink dT reaches 0.67 K; outer convect dT 0.71..=4.76 K) |
Verdicts. The listing does not hold, and that is the result. Total sink conductance at the lower values is 0.30 (heatsink) + 0.014 + 0.0910 (wall film and radiation) = 0.405 W/K for 16 W, a rise near 40 K before the FET paths add theirs.
- `part_temp.q[k]`: `tab` 116.5degC > 100degC at `drive`. The six paths in parallel are 0.5651 W/K at their lower values, so the tab sits 15 / 0.5651 = 26.5 K above `hs`. The bound is attained at a written-band corner (the paths, the heatsink film, the outer film and the radiation edge at their lower values; 114.3degC with the radiation edge at its upper value instead), a witness (3.1): `C53904 thermal_intent_refuted` on `cuprite:esc_a.part_temp.q[0]` .. `q[5]`, state `drive` (`brake` 116.2degC is refuted as well and is not named twice, 3.1).
- `mcu`: `pcb` bounded by 91.5degC (a merge corner of `sink_to_wall`) and 90.8degC at a written-band corner (88.4degC with the radiation edge at its upper value) > 85degC: `C53904 thermal_intent_refuted` on `cuprite:esc_a.part_temp.mcu` (`drive`).
- `drv`: 91.5 <= 105degC, proved (it reads `pcb`: no edge separates `pcb.drv`, `pcb.mcu` from it).
- hematite `part_temp.pad`: `pad` is an interior node of each `q<k>_to_sink`, enclosed by the hull of `tab` and `hs`, at most 116.5degC and at least -20degC (`temp_amb.lo`; heat inputs are non-negative), inside -40..=120: proved.

The two proved rows print `proved grade=assumed [authored, waiver]`: the net-level waiver is a leaf of every row that reads a node of its net (2.4), and the causes are the film bands and areas, the emissivity and view factor, `lumped(tab)`, `lumped(pcb)` and the `thermally_isolated` waiver. Every `bounds.heat` key is run by a state. `air` carries no source and both its edges are widened, so it is enclosed by the hull of `pcb` and `wall` (passive node, 3.3). `hil_debt` per row prints from `.sens` (dominant edges for the FET rows: the six `q<k>_to_sink` paths, 26.5 K of the 66.5 K rise at `drive`, then `hs__temp_amb`).

Why this example is refuted (decision N14-F58). Before the area check existed this listing claimed 0.06 m^2 inside and 0.08 m^2 outside for an 84 x 54 mm box, and a board film of 0.8..1.2 W/K for a board whose two faces give 0.016..0.024 W/K. On those numbers every row was proved (`tab` 97.3degC). Nothing compared an `area` with a body, so a fivefold error passed with a `source` string on it. The areas above are the ones the hematite body has, and with them the box cannot shed 16 W at 50degC. The edit table shows what `of:` refuses and one cuprite row that the net does prove; 8.2b keeps the 15 W and adds the cooling.

Expected diagnostics: `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` and `mcu` (`drive`); notes `below_box` as tabled and `area_unbound(pcb__air)`; one counted waiver (`thermally_isolated`; the net reads no package row), so the workspace sets `[policy] waivers = 1` or higher (lithos 10.2).

Edits (each applied alone):
| Edit | Result |
|---|---|
| the areas of the earlier revision, bound to the body: `air -> convect(area: 0.06[m^2], of: [m.base, m.lid], ..)` and `area: 0.08[m^2]` on the two `wall` edges | `F51409 area_exceeds_surface` on `air__wall` (0.06 m^2 against 0.0333 m^2), on `wall__temp_amb` and on `wall__temp_amb__2` (0.08 m^2 each), and on the `convect` sum (0.14 m^2). With the three `of:` arguments deleted the same areas compile, three more `area_unbound` notes print, and the solve returns `tab` 97.3, `hs` 70.7, `pcb` 69.8, `wall` 67.8degC at `drive`: every row reads proved on a wall the part does not have. The note is the only trace; binding the edge is what turns it into a refusal |
| cuprite republishes each FET `drive` and `brake` row as `0W..=1.5W` (a lower `phase_limit`, about 23 A by the square law on conduction loss; cuprite's number) | 9 W at `tab`, 1.0 W at `pcb` (`drive`): `tab` 90.9, `hs` 74.9, `pcb` 76.7, `wall` 74.7degC (the tab 9 / 0.5651 = 16.0 K above `hs`); `brake` `tab` 90.6degC. `q[0]` .. `q[5]` 90.9 <= 100degC, `mcu` 76.7 <= 85degC, `drv` and `pt.pad` proved, each `proved grade=assumed [authored, waiver]`. This enclosure proves 9 W of FET heat, not 15 W |
| heatsink edge from the datasheet resistance as printed: `r(1.8[K/W]..=2.4[K/W] source "Rth at 75 K rise", valid: { d_temp: 20K..=80K })` (the conductance 0.4166..=0.5556 W/K) | at `drive` the heatsink dT is 20.92..=30.9 K, inside the box by 0.92 K, so the edge is taken at its band: `hs` 80.9, `tab` 107.5degC > 100degC, attained at a written-band corner (106.3degC with the radiation edge at its upper value): `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` (`drive`); `pcb` 82.7degC <= 85degC, so `mcu` is proved. In `coast` and `safe` the dT falls to 1.02 K and 0.62 K, the edge is widened to `0..=0.5556` (note `below_box(hs__temp_amb)`) and the bounds are the listing's. A resistance quoted at 75 K rise is credited only where the rise stays in its box; were the rise 1 K lower at `drive`, the edge would widen and the wall alone would carry the 16 W |
| delete `pcb -> k_mech.pcb_to_wall -> wall` | `pcb__air` and `air__wall` become cut edges (3.3): all of the board's 1.0 W (`drive`) crosses both, so neither is widened and no `F51405 sink_path_unguaranteed` arises; their differences are bounded by `max(1 K, 1.0 W / 0.016 W/K)` = 62.5 K and `max(0.5 K, 1.0 W / 0.010 W/K)` = 100 K, above the 40 K and 60 K upper edges of their boxes: `F50401 correlation_out_of_range` on `pcb__air` and on `air__wall` (`drive`; `brake` 56.3 K and 90 K likewise). A 0.008 m^2 board cannot pass a watt to still air inside either film's band, and no bound is printed |
| delete the `radiate` edge | `drive`: `tab` 127.5, `hs` 101.0, `pcb` 103.1, `wall` 101.1degC; the outer convect dT reaches 51.1 K, inside its 60 K edge. `coast`: the heatsink edge is widened as in the listing, and the only sink conductance left with a positive lower value is the outer film at 0.014 W/K: `wall` 107.2, `tab` 107.9, `pcb` 108.2degC, bounds reached only with the widened edge at 0 (53.8degC at most on the written bands). `q[0]` .. `q[5]` and `mcu` stay refuted at `drive`; `drv` reads `unproved: bound(keep_cool.cool__2)` (108.2degC > 105degC in `coast`, a bound) and `pt.pad` `unproved: bound(keep_cool.hold)` (127.5degC > 120degC, a hull): `C53905 thermal_intent_unproved` and `H52402 part_temp_unproved` at the join. Omitting radiation is conservative; here it costs 11 K at `drive` and two more rows |
| hematite republishes `q0_to_sink` .. `q5_to_sink` with `bound: .upper` | `F51406 conductance_not_lower` (report) naming the six paths; `tab` and `pad` depend on them, so `q[0]` .. `q[5]` read `unproved: conductance_upper(q0_to_sink)` and `pt.pad` likewise; `hs`, `pcb`, `wall` do not depend on them (all FET heat crosses them together whatever their values), so `drv` stays proved and `mcu` stays refuted as in the listing; the join prints `C53905 thermal_intent_unproved` for the six FET rows and `H52402 part_temp_unproved` for `pad` |
| add a state `stall: { case: ta.drive, holds_for: 10s source "stall timeout" }` entered by an event from `coast` | the net reachable from the sources has junctions: `F50602 no_steady_state` (reason `net_not_chain`); remedies: a `trace` carry (grade `estimated`), or a separate thermal net holding the FET chain alone with `node hs { c: .. source ".." }` as its lump, which the chain RC bound covers |
| write `hold: pt.pad at hs;` | `F52005 hold_nodes_incomplete` (`pad`, of each `q<k>_to_sink.nodes`, stands for the part) |
| hematite 15.5a with the 15.5 pad grade (`gap pad ds r2`, k 3.0..=3.5): each `q<k>_to_sink` 0.0775[W/K]..=0.1529[W/K], six in parallel 0.4652 W/K at their lower values | `drive`: `tab` 89.9 + 15 / 0.4652, printed 122.2degC > 100degC: `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` (22 K over instead of 16.5 K); `brake` 121.9degC; `pt.pad` is now bounded by 122.2degC > 120degC (a hull, not attained): `unproved: bound(keep_cool.hold)`, `H52402 part_temp_unproved`; `drv`, `mcu` unchanged (all FET heat reaches `hs` whatever the path values) |
| keep one FET path: `tab -> k_mech.q0_to_sink -> hs;` alone, with `hold: pt.pad at [k_mech.q0_to_sink.nodes];` | one via column carries all 15 W: `tab` 89.9 + 15 / 0.094187, printed 249.2degC (`drive`), 249.0degC (`brake`): `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]`; `pad` bounded by 249.2degC > 120degC (hull of `tab` and `hs`, not attained): `pt.pad` reads `unproved: bound(keep_cool.hold)`, `H52402 part_temp_unproved` at the join (`drive`) |
| write `cool: ta[q] at tab <= 95degC;` | `F51102 limit_restated` |
| cuprite publishes `boundary { temp_amb: -40degC..=60degC }` | `F51103 ambient_uncovered` on `sink` |
| cuprite republishes `board_heat.drive` as `0W..=17.5W` (shunt and capacitor losses listed on no row) | the nets place 16 W of 17.5 W: every `ta` row reads `unproved: heat_unplaced(drive)`, and the join prints `C53905 thermal_intent_unproved` for all eight. With `ta.rest -> pcb;` added the heat is placed and the verdicts return: `pcb` carries 2.5 W at `drive`; `tab` 120.1, `hs` 93.5, `pcb` 98.1, `wall` 93.3degC: `q[0]` .. `q[5]` and `mcu` refuted (`C53904 thermal_intent_refuted`), `drv` 98.1 <= 105degC proved |
| cuprite republishes each FET `drive` row as `0W..=5W` (a six-step or full-duty stall row: 30 A squared times 3.6 mohm = 3.24 W plus switching, rounded up) | 30 W at `tab`, 1 W at `pcb`. The outer convect dT reaches 76.6 K at `temp_amb` 50degC, above its 60 K edge (and at -20degC the heatsink dT reaches 87.0 K, above its 80 K edge): `F50401 correlation_out_of_range` on `wall__temp_amb` (`drive`), an error: outside a film's box no bound is known (3.3), so the system does not build and no verdict is printed. The remedy is a band sourced over the larger rise; the rows are then refuted on numbers |
| add a `Fan` element, or a `Duct` | `F10001 construct_outside_tier` (v0.5); an `airflow` axis read by an edge's `valid` box is v0, and 8.2b uses it |
| delete the `assume(thermally_isolated, ..)` line | `tab` and `pcb` both carry sources of `ta` and no edge joins them directly: `F51408 coupling_undeclared` |
| replace the waiver by `tab -> g(0.05[W/K]..=0.30[W/K] source "board lateral conduction across the slot bridge, layout r1") -> pcb;` | `drive`: heat leaves `tab` into `pcb`. `tab` at most 114.4degC, `pcb` at most 98.3degC (91.5degC without the edge): the FET rows stay refuted, `mcu` is 13.3 K over instead of 6.5 K, `drv` 98.3 <= 105degC stays proved, and no waiver is counted. An omitted edge between a hot and a cool source node is the one omission that is not conservative |
| attach each FET at its own path: `ta.q[0] -> k_mech.q0_to_sink -> hs;` .. `ta.q[5] -> k_mech.q5_to_sink -> hs;`, `cool: ta[q];`, delete `node tab` and the `ta[q] -> tab;` and `tab -> ..` statements | the waiver names the deleted `tab` (kept as written: `R20201 name_unresolved`; deleted: `F51408 coupling_undeclared`, the six attachment nodes and `pcb` being seven source nodes of `cuprite:esc_a@r1` with no direct edge), so it becomes `assume(thermally_isolated, nodes: [k_mech.q0_to_sink.in, k_mech.q1_to_sink.in, k_mech.q2_to_sink.in, k_mech.q3_to_sink.in, k_mech.q4_to_sink.in, k_mech.q5_to_sink.in, pcb], because: "..", expires: "..");`, whose `because` must now also justify FET-to-FET isolation (still one counted waiver). With it: the same numbers while the six heats are alike (each `k_mech.q<k>_to_sink.in` = `hs` + 2.5 / 0.094187 = 116.5degC at `drive`; no two of the six records join the same two nodes now, so none merge and k = 8), and `lumped(tab)` leaves the causes. If cuprite republishes `q[0]` and `q[3]` as `0W..=5W` and the others as `0W..=1.25W` (a stalled rotor, 15 W in all): `k_mech.q0_to_sink.in` = 89.9 + 5 / 0.094187, printed 143.0degC: `C53904 thermal_intent_refuted` on `q[0]` and `q[3]` by 43 K, not 16.5 K, and `pt.pad` reads `unproved: bound(keep_cool.hold)` (the hull of `k_mech.q0_to_sink.in` and `hs` reaches 143.0degC, not attained). The lumped listing still prints 116.5degC for that board, which is why a lumped node grades `assumed` |
| `absorbed_flux: 0[W/m^2]..=600[W/m^2] source "unshaded mounting, absorptivity 0.9"` | up to 600 * 0.014 = 8.4 W enters at `wall` beside the 16 W of the board; the outer convect difference reaches 61.4 K, above its 60 K edge: `F50401 correlation_out_of_range` on `wall__temp_amb` at `drive`. The shaded-mount zero is an input of every row, and it is on the page with a source |
| delete `view:` or `absorbed_flux` | `F52501 required_field_missing` |

### 8.2b The same enclosure with a fan: the file as it ships
8.2 is the negative case. The fix is more cooling at the one sink edge that carries the heat: a fan blows through the heatsink fins, outside the sealed box. In v0 a fan is not an element (`Fan` is v0.5); its air speed is a sourced `boundary` axis and the heatsink edge is the datasheet's forced-air resistance, boxed by that axis (2.4). Two lines of the 8.2 listing change and the system keeps its name, so the rows that name `fluorite:esc_cooling` as their prover (cuprite 7.19, hematite 15.5a) read this file.
```fluorite
    boundary {
        temp_amb: -20degC..=50degC source "product spec 4.2 (outside air)",
        absorbed_flux: 0[W/m^2] source "product spec 4.2: shaded mounting, no direct sun and no hot neighbour",
        airflow_fins: 2[m/s]..=4[m/s] source "fan datasheet at the fin stack's pressure drop, 12 V +/- 10%; a hypothesis: nothing in v0 computes it",
        states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }],
    }
    // ..
        hs -> r(1.0[K/W]..=1.5[K/W] source "heatsink datasheet fig 3, air through the fins at 2..4 m/s", valid: { airflow: boundary.airflow_fins }) -> boundary.temp_amb;
```
Assumed values. The resistance band 1.0..1.5 K/W and the 2..4 m/s axis are illustrative, like every load of this section; they were chosen so the rows close with a few kelvin of margin, and no catalogue part was consulted. The areas, the hematite `surface` values and the eight path bands are those of 8.2 (themselves fixture values, decision N14-F58). The fan is assumed to run in every state.

Compile. The area check, the parallel merge (k = 3) and the two widened films are as in 8.2. The heatsink edge is `1/1.5..=1/1.0` = 0.6666..=1.0 W/K; it reads an `airflow` box, not a `d_temp` box, so it is never widened and is a guaranteed sink path in every state. Total sink conductance at the lower values is 0.6666 + 0.014 + 0.0910 = 0.772 W/K (0.405 in 8.2). Radiation upper value from the first pass's wall bound 70.8degC: 0.1062 W/K. The table is the `temp_amb` 50degC corner, in degC; at -20degC every node is at most 28.7degC and the outer film difference at most 22.1 K.
| State | `tab` (`tab.q[k]`) | `hs` | `pcb` (`pcb.drv`, `pcb.mcu`) | `air` | `wall` | Widened edges (`below_box`) |
|---|---|---|---|---|---|---|
| `drive` | 97.4 | 70.9 | 72.7 | 72.7 | 70.8 | `pcb__air`, `air__wall`; outer convect dT 12.63..=20.8 K inside its box |
| `brake` | 97.3 | 70.7 | 72.4 | 72.4 | 70.7 | as `drive` |
| `coast` | 51.6 | 51.1 | 52.2 | 52.2 | 51.2 | `pcb__air`, `air__wall`; outer convect dT 0.66..=1.2 K inside its box |
| `safe` | 50.7 | 50.7 | 51.9 | 51.9 | 50.9 | `pcb__air`, `air__wall`, `wall__temp_amb` (outer convect dT reaches 0.41 K, under its 0.5 K edge; the heatsink edge and the radiation edge still sink the wall) |
Verdicts, every row at its worst state `drive`:
- `part_temp.q[k]`: `tab` 97.4degC <= 100degC, proved (2.6 K margin). The tab sits 15 / 0.5651 = 26.5 K above `hs`, as in 8.2: the fan moved `hs` from 89.9 to 70.9degC and nothing else.
- `mcu`: `pcb` 72.7degC <= 85degC, proved. `drv`: 72.7degC <= 105degC, proved.
- hematite `part_temp.pad`: the hull of `tab` and `hs`, at most 97.4degC and at least -20degC, inside -40..=120: proved.

Each row prints `proved grade=assumed [authored, waiver]`; the causes are those of 8.2 with the forced-air band and its axis in place of the natural-convection band. Emits `Proof@1 thermal_intent` (`proved`) for `cuprite:esc_a.part_temp.q[0]` .. `q[5]`, `.drv`, `.mcu` and `hematite:esc_sink.part_temp.pad`. Expected diagnostics: none; notes `below_box` as tabled and `area_unbound(pcb__air)`; one counted waiver (`thermally_isolated`). The fan itself is the unproved part, and the file says so in one place: the `source` of `airflow_fins`. A stopped fan is not a state of this file; it is the 8.2 listing.

Edits (each applied alone to the 8.2b file):
| Edit | Result |
|---|---|
| the fan stops: restore the 8.2 line `hs -> g(0.30[W/K]..=0.50[W/K] .., valid: { d_temp: 5K..=80K }) -> boundary.temp_amb;` | the 8.2 listing: `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` (`tab` 116.5degC) and `mcu` |
| a slower fan, the datasheet figure at 1..2 m/s: `r(1.4[K/W]..=1.8[K/W] ..)` with `airflow_fins: 1[m/s]..=2[m/s]` | `drive`: `hs` 74.4, `tab` 100.9degC > 100degC, attained at a written-band corner (100.3degC with the radiation edge at its upper value): `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` by 0.9 K; `mcu` (`pcb` 76.2degC), `drv` and `pt.pad` stay proved. The listing's rows hold up to an upper resistance of 1.7 K/W (`tab` 99.8degC) |
| delete the `airflow_fins` entry and keep the edge | `R20201 name_unresolved` naming `boundary.airflow_fins` |
| write the forced-air figure with no box: `r(1.0[K/W]..=1.5[K/W] source "..")` | legal, and the same numbers: the edge then claims its band at any air speed, and only its `source` string says a fan is needed. The box puts the condition in the case space, where `lithos why` prints it |
| cuprite republishes each FET `drive` and `brake` row as `0W..=3W` | 18 W at `tab`: `hs` 74.8, `tab` 74.8 + 18 / 0.5651, printed 106.6degC > 100degC (106.0degC with the radiation edge at its upper value): `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]` (`drive`); `mcu` 76.6degC proved |
| hematite 15.5a with the 15.5 pad grade (each `q<k>_to_sink` 0.0775[W/K]..=0.1529[W/K], six in parallel 0.465 W/K) | `hs` unchanged at 70.9; `tab` 70.9 + 15 / 0.465, printed 103.1degC > 100degC (102.6degC with the radiation edge at its upper value): `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]`; `pt.pad` bounded by 103.1degC <= 120degC, proved. With the fan on, the gap pad is the edge that decides |
| add a `Fan` element | `F10001 construct_outside_tier` (v0.5) |

### 8.3 Failure: heat with nowhere to go
1. Liquid. In 8.1 delete `dry_cooler` and the `reject` net. The loop holds no `Exchanger` with `heat: out -> wall` reaching the sink: `F52004 heat_unrejected` on `primary` ("takes 154 W at `idle`; no rejecting element reaching the sink").
   Variant: keep the dry cooler with its `ua` rated `20[W/K] +/- 10% ~ norm(2sigma)`: `UA_eff.lo` = 1 / (1/18 + 2e-4/2.0) = 17.97 W/K; at `full` `s.hi` = 1/2611 + 1/300 = 0.003716 K/W and `G_rej.lo` = (1 - exp(-17.97 * 0.003716)) / 0.003716 = 17.3 W/K; `T_in.hi` = 35 + 196 / 17.3 = 46.33, printed 46.4degC, above `valid.temp` 40degC, as at `idle` (`G_rej.lo` 17.35 W/K, 35 + 154 / 17.35 = 43.88, printed 43.9degC): `R25901 outside_validity_domain` on each loop node above 40degC (state `idle`, the first, 3.1). Widen `valid.temp` to `5degC..=60degC`: die 46.33 + 46 / 104.65 + 45 / 1.07 = 88.83, printed 88.9degC > 85degC: `C53904 thermal_intent_refuted` on `u1` (`full`); `lug` (hull of `die` and `plate.wall`) is bounded by 88.9degC, not attained: `H52402 part_temp_unproved` at the join; `lithos why` names `dry_cooler.ua` as the dominant edge. A weak rejector is a refuted or unproved limit, never `F52004 heat_unrejected`.
   Variant: two loops coupled by an `Exchanger2` whose other loop has no rejecting element: `F52004 heat_unrejected` names the cycle of sides.
2. Thermal only. In the 8.2 listing delete both `wall ->` edges and the `hs -> g(..)` edge: no edge reaches a sink: `F51401 thermal_chain_unsunk`. Delete only the two `wall ->` edges and keep `hs -> g(..)`: every node still reaches the sink through `hs`, so numbers decide: all 16 W leaves through the heatsink edge, `hs` = 50 + 16 / 0.30 = 103.34, printed 103.4degC (heatsink dT 32..=53.4 K, inside its box), `tab` 103.34 + 15 / 0.5651, printed 129.9degC > 100degC, `pcb` 103.34 + 1 / 0.5155 + 1 / 2.0153, printed 105.8degC > 85degC and > 105degC: `C53904 thermal_intent_refuted` on `q[0]` .. `q[5]`, `mcu` and `drv` (state `drive`); `pt.pad` (bounded by 129.9degC, the hull of `tab` and `hs`, not attained) reads `unproved: bound(keep_cool.hold)`: `H52402 part_temp_unproved` at the join (`drive`). Delete `pcb -> k_mech.pcb_to_wall -> wall` instead: the board's heat still reaches the sink through the cut edges `pcb__air` and `air__wall` (3.3), whose differences then leave their boxes: `F50401 correlation_out_of_range` on both (the 8.2 edit row).

### 8.4 Transient: pump trip with a check valve and a `holds_for` state
Extend 8.1 with a state, an event, a check valve and a tank raised above the high point (the rest of the file unchanged):
```fluorite
    boundary {
        p_ref: 101.3kPa source "site survey 2026-05",
        temp_amb: 15degC..=35degC source "enclosure spec r1 (floor); ASHRAE 2021 2A cooling design day (ceiling)",
        states: [idle: { case: ta.sleep }, full: { case: ta.run },
                 shut: { throttle.pos: 0, case: ta.run, holds_for: 8s source "valve restart procedure r2" },
                 pump_trip: { p1.speed: 0rpm, throttle.pos: 0.8, case: ta.run, holds_for: 25s source "trip study r1" }],
        events: { slam: full -> shut { throttle.pos: 0.8 -> 0 within 6s source "actuator datasheet r3" },
                  trip: full -> pump_trip { p1.speed: 2900rpm -> 0rpm within 3s source "trip study r1" } },
        life: 0h..=80_000h source "service plan r2",
    }
    // ..
        res: Tank { level: 2.2m..=2.5m source "tank drawing r2", vented: true }   // raised above the 2 m high point (8.1 has 1.5m..=1.8m)
        -> p1: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: 2900rpm source "motor nameplate",
                      shaft: cuprite:esc_a@r1.motor_a.port, inertia: 2.0e-4[kg*m^2]..=3.2e-4[kg*m^2] source "pump ds r2",
                      passage: { length: 0.3m, area: 8.0e-4[m^2] } source "pump datasheet" }
        -> cv1: CheckValve { dp: 2kPa..=5kPa, closure: 20ms..=60ms, passage: { length: 0.12m, area: 5.5e-4[m^2] } } source "swing check valve datasheet r2"
        -> pg1: Meter { }   // ..
```
Operating point: `cv1` adds up to 5 kPa to the loss side, so the lower flows are 0.460 (`idle`) and 0.630 L/s (`full`); the printed 0.46 and 0.63 L/s of 8.1 stand, and the `throttle` Reynolds number is at least 27,400 (8.1 without `cv1`: 27,600). Temperature (RC bound, 3.6; the net reachable from `ta` is a series chain). `pump_trip` keeps `case: ta.run` and the `throttle` opening 0.8 from `full` (no step-up; `trip` changes `p1.speed` only, 2.7, and the opening is written because every state needs one, 5.1). The pump is stopped, so `q.hi` is the 46 W board alone (`u1` and `ta.rest`). Source side: 79.73 + 46 * 25 / 940 = 80.96, printed 81.0degC <= 85degC: proved (grade `assumed`: besides the 8.1 causes, `holds_for` is an authored fact, 3.6). Wall side: 37.67 + 46 * 25 / 497 = 39.99degC, inside `valid.temp` 40degC (a `holds_for: 30s` gives 40.45degC: `R25901 outside_validity_domain`; the bound admits at most (40 - 37.67) * 497 / 46 = 25.1 s). With the pump stopped the vent sits at its hydrostatic value, 101.3 + 992 * 9.81 * (2.2 - 2) / 1000 = 103.2 kPa, at or above `p_ref`: `vent_positive(supply)` holds. `shut` as in 8.1. Both states are exempt from flow rules; `sub` is evaluated at the wall bound; `npsh` only on a running pump (none in `pump_trip`).

Pressure (`surge` over `boundary.events`):
- `slam`: the window law, `proved(bound)` (8.1; the check valve's passage adds `0.12 / 5.5e-4` = 218.2 1/m to the upstream sum, 23,258.8 1/m: `L_eff` 18.61 m and the upstream window 31.0 ms grow, the narrowest passage does not change; `k_up` = 1.269, `dp_v.hi` = 426.6 kPa, steps 26.21 and 47.20 kPa, printed 26.3 and 47.3 kPa, the smallest pair at that digit that satisfies `F(s) <= s` together with `g0` rounded up to 9.81 as in 8.1; at 9.80665 the pair 26.3 and 47.2 also does).
- `trip`: the pump-trip law (3.8): `dv_w <= 2 * g0 * H_trip / a.lo` (`H_trip` is `p1`'s 36 m) = 2 * 9.81 * 36 / 1000 = 0.70632 m/s (`g0` is rounded up to 9.81 as in 8.1, and `a.lo` is 1000 m/s: the discharge column holds `plate`, whose own band starts there, as in the downstream column of 8.1); step `rho.hi * a.hi * dv_w` = 1000 * 1400 * 0.70632 = 988.85, printed 988.9 kPa, inside the 10 bar limit. Columns (3.8): the suction column is empty (`res` feeds `p1` directly); the discharge column is the nine elements `cv1`, `pg1`, `fm`, `supply`, `throttle`, `plate`, `ret`, `dry_cooler`, `pg2` (`throttle` is a `Valve` and needs no `passage`), each with a downsurge of 988.9 kPa. Fall check: over `full` and `pump_trip` no node of the column holds more than 101.3 + 1000 * 9.81 * 2.5 / 1000 + 353.2 = 479.0 kPa (the tank at its upper level plus the shutoff dp of 8.1), and 479.0 - 988.9 < 7.4, so the fall bound reaches vapour pressure at every node and the law bound of `trip` is proved at no element. `F50604 event_from_two_phase` (report: a bound, not a prediction; one for the event) names `ret.in`: the lowest pressure of the column is the hydrostatic 103.2 kPa of the 2 m level in `pump_trip` (above), held at every port from `supply.out` to `ret.in`, and `ret.in` is the last of them in source order. The `surge` row reads `unproved: bound(cool_board.surge)` for `trip`; `surge_cases` holds `marker: unbounded` for `trip` at the nine elements (`p1` and `res` have no entry, 6.1); the implicit rules read `unproved: bound(primary.rating(supply))` and `unproved: bound(primary.rating(ret))` for `trip` (3.8). No v0 law bounds the reverse flow after the trip: `F50603 event_unbounded` (report, hypothesis `no reverse flow`, at `p1`; 3.8).
- Remedy, as the ladder intends: add `carry trip_trace: Trace role value = derived feldspar.hydraulic.trace(primary, event: trip, method: .moc, nodes: 400, grid_tol: 2%);`. The method-of-characteristics producer computes the rundown from `p1`'s `inertia` and power curve (the event's `within` is not an input) to the end of `pump_trip`'s 25 s (the default `t_end`, 3.8), is rerun with 800 nodes and must agree within `grid_tol` (`F50605 trace_discretisation_unconverged` otherwise). Its `predicts` band (illustrative: discharge-side minimum 61 kPa absolute, above the 7.4 kPa vapour pressure, and every traced pressure inside `valid.p`, 3.2) supplies the `trip` entries: the trace is a leaf of class `model` (`estimated`, posture `simulated(feldspar.hydraulic.trace)`, 3.8 Outcome); the row's grade stays `assumed`, because its authored leaves are lower; `F50604 event_from_two_phase` is lifted because the traced minimum stays single-phase, and `F50603 event_unbounded` because the trace supplies the entries (3.8); admission is the one admit rule (`[policy] min_grade`, lithos 4.6). `surge_cases` exports `trip` as `simulated` at the nine elements (the entries the law left `unbounded`) and `slam` as `proved(bound)`, untouched by the trace; hematite reads them as load cases and recomputes none. The trace closes fluorite's `surge` row and nothing in hematite: a hematite strength row over any `<element>.trip` entry of this loop is written `simulated(..)` by hematite (note `surge_traced <element>.trip`, hematite 2.3) and does not release; one over a `proved(bound)` entry (here `slam`) does (lithos 2.4.3). No v0 law proves a pump trip (3.8), so no v0 analysis releases a strength row over `trip`. A wall row that must release states its load another way (hematite 14.4): a design pressure authored in the hematite `boundary` for the trip; or `slam` or the `pressure_envelope`, which state the wall under the closure or the steady states only. On the fluorite side the trace closes the `surge` row (the traced pressure change against 10 bar) and the implicit rules `primary.rating(supply)` and `primary.rating(ret)` (the traced `p_hi` against 16 barg). `plate` is an `Exchanger` and has no `rating` field (2.2), so nothing in either product compares the traced pressure with the cold plate's wall: the `source` of the authored design pressure is the only record.

Expected diagnostics before the trace: `F50604 event_from_two_phase` (report), one for `trip`, naming `ret.in`; `F50603 event_unbounded` (report), one for `trip` (hypothesis `no reverse flow`, at `p1`); `surge_cases` holds `trip` as `unbounded` at its nine elements; three rows printed under `F52010 row_unproved` (report at `check`, error under `check --release`): the `surge` row `unproved: bound(cool_board.surge)` and the implicit rules `unproved: bound(primary.rating(supply))` and `unproved: bound(primary.rating(ret))`. After the trace: none; the nine `trip` entries read `simulated`; the `surge` row and the two `rating` rules print `proved grade=assumed [authored; estimated: model]`, posture `simulated(feldspar.hydraulic.trace)` (3.8 Outcome; lithos 4.6: the grade is `assumed` from the authored facts, and the trace adds `estimated: model`; `slam` is still closed by the window law and its entries stay `proved(bound)`, but a row that reads the trace for `trip` is never `proved(bound)`, 2.9). Counted waivers: the six of 8.1.

Edits (applied to the file before the trace):
| Edit | Result |
|---|---|
| delete `cv1` | the diagnostics before the trace; a trace whose pump flow enclosure reaches below zero is `F50603 event_unbounded` (hypothesis `pump reverse flow`, 3.8) |
| `holds_for: 10min` on `pump_trip` | wetted node 37.67 + 46 * 600 / 497 = 93.21, printed 93.3degC: one `R25901 outside_validity_domain`, at that node (`ret.in`, 2.3; state `pump_trip`); die bound 79.73 + 46 * 600 / 940 = 109.10, printed 109.1degC (an RC bound, not a witness): `u1` reads `unproved: bound(cool_board.cool)`, `C53905 thermal_intent_unproved` at the join; `lug` (source side, 109.1degC) and `plate.wall` (93.3degC) are bounded above 85degC: `H52402 part_temp_unproved` on `lug` and `cold_plate` (state `pump_trip`) |
| `trace` with `nodes: 2` | `F50605 trace_discretisation_unconverged` (the 4-node rerun moves the minimum pressure beyond `grid_tol`) |
| `trace` with `t_end: 2s` | the trace supplies no entry (2 s is before the end of `pump_trip`'s 25 s, 3.8): the diagnostics before the trace |
| keep the 8.1 tank (`level: 1.5m..=1.8m`) | `F52009 rule_counterexample` (implicit rule `vent_positive(supply)`, state `pump_trip`): 101.3 + 1000 * 9.81 * (1.5 - 2) / 1000 = 96.4 kPa < `p_ref` 101.3 kPa; the vent draws air whenever the pump stops |
| delete `inertia` on `p1` (with the trace) | `F52501 required_field_missing` (a traced trip computes the rundown from it) and `F52301 dynamics_inputs_missing` (`p1` exports `dynamics`) |

### 8.5 Parallel pumps, shared speed and pump dynamics
The smallest loop. A flow-only question (`flow: >= <q> at <pipe>;`) still needs: `p_ref` (a gauge flownet), `temp_amb` and a `sink:` row; a `medium` with its pinned implementation and `valid` box, and the `[engines]` line of `feldspar-media` (lithos 10.1); a `Tank` (the datum); and a rejecting `Exchanger` with its wall net, because a running pump's shaft power is heat the loop must give up (3.7). A speed axis also needs `affinity_ratio`, in the file's `policy` block or the workspace policy (2.7). 8.0b is the one-pump form with its workspace files. The listing below is that loop, with two pumps.
```fluorite
use std.media.water assumed;

policy { waivers: 3, affinity_ratio: 0.5..=1.0 source "pump vendor affinity note" }

system twin_pump {
    boundary {
        p_ref: 101.3kPa source "site survey 2026-05",
        temp_amb: 10degC..=30degC source "plant room spec r1",
        states: [run],
        p2_speed: 1450rpm..=2900rpm source "VFD range, drive sheet r2",
        p3_speed: 1450rpm..=2900rpm source "VFD range, drive sheet r2",
    }
    medium cw: Medium from water { formulation: .iapws95, implementation: coolprop("6.6.0"),
        valid: { temp: 5degC..=60degC, p: 20kPa..=600kPa }, }
    demand supply: Demand over boundary.states {
        flow: >= 0.6[L/s] at main;
        sink: boundary.temp_amb;
        medium: cw;
    }
    flownet loop: Hydraulic(medium: cw, p_kind: .gauge) refines supply {
        res: Tank { level: 1.0m..=1.2m source "tank drawing r3", vented: true }
        -> spl: Split
        -> [p2: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: boundary.p2_speed,
                       inertia: 2.0e-4[kg*m^2]..=3.2e-4[kg*m^2] source "pump ds r2" },
            p3: Pump { curve: derived std.pumps.band("grundfos.cm3-4", grade: .iso9906_2b), speed: boundary.p3_speed,
                       inertia: 2.0e-4[kg*m^2]..=3.2e-4[kg*m^2] source "pump ds r2" }]
           share .equal controlled_by quartzite:plant_fw in_modes [pumping]   // quartzite mode names, not fluorite states
        -> hdr: Join
        -> main: Pipe { length: 20m..=20.2m source "layout r4", d_inner: 40.9mm..=41.1mm source "ASME B36.10 DN40 sch40",
                        roughness: 0.0015mm..=0.007mm source "new commercial steel, Moody chart range", regime: .worst_case }
        -> cooler: Exchanger { dp: { rated: 6kPa..=9kPa, at: 1.0[L/s] } source "cooler datasheet", ua: { rated: 300[W/K]..=360[W/K], valid: { flow: 0.5[L/s]..=2.0[L/s] } } source "cooler datasheet", area: 3.0[m^2] source "cooler datasheet", heat: out -> wall, sink_capacity: 800[W/K]..=1000[W/K] source "cooler datasheet, air side",
                               fouling: 0[m^2*K/W]..=1e-4[m^2*K/W] source "TEMA closed-loop treated water" }
        -> res;
    }
    thermal reject { loop@cooler.out -> cooler.ua -> boundary.temp_amb; }
    carry p2.dynamics: Dynamics role value = pump_dynamics(loop.p2);
}
```
The file's `policy` block holds the affinity band (a workspace row `policy.fluorite.affinity_ratio` would serve every file that writes none). Compile: the derived graph has a parallel list, so the compiler requests the operating point from `feldspar.network.op_point` (`NetworkOp@1`, subject `fluorite:twin_pump.loop.network_op`) (one carry, one point per state and speed corner), the producer's local operating point (3.2: `estimated`, note `local_op`); rows over the speed axes read `proved(affinity)` (printed `proved(affinity) grade=assumed [authored; estimated: model]`: the hypotheses `affinity(p2)` and `affinity(p3)`, the cooler records and the roughness are authored facts, 2.10; the operating point and the `water` envelope are `model` leaves). The `flow` row at its worst corner, both pumps at 1450 rpm: by affinity the lower head band of each pump is `8m - 55m * pow(q / 1[L/s], 2)`, so the pair gives `8m - 13.75m * pow(Q / 1[L/s], 2)`; against the highest resistance (`main` at 20.2 m and 40.9 mm with the upper roughness and friction, `regime: .worst_case`; the cooler at `9kPa * max(Q/at, (Q/at)^2)`) the operating-point enclosure has its lower flow edge at 0.718, printed 0.71 L/s >= 0.6 L/s: proved. The upper band admits at most 2 * sqrt(9 / 50) = 0.85 L/s at that corner, so a `>= 1.0[L/s]` row is not proved there (edit row). The share row is the hypothesis that couples the two axes: the case space takes `p2_speed == p3_speed` (one diagonal axis), which quartzite's proof proves. The share emits the obligation row `fluorite:twin_pump.speed_sync.loop.p2` (text `p2.speed == p3.speed in_modes [pumping]`, `proved_by quartzite:plant_fw`; `pumping` is a mode of the quartzite program, not the fluorite state `run`). `p2.dynamics` exports `Dynamics@1` at `fluorite:twin_pump.p2.dynamics#fit=0` (the pre-fit generation) with `load_torque(omega)` from the band's power curve over the speed axis and `inertia` from the field plus the `fluid_inertia` term. The two pumps run in every state, so the energy rule needs the rejector; no elevation change, no high point.

Expected diagnostics: none from fluorite. Three counted waivers on the conformance fixture (slug `assumed_row`, 2.10): `std.media` `water`, `std.pumps` `grundfos.cm3-4` (`p2`, first reader; `p3` adds none) and the `std.fittings` correlation row `colebrook` (`main`); the file's `policy` admits three and the workspace sets `[policy] waivers = 3` or higher (lithos 10.2). At the ledger join, with no quartzite proof present: `F50608 speed_sync_unproved` (emitter kernel). With the quartzite program `plant_fw` proving the row: none.

Edits:
| Edit | Result |
|---|---|
| write `share .equal` alone | `F50606 share_unowned` |
| `flow: >= 1.0[L/s] at main;` | `F52010 row_unproved` (`unproved: bound(supply.flow)`) at state `run`: at corner `p2_speed` = `p3_speed` = 1450 rpm the producer's point is at most 0.85 L/s (the upper head band `9m - 50m * pow(q / 1[L/s], 2)` per pump into zero resistance), and a `network_op` value is not a witness (3.1) |
| delete the `share` clause | the axes are independent: the case space is the four speed corners and no `speed_sync` row is emitted. At `p2_speed` 1450 rpm, `p3_speed` 2900 rpm the header head is at most 2.0 m (highest resistance, both pumps at their upper bands), below `p2`'s lowest half-speed shutoff head 8 m (affinity), so `p2` still delivers forward, at least 0.33 L/s: no diagnostic. A loop whose resistance lifts the header above 8 m at that corner (a throttled branch) shows `F50302 flow_reversal_undeclared` on `p2` (its default `.zero_flow_ok` admits no reverse flow) |
| `plant_fw` drives `p2` and `p3` from two timer channels | `F50607 speed_sync_refuted` (emitter quartzite) |
| delete `inertia` on `p2` | `F52301 dynamics_inputs_missing` |
| `p2_speed: 0rpm..=2900rpm` | `F50401 correlation_out_of_range` (speed ratio 0..=1 outside `affinity_ratio`) |
| delete `affinity_ratio` from the `policy` block, in a workspace with no `policy.fluorite.affinity_ratio` | `F50401 correlation_out_of_range` naming the affinity hypothesis (2.7) |
| cuprite composes `compose load = fluorite:twin_pump.p2.dynamics` (no pin) | `R26332 fit_unpinned` (cuprite read site) |
