# hematite -- language specification (v22, normative), part 2

Status: current

Continues `HEMATITE_SPEC.md` (sections 0-12). This part: 13 grammar and keywords, 14 diagnostics, 15 worked examples. `HEMATITE_SPEC_part3.md` holds 16 cut, 17 parity plan, 18 implementation notes, 19 decision register and appendices A-C.

## 13. Grammar and keywords

<a id="131-ebnf-h-d83"></a>

### 13.1 EBNF (H-D83; a delta since decision N14-H57)
This section is the hematite delta over the shared grammar ([lithos 3, consolidated EBNF](../lithos/03_syntax/grammar.ebnf.md)), in the style of cuprite 7.3a. The shared productions are not repeated: tokens, `expr`, `quantity`, `signed_quantity`, `band` (with `+/-` and `~ <distribution>`), `interval`, `number`, `str`, `enum` (a dotted word), `bool`, `ident`, `qualified_name` (dot-separated identifiers with optional `[n]` indices), `subject_ref`, `row_ref`, `package_ref`, `carry_path`, `source` with its `locator`, `use` (`use_decl`, with `as` and `assumed`), `require` with the kernel clauses, `carry` (`carry_decl`), `policy`, `assume(..)` (`assume_stmt`), `assumed(..)`, `select` (`select_stmt`), `any_of`, `correlated`, the `..x` spread (legal in every record and typed-noun body, lithos 3.6; 5.3 uses it for contact records) and `unmodelled` (`unmodelled_decl`, CANON K34 verbatim). Every production below is normative; a form that appears in an example and has no production here or in lithos 3 is a defect of the example. Several fields are optional in the syntax only so that the semantic rule can name the missing words (the code is given in a comment).

Restrictions hematite places on a shared form (anything else the shared form admits is admitted):

| Shared form | hematite admits | Outside it |
|---|---|---|
| `use` | a package path, or a subject id with `as`; `assumed` exactly when the package origin is `.assumed` (lithos 3.6, N14-L366). No `{x, Y}` label list, no `over`. A `#fit=` pin is written at the read site (11.6), never on the line | `R10201 syntax_unexpected` |
| `require` inside a `check` | `require <name>: <expr> [over <temp set>] [at wc \| at rss(k sigma)] [evidence <carry>];`. No `proved_by`: the row is closed by its kind's closing step and by nothing else (2.4, lithos N14-L98) | `R10201 syntax_unexpected` |
| `require <row_kind> <subject>: ..` (exported row, lithos 3.6) | one row kind, `part_temp`, at assembly scope; the claim is an interval; `source` and `proved_by` are required; `at` takes a grade name `proved \| estimated \| assumed` (lithos 4.6), never a posture | `R10201 syntax_unexpected` |
| `at` | a posture `wc` or `rss(k sigma)` on a check row (4.2); a grade on a `part_temp` row. `at q(p)` is not a hematite posture | `R10201 syntax_unexpected` |
| `~ <distribution>` | `norm(k sigma)`, `uniform` (4.1) | `R10318 retired_distribution_word` |
| `policy { .. }` | file level only, once, before the first `material`, `part` or `assembly` (2.1, N14-H62); any `[policy]` key in any order, `..std.policy` first when written | `R10201 syntax_unexpected` |
| `valid` | the record key `valid: { <axis>: a..=b }` (`material`, `dynamics`, `fatigue_curve` rows); there is no `valid { }` block and no `valid <box>;` clause | `R10201 syntax_unexpected` |

```
file            := use_decl* [policy_decl] (material_decl | part_decl | assembly_decl)+      // a file-scope material or part is a definition (2.1); at least one assembly_decl. use_decl, policy_decl: shared (use cuprite:esc_a@r1.board_mech as pcb;  use std.tol.iso;  use shop.example.materials as mat assumed;  policy { waivers: 1 })
assembly_decl   := "assembly" ident "{" boundary_decl asm_item* "}" [";"]
boundary_decl   := "boundary" "{" boundary_entry ("," boundary_entry)* [","] "}"
boundary_entry  := ident ":" (band | quantity | interval) "source" locator
                 | ident ":" "part_temp" "." ident                       // a row reference carries no source: the row does (temp_op: part_temp.lug)
                 | ident ":" load_case "source" locator
load_case       := "load_case" "{" lc_field ("," lc_field)* [","] "}"
lc_field        := "f" ":" vector | "m" ":" vector | "at" ":" datum_ref
                 | "pressure" ":" (band | carry_path) "on" datum_ref
                 | "factor" ":" number ["source" locator]                      // no source: H51301 factor_without_source
vector          := "[" signed_quantity "," signed_quantity "," signed_quantity "]" ["in" frame_ref]   // no frame: H51501 vector_without_frame
asm_item        := frame_decl | material_decl | part_decl | part_use | datum_decl | mate_decl | fit_decl | stack_decl
                 | load_path_decl | heat_path_decl | keep_decl | route_decl | check_decl | unmodelled_decl
                 | dynamics_decl | carry_decl | part_temp_row | correlated_decl | view_decl | contact_decl
                 | select_stmt | assume_stmt | asm_drawing | for_item                    // carry_decl (schema as a type_ident: Conductances, MechIntent; a record, or "=" "derived" producer_call ";"), correlated_decl, select_stmt, assume_stmt, unmodelled_decl: shared
frame_decl      := "frame" ident ";"
                 | "frame" ident "from" ident "by" pose ";"
                 | "frame" ident "." "drf" "from" "datums" "(" datum_ref ["," datum_ref ["," datum_ref]] ")" ";"
frame_ref       := "frame" "." ident | ident "." "drf"
pose            := "pose" "(" "t" ":" "[" tol_quantity "," tol_quantity "," tol_quantity "]" ["," "r" ":" rotation] ")"
rotation        := rot ("*" rot)*
rot             := ("rot_x" | "rot_y" | "rot_z") "(" quantity ")"
material_decl   := "material" ident ":" ("Alloy" | "Polymer" | "Elastomer") "from" row_ref "{" mat_field ("," mat_field)* [","] "}" [";"]
mat_field       := "condition" ":" enum | "product_form" ":" enum | "thickness" ":" interval | "orientation" ":" enum
                 | "valid" ":" "{" "temp" ":" interval "}" | ident ":" prop_rows
prop_rows       := prop_value | "[" prop_row ("," prop_row)* "]"
prop_row        := "{" "temp" ":" interval "," prop_value "}"
prop_value      := (quantity | band | basquin) ["basis" basis_word | "typ"] ["source" locator]   // a strength field (12.1) with no basis, or any field with typ: H50301 allowable_without_basis when read; on any other field `basis` is optional and no rule reads it (N14-H65)
basquin         := "basquin" "(" "sf" ":" band "," "b" ":" band ")"
basis_word      := ".a_basis" | ".b_basis" | ".s_basis" | ".min_spec"
                                                                             // `locator` is the lithos 3.6 locator (a string or a qualified call such as mmpds("3.6.2.0(b)")); hematite adds "derived" "(" str ")", legal on `shear_yield` only (12.1)
part_decl       := "part" ident ":" "Solid" "{" part_head datum_decl* edge_decl* body_decl "}" [";"]
                 | "part" ident ":" "Instrument" "{" instr_field ("," instr_field)* [","] "}" [";"]           // v0.5
part_use        := "part" ident "=" ident ["in" frame_ref] ";"                // an instance of a file-scope part; datums are <instance>.<datum>
part_head       := "material" ":" ident ","
                   ["item" ":" str "rev" str ","]                                                       // absent at release: note item_unidentified
                   ["drawing" ":" str "rev" str "cites" str ","]                                        // release: H52501 characteristics_uncited, H52502 characteristics_stale
                   ["tolerancing" ":" std_word ["tables" package_ref] ","]                              // absent: H50201 tolerancing_missing
                   ["general_tolerance" ":" (enum | "+/-" quantity) ","]
                   "process" ":" "any_of" "(" row_ref ("," row_ref)* ")" ","
                   ["pull" ":" datum_ref ","]                                                           // required when a listed process row has draft_min: H52105 draft_missing
std_word        := ".asme_y14_5_2018" | ".iso_gps" "(" (".independency" | ".envelope") ")"
instr_field     := "measures" ":" qualified_name | "accuracy" ":" quantity | "origin" ":" enum ["(" args ")"]     // accuracy: the expanded uncertainty of one reading, in the unit of the measured quantity (10.3; was `u:`, N14-H61)
                 | "source" locator | "expires" ":" str
datum_decl      := "datum" ident ":" ("Plane" | "Axis" | "Point") ["in" frame_ref]
                   ("{" datum_field ("," datum_field)* [","] "}" [";"] | ";")      // rule T: a body ends at its `}`; a `;` after it is accepted and dropped by `lithos fmt`
datum_field     := "perpendicular" ":" datum_ref | "parallel" ":" datum_ref | "coaxial" ":" datum_ref
                 | "dist" "(" datum_ref ")" ":" tol_quantity ["basic"]
                 | "angle" "(" datum_ref ")" ":" tol_quantity
                 | "pos" ":" axis "=" tol_quantity ["basic"]
                 | "pos_window" ":" axis "=" interval
                 | "normal" ":" axis
                 | "d" ":" tol_quantity
                 | "position" ":" quantity modifier ["in" frame_ref]                // no DRF: H51502 position_without_drf
                 | "flatness" ":" quantity | "perpendicularity" ":" quantity
                 | "wear" ":" "drift" "(" interval "over" "boundary" "." ident ")"
                 | "tapped" ":" ident | "drill_depth" ":" tol_quantity | "tap_chamfer" ":" tol_quantity | "countersink" ":" tol_quantity      // written bare: a minimum (drill_depth) or a maximum (tap_chamfer, countersink), 5.4
                 | "finish" ":" "{" "process" ":" enum "," "t" ":" interval "," "growth" ":" interval "," "conductive" ":" bool
                   ["," "emissivity" ":" interval] "}" "source" locator
                 | "made_by" ":" enum
                 | zone_key ":" quantity [modifier] ["in" frame_ref]         // transcribed, not modelled: unproved: zone_unsupported(<key>) on every row that reads the datum's location, orientation or form (4.6, N14-H66)
zone_key        := "straightness" | "circularity" | "cylindricity" | "parallelism" | "angularity" | "profile_line" | "profile_surface"
                 | "circular_runout" | "total_runout"
axis            := ["+" | "-"] ("x" | "y" | "z")
modifier        := "rfs" | "mmc" | "lmc"
datum_ref       := qualified_name                                           // lug.hole_a, pcb.q[0].thermal_pad.opposite, assembly.rack_plane
tol_quantity    := signed_quantity ["+/-" (quantity | class_literal)] ["~" distribution]      // distribution: shared; hematite admits norm(k sigma) and uniform
                 | signed_quantity ".tol" "(" signed_quantity "," signed_quantity ")" ["~" distribution]
                 | interval
                 | signed_quantity "+/-" "auto"                              // v0.5
class_literal   := /[A-Za-z]{1,2}[0-9]{1,2}/                                // H7, f7, js15; lexed as a class only after "+/-"
edge_decl       := "edge" ident ":" ("Blend" | "Chamfer" | "Break" | "Bend") "{" "between" ":" "[" datum_ref "," datum_ref "]" ","
                   ("r" | "size" | "max") ":" tol_quantity "}" [";"]         // Bend: v0.5
body_decl       := "body" ":" (producer_body ["bounding" csg] | csg) "on" "skeleton" ";"
producer_body   := "feldspar" "." "cad" "." "step" "(" str "," "units" ":" enum "," "shape_tol" ":" quantity ["," "placed" ":" pose] ")" ["assumed" "(" "body_unread" "," waiver_args ")"]   // waiver_args: the shared because:, expires: (lithos 3.6). Parses; unread until a STEP reader exists (1.3, N14-H73); `assumed(body_unread, ..)` is the release waiver
for_item        := "for" ident "in" int ".." ["="] int "{" (for_item | datum_decl | edge_decl | part_use | mate_decl | fit_decl | stack_decl | keep_decl | check_decl)* "}"   // 3.9 (N14-H76); in a part: datum_decl, edge_decl only. An instance is named <ident>"["<int expr>"]"
csg             := primitive ("+" primitive | "-" (primitive | through_cut))*      // `+` is set union (operands may overlap; the overlap is counted once), `-` set difference (3.3)
through_cut     := "cylinder" "(" "axis" ":" datum_ref ["," "d" ":" tol_quantity] ")"        // no l, between or span: unbounded along the axis; after `-` only (3.3, N14-M235)
primitive       := block | plate | cylinder | tube | lug
block           := "block" "(" "on" ":" datum_ref "," "size" ":" "[" tol_quantity "," tol_quantity "," tol_quantity "]" anchor ")"
                 | "block" "(" "between" ":" "[" datum_ref "," datum_ref "]" "," "size" ":" "[" tol_quantity "," tol_quantity "]" anchor ")"
plate           := "plate" "(" "on" ":" datum_ref "," "size" ":" "[" tol_quantity "," tol_quantity "]" "," "t" ":" tol_quantity anchor ")"
anchor          := ["," "from" ":" "[" datum_ref "," datum_ref "]"] ["," "offset" ":" "[" signed_quantity "," signed_quantity "]"]
cylinder        := "cylinder" "(" "axis" ":" datum_ref ","
                       ("l" ":" tol_quantity | "between" ":" "[" datum_ref "," datum_ref "]" | "from" ":" datum_ref "," "span" ":" interval)
                       ["," "d" ":" tol_quantity] ")"
                 | "cylinder" "(" "between" ":" "[" datum_ref "," datum_ref "]" "," "d" ":" tol_quantity ")"
tube            := "tube" "(" "axis" ":" datum_ref "," "between" ":" "[" datum_ref "," datum_ref "]" "," "d_out" ":" tol_quantity "," "d_in" ":" tol_quantity ")"
lug             := "lug" "(" "face" ":" datum_ref "," "hole" ":" datum_ref "," "toward" ":" axis "," "w" ":" tol_quantity ","
                   "t" ":" tol_quantity "," "e" ":" tol_quantity ")"
mate_decl       := "mate" ident ":" mate_kind "{" "a" ":" datum_ref "," "b" ":" datum_ref ("," mate_field)* [","] "}" [";"]
                 | "mate" ident "=" carry_path "as" "Connector" "{" "paths" ":" path_list "}" [";"]
mate_kind       := "Fixed" | "Fastened" | "Pinned" | "Sliding" | "Pressed" | "Rolling"     // Rolling: v0.5
mate_field      := "paths" ":" path_list                                    // absent: H52001 mate_paths_missing
                 | "fasteners" ":" (row_ref | "[" row_ref ("," row_ref)* "]")
                 | "fit" ":" ident | "bearing" ":" row_ref | "axis" ":" datum_ref | "hole" ":" datum_ref | "align" ":" quantity "+/-" quantity "source" locator   // nominal 0 (flush, `0mm +/- 0.05mm`); any other nominal: R10201 syntax_unexpected
                 | "engagement_min" ":" expr ["source" locator]                // absent where required: H52013 engagement_min_missing
                 | "contact" ":" (ident | contact_rec)                         // ident: a named contact record (5.3)
path_list       := "none" | "[" proj ("," proj)* "]"                          // `paths: none`: a placement-only mate (5.2; `[]` is retired, N14-H71)
proj            := "stack" | "load" | "heat"
contact_decl    := "contact" ident "=" contact_rec ";"                        // a named contact record at assembly scope (5.3, N14-H64)
contact_rec     := "{" [".." ident ","] contact_field ("," contact_field)* [","] "}" ["source" locator]    // `..<name>` spreads a named record, later entries override; the `source` after `}` covers every field with none of its own (lithos 3.6); incomplete after the spread: H52005 contact_incomplete
contact_field   := "area" ":" band | "roughness" ":" "Ra" "(" quantity ")" | "pressure" ":" band ["source" locator]
                 | "interface" ":" interface | "overlap" ":" band "source" locator
interface       := ".dry" "(" ["h_contact" ":" band] ")"
                 | ".filler" "(" filler_arg ("," filler_arg)* ")"
                 | ".face" "(" "r_contact" ":" band ")"                        // one face of a filler part (5.3, N14-H67)
filler_arg      := "k" ":" band | "t" ":" (band | ident "." "wc") | "r_contact" ":" band | "impedance" ":" band "@" band
fit_decl        := "fit" ident ":" ("Clearance" | "Transition" | "Interference") ["over" temp_set] "{" "hole" ":" datum_ref "," "shaft" ":" datum_ref      // no over: H50701 fit_without_temperature
                   [","] "}" [";"]
stack_decl      := "stack" ident "=" "gap" "(" datum_ref "," datum_ref ")" "along" axis "in" frame_ref
                   ["through" "[" ident ("," ident)* "]"] ["chain" "[" contributor ("," contributor)* "]"] ["over" temp_set] ";"
contributor     := qualified_name ["." "dist" "(" ident ")"]
temp_set        := "boundary" "." ident | "{" ident ":" (band | "part_temp" "." ident) ("," ident ":" (band | "part_temp" "." ident))* "}"
load_path_decl  := "load_path" ident "=" "path" "(" datum_ref "->" datum_ref ")" ";"
heat_path_decl  := "heat_path" ident "=" hp_node ("->" hp_node)* ["over" band] ";"      // the shared edge spelling (lithos 3.3; N14-H58); `over`: N14-H50 (5.7)
hp_node         := ident                                                     // a mate
                 | "conduct" "(" ident "," "len" ":" (band | qualified_name) "," "area" ":" band "," "source_area" ":" band ")"
                 | datum_ref                                                  // an end datum: first or last node only, and always a qualified name (<part>.<datum>, assembly.<datum>, <alias>.<..>)
keep_decl       := ("keepout" | "keepin") ident ":" "Box" "{" "on" ":" datum_ref "," "size" ":" "[" quantity "," quantity "," quantity "]" anchor "}" [";"]
route_decl      := "route" ident ":" carry_path "{" "through" ":" "[" qualified_name ("," qualified_name)* "]" ","
                   "waypoints" ":" "[" waypoint ("," waypoint)* "]" "}" [";"]
waypoint        := ident ":" "[" quantity "," quantity "," quantity "]" "in" frame_ref ["bend_r" band]
check_decl      := "check" ident ":" check_kind "(" [args] ")" ["within" "(" ident ")"] "{" (check_key ",")* require_row* "}" [";"]
check_kind      := "fit" | "stack" | "clearance" | "floating_fastener" | "fixed_fastener" | "engagement" | "static" | "buckling"
                 | "fatigue" | "bearing_life" | "mass" | "cutout" | "route" | "access" | "disjoint" | "edge" | "inspectable"
check_key       := "method" ":" mode ("+" mode)*
                 | key_word ":" (band | quantity | number | enum ["(" args ")"] | "[" expr ("," expr)* "]") ["source" locator]
key_word        := "end_fixity" | "mean_stress" | "surface" | "size" | "reliability" | "damage_limit" | "a_iso" | "c_dyn"
                 | "kind" | "load_factors" | "stress_concentration" | "transverse_efficiency" | "crippling_coefficient" | "bearing_diameter"
mode            := "net_section_tension" | "bearing_stress" | "shear_out" | "transverse" | "web_crippling" | "axial" | "bending"
                 | "torsion" | "thin_wall_pressure" | "von_mises" | "tresca" | "max_principal" | ".euler" | ".johnson"
require_row     := "require" ident ":" expr ["over" temp_set] [at_clause] ["evidence" ident] ";"      // the shared require, restricted as in the table above; at_clause: "at" ("wc" | "rss" "(" number "sigma" ")")
dynamics_decl   := "dynamics" ident "side" "plant" "{" "interface" "O" "=" "[" ident ("," ident)* "]" ";" dyn_param*
                   [unmodelled_decl] "valid" ":" "{" box_entry ("," box_entry)* "}" ";" "}" [";"]      // `valid:` is the record key of `material` (N14-H59)
dyn_param       := ("inertia" | "stiffness" | "damping") ":" (band "source" locator | carry_path) ";"     // carry_path: a field of a MassProps carry of the assembly (11.6)
                 | "friction" ":" friction_term ("+" friction_term)* ";"
friction_term   := ("viscous" "(" "b" ":" band ")" | "coulomb" "(" "tc" ":" band ")") "source" locator
box_entry       := ident ":" (interval | "boundary" "." ident)
producer_call   := qualified_name "(" [args] ")"
part_temp_row   := "require" "part_temp" ident ":" interval row_clause+ ";"      // the shared exported row (lithos 3.6; N14-H60): require part_temp lug: -40degC..=85degC source "thermal ICD r1" proved_by fluorite:chiller_loop at assumed;
row_clause      := "source" locator | "proved_by" subject_ref | "at" ident       // `source` and `proved_by` required, once each; `at <grade>` (lithos 4.6): the least grade the proof must reach, absent: proved; the ident is `proved`, `estimated` or `assumed`, and a posture or another word here is R10201 syntax_unexpected, raised by the hematite front end (the shared PEG admits any word after `at`)
asm_drawing     := "drawing" ":" str "rev" str "cites" str ","                    // the assembly drawing (10.4), a record entry: `,` (lithos 3.1 T2), also when it is the last item before `}`; release: H52501 characteristics_uncited, H52502 characteristics_stale
view_decl       := "view" ("section" | "limits" | "characteristics" | "diff" | "bom" | "heat" | "explode" | "flat" | "inspect") "(" args ")" ";"   // heat, explode, flat, inspect: v0.5; bom: v1
```

Terminators: A bodiless declaration ends with `;`; a declaration with a body ends at its `}` (a `;` after it is accepted on input and dropped by `lithos fmt`). The declarations are `datum`, `edge`, `body`, `mate`, `contact`, `stack`, `load_path`, `heat_path`, `keepout`, `keepin`, `route`, `frame`, `require part_temp` and `view` (lithos 3.1, principle 6, decision U-D67; the assembly `drawing:` entry is not a declaration: it is a record entry and ends with `,`, rule T2): `datum a: Plane;` and `datum b: Plane { parallel: a }` are both complete; container blocks end with `}`, and a container that is a declaration (a head and a name: `assembly`, `material`, `part`, `fit`, `check`, `dynamics`) also accepts a `;` after its `}`, dropped by `lithos fmt` (lithos 3.1 T1); the container blocks are `assembly`, `boundary`, `material`, `part`, `fit`, `check`, `unmodelled`, `dynamics`, `carry` with braces, `policy` and `correlated`. A malformed construct is `R10201 syntax_unexpected`.

### 13.2 Keyword table (newbie reading; veteran note; decision)
| keyword | reads as (newbie) | veteran | decision |
|---|---|---|---|
| `assembly`, `part`, `material`, `frame`, `mate`, `fit`, `stack`, `check`, `require`, `boundary`, `process`, `made_by`, `route`, `keepout`, `keepin`, `load_case`, `load_path`, `heat_path` | guessable | domain words | kept; `fit` keeps its ISO meaning beside the kernel `#fit=` (prose says "fit pin" / "hole-shaft fit", H-D16); `stack` and `edge` mean other things in quartzite and galena, never in one file |
| `datum` | a reference | the GD&T word | kept; glossary |
| `body` | the solid | B-rep body | renamed from `skin` (read as a coating) |
| `bounding` | a bounding box | an exact solid that contains the body | renamed from `bracket:` (nov14 N7, blind poll B144: readers took `bracket` for a part); a clause, no colon |
| `tolerancing: .asme_y14_5_2018` | which tolerancing rules | GD&T standard | renamed from `gdt:` |
| `general_tolerance: .iso2768_m` | tolerance when none is written | ISO 2768 class | renamed from `general_class:` |
| `tables std.tol.iso` | where class numbers come from | ISO 286 tables | -- |
| `perpendicular`, `parallel`, `coaxial`, `dist(..)`, `angle(..)`, `pos`, `pos_window`, `normal` | guessable | fine | `perp`, `coax` spelled out |
| `basic` | opaque | Y14.5 basic dimension | kept (standard word; glossary) |
| `position: .. mmc in lug.drf`, `rfs`, `mmc`, `lmc`, `flatness`, `perpendicularity` | modifiers opaque | exact GD&T | kept; the modifiers have no synonyms |
| `+/- H7 ~ norm(3sigma)` | class plus distribution | ISO class, 3-sigma normal | kernel spelling |
| `at wc`, `at rss(3sigma)` | opaque abbreviations | worst case, root sum square | kernel claim grammar; glossary |
| `paths: [stack, load, heat]`, `paths: none` | which analyses cross this joint; `none`: no analysis crosses it | projections | renamed from `carries:`; the empty case is `none`, never `[]`, which readers took for "no stack path" (poll S9.5, N14-H71) |
| `through [m1, m2]` (stack) | the mates the gap passes through | path pin | renamed from `via` |
| `chain [..]` | the expected contributors | assertion | kept |
| `conduct(part, len:, area:, source_area:)` | conduction through the part's bulk | 1D bulk term | renamed from `through(..)`, then from `bulk(..)` (nov14 N6, blind poll B187: 5 of 6 wrote `conduction`) |
| `heat_path h = a -> b -> c [over <band>];` | heat goes from a to b to c | series chain | the shared edge spelling (lithos 3.3); the list with `from` / `to` ends is retired (N14-H58) |
| `contact: { area, roughness: Ra(..), pressure, interface: .dry(..) \| .filler(..) \| .face(..) }`, `contact <name> = { .. };`, `contact: <name>`, `contact: { ..<name>, area: .. }` | guessable | TIM is a filler; `.face` is one face of a filler part | `.tim` -> `.filler`; `finish: Ra` -> `roughness: Ra`; named record and spread N14-H64; `.face` N14-H67 |
| `fasteners`, `engagement_min`, `tapped`, `drill_depth`, `tap_chamfer`, `countersink` | guessable, except `tap_chamfer`: weak (it names the tap's bottom lead, not a mouth chamfer; `countersink` is the mouth; 5.4) | trade words | `lead` -> `tap_chamfer` |
| `Fixed`, `Fastened`, `Pinned`, `Sliding`, `Pressed`, `Rolling`, `Connector` | guessable | fine | `Mated` -> `Connector` |
| `Clearance`, `Transition`, `Interference`, `over boundary.temp_op` | guessable | ISO fit types | `t_op` -> `temp_op`, `t_ref` -> `temp_ref` |
| `margin` | the safety margin | margin of safety | renamed from `ms` |
| `method: net_section_tension + bearing_stress + shear_out` | readable | lug modes | `bearing_stress`, not `bearing` (the `bearing:` mate key) |
| `stress_concentration`, `transverse_efficiency`, `crippling_coefficient`, `end_fixity`, `mean_stress`, `damage_limit`, `load_factors`, `c_dyn` | guessable | method inputs | each with `source` |
| `static`, `buckling`, `fatigue`, `bearing_life`, `mass`, `cutout`, `access`, `disjoint`, `edge`, `floating_fastener`, `fixed_fastener`, `engagement`, `clearance` | guessable | standard names | kept |
| `block`, `plate`, `cylinder`, `tube`, `lug`, `from`, `offset`, `span` | guessable | primitives | -- |
| `evidence` | supporting data | evidence | attaches a carry to a row as review evidence (changes no outcome or grade, 2.4) |
| `dynamics .. side plant` | moving-mass model | plant | kernel words |
| `unmodelled { .. retire: .. }`, `within(<eps>)` | kernel | kernel | CANON K34 |
| `require part_temp lug: -40degC..=85degC source ".." proved_by fluorite:loop` | the part's temperature someone must prove | intent | the shared exported row `require <row_kind> <subject>: <claim>` (lithos 3.6); `part_temp` is a std-registered row kind, also cuprite's (it replaces `temp_assumed` there; N14-H60) |
| `carry mech_intent: MechIntent role value { .. }` | what the mechanics asks of the board | mechanical ICD | renamed from `envelope` (the kernel release `envelope { }`) |
| `conductances`, `mass_props`, `board_mech`, `cable_mech`, `system_mech` | guessable | fine | kept |
| `Instrument` | a measuring device | gauge | renamed from `Gauge` |
| `view section \| limits \| diff \| heat \| explode \| flat \| inspect` | guessable | fine | `envelope` view -> `limits` |
| `edge rim: Blend \| Chamfer \| Break` | guessable | fine | kept |
| `drift(.. over boundary.life)`, `wear:` | kernel | kernel | regolith |
| `any_of(..)`, `select .. where .. explain`, `correlated { }` | kernel | kernel | regolith |

Words hematite does not use: `duty`/`demand`, `cool`, `hold`, `remove` (fluorite row words); `thermal_load`, `drive_limit` (cuprite). The shared words with other products are `part`, `mate` (same concept as cuprite), `edge`, `stack` (other concepts, never one file) and `fit` (kernel `#fit=`, H-D16).

Words added by the nov14 decisions (guessability argument in the right column; `rev` (cuprite) and `align` (quartzite) are also keywords there, in other files only; `frame.self` is reserved, section 2.1):
| word | where | meaning | why this word |
|---|---|---|---|
| `drawing`, `rev`, `cites` | part head; assembly entry (the same spelling, ended by `,` in both places) | the released drawing or MBD file, its revision, and the characteristic-list hash it cites | the plain words; `cites` reads as "names as its source" |
| `at <grade>` | `require part_temp` row | the least grade the proof must reach (`at assumed`); not a posture | the kernel's spelling (lithos 4.6) |
| `item` | part head | the part number outside lithos | PDM word; `part_number` would collide in reading with `part` |
| `characteristics` | view | the list of toleranced relations, sizes, zones, edges and finishes | the inspection word (a ballooned drawing lists characteristics) |
| `pull` | part head | the pull (draw) axis of a cast or moulded part | the foundry word; it was already the magic datum name of the `H52105 draft_missing` case |
| `hole` | `Fastened` mate | the clearance hole the fastener passes through | already the role word of `fit` and `lug`, same sense |
| `align` | `Fixed` mate | the tolerance of a flush alignment | names the act; `flush` would read as a boolean |
| `overlap` | contact record | sourced lower bound of the area the two faces share | plain word |
| `growth` | finish | dimensional growth per surface | plating-shop word; `t` stays the coating thickness |
| `bearing_diameter` | check key | the diameter that bears in `bearing_stress` when no `Pinned` mate gives it | compound of two glossary words |
| `Polymer`, `Elastomer` | material kind | what the record is | plain |
| `board_flat` | waiver slug | the assembly flattens the board (drops the `bow_twist` term) | reads as the assumption it is |
| `bom` (v1) | view | bill of materials | industry word |

Words added or respelled by the r3 round (decisions N14-H57..H71, N14-M235):
| word | where | meaning | why this word |
|---|---|---|---|
| `contact` (head) | assembly item `contact <name> = { .. } source "..";` | a named contact record that several mates read | the key it fills, `contact:` |
| `none` | `paths: none` | the mate takes part in no projection | replaces `[]`, which read as "no stack path" |
| `.face` | contact `interface:` | one face of a compliant filler part, by its datasheet resistance | the pad is a part; each of its two faces is one mate |
| `accuracy` | `Instrument` field | the uncertainty of one reading | replaces `u:`; the word fluorite's `Meter` already uses, and `u` reads as galena's `u<w>` |
| `straightness`, `circularity`, `cylindricity`, `parallelism`, `angularity`, `profile_line`, `profile_surface`, `circular_runout`, `total_runout` | datum field | a zone transcribed from the drawing; v0 does not model it | the standard's own words, snake_case; `parallelism` beside the exact relation `parallel:` as `perpendicularity` beside `perpendicular:` |
| `require part_temp` | assembly row | the exported part temperature row | the shared exported-row form; the bare head `part_temp` is retired |

---

## 14. Diagnostics

### 14.1 hematite codes (family `H5ffnn`, stage 5; family 524 cross-product obligations; family 525 release artefacts)
Severity is `error` for every code; `H52501 characteristics_uncited` and `H52502 characteristics_stale` are evaluated only under `--release` (section 10.4). Owner is hematite for every code (CANON K3 code-owner rule); the emitter column names who emits. A tier mark means the code is emitted from that tier. Each message ends with the fix-it after the full stop; a row that states no fix-it gets the 4.11 default ("write the accepted form stated in <Sec>", written once by `tools/registry_fill.py`, decision N14-L35, [lithos 4.11](../lithos/04_regolith/4_11_diagnostic_registry.md)).

| Code | Slug | Message template | Emitter | Tier | Section |
|---|---|---|---|---|---|
| `H10001` | `construct_outside_tier` | "`<construct>` at `<site>` belongs to tier `<tier>`; this compiler implements `<tier0>`. Remove the construct, or move the workspace to a toolchain whose hematite tier admits it." (where `<tier>` is `later`, the second sentence reads "No tier admits it; write the v0 form its section names, `constant(..)` for `spectrum: <carry>`, 7.5.") (stage 1, parse; decision Q153, as cuprite `C10001 construct_outside_tier` and fluorite `F10001 construct_outside_tier`) | hematite | v0 | 0.4, 16 |
| `H50101` | `tolerance_missing` | "`<relation or size>` on `<part>.<datum>` has no tolerance and `<part>` declares no `general_tolerance`. Write `+/- <t>` on it or `general_tolerance: .iso2768_m` on the part." | hematite | v0 | 4.7 |
| `H50201` | `tolerancing_missing` | "`<part>` names no tolerancing standard. Write `tolerancing: .asme_y14_5_2018` or `tolerancing: .iso_gps(.independency)`." | hematite | v0 | 4.7 |
| `H50202` | `form_unbounded_independency` | "`<check>` reads the form of `<datum>` under `.iso_gps(.independency)`, which bounds form only by a written zone. Add `flatness:` or `perpendicularity:` on `<datum>`, or declare `.iso_gps(.envelope)`." | hematite | v0 | 4.7 |
| `H50301` | `allowable_without_basis` | "`<check>` reads `<field>` of `<material>` with no `basis` (or a `typ`, or no entry). Write the value your source guarantees with its basis word (`.a_basis`, `.b_basis`, `.s_basis`, `.min_spec`; section 0.5); a typical value cannot be relabelled." | hematite | v0 | 7.3 |
| `H50302` | `allowable_temperature_unset` | "`<material>.<field>` has `<n>` temperature rows and `<check>` names no temperature set. Write `over boundary.temp_op` on the row (for a heat path or `mass_props`: declare `boundary.temp_op`; decision N14-H48)." | hematite | v0 | 4.8 |
| `H50401` | `tolerance_class_case` | "`<class>` on `<datum>` is a `<hole\|shaft>` class but the datum is a `<shaft\|hole>`. Upper case is a hole class, lower case a shaft class. Write `+/- <the class in the other case>`." | hematite | v0 | 4.7 |
| `H50402` | `tol_table_missing` | "`<class or general class>` on `<part>` needs a tables package and `tolerancing:` names none. Write `tolerancing: <std> tables std.tol.iso`." | hematite | v0 | 4.7 |
| `H50403` | `tolerance_class_shadowed` | "`<word>` after `+/-` on `<datum>` is both the ISO class `<word>` of `<tables>` and the name of `<item>` at `<span>`. Rename `<item>`, or write the limits as `.tol(<lo>, <hi>)`." | hematite | v0 | 4.7 |
| `H50501` | `condition_vs_heat_input` | "`<material>` condition `<c>` does not cover the heat input of `<process>`. Pick a post-process condition row, or a process without heat input." | hematite | v0.5 | 6 |
| `H50601` | `product_form_mismatch` | "`<material>` is `<form>` but `<process>` takes `<stock forms>`. Pick a row whose `product_form` matches `process:`." | hematite | v0 | 6 |
| `H50701` | `fit_without_temperature` | "stack or fit `<fit or stack>` has no `over` (required on every fit, on every stack of an assembly that declares `temp_op`, and on every CTE-sensitive stack), or `boundary.temp_ref` is missing. Write `over boundary.temp_op` and `temp_ref: <degC> source ..`." | hematite | v0 | 4.5 |
| `H50702` | `isothermal_over_heat_path` | "`<stack or fit>` crosses `<mate>`, which heat path `<h>` lists, under one band. Write `over { <part>: <band or part_temp.<part>>, .. }`." | hematite | v0 | 4.5 |
| `H50801` | `datum_unbound` | "`<part>.<datum>` coincides with no face of `<body>` within `2 * shape_tol` (`<tol>`); nearest `<type>` face at `<offset>` (not matched). Edit the datum or re-export the body. (Exact primitive: size `<s>` spans `<d1>`..`<d2>`, whose relation is `<v>`; write the size as `<v>` or edit the relation.)" | hematite (binding) | v0 | 3.4 |
| `H50901` | `step_units_mismatch` | "`<file>` header units `<u1>` differ from `units: <u2>`. Correct `units:` or re-export the STEP." | hematite (binding) | v0 | 3.4 |
| `H51001` | `fea_unbalanced` | "`<fea_result>` reactions `<r>` do not balance applied loads `<f>` within `repro_tol`. Fix the BCs in the request; `lithos derive <subject>` (`lithos derive --relock <subject>` if it is locked)." | hematite (carry acceptance) | v0 | 8.4 |
| `H51002` | `fea_convergence_missing` | "`<fea_result>` carries no `convergence` rows with two meshes, or `delta` `<d>` exceeds `converge_within` `<c>`. Add a second mesh to the request." | hematite (carry acceptance) | v0 | 8.4 |
| `H51101` | `fea_in_proof` | "carry `<carry>` (`<posture>`: its posture, or `views only`) stands in a proof position, or names a views-only import in `evidence`, at `<span>`. In a `require`, compare the kind's own accessor (`margin`, `mass`) and attach the carry as `evidence <carry>`; anywhere else, and for a views-only carry, remove it. Attached, it is review evidence, which changes neither the outcome nor the grade of the row (hematite 2.4)." | hematite | v0 | 8.2 |
| `H51201` | `allocation_stale` | "`<allocation>` was computed against `<input>@<old>`; it is now `<new>`. `lithos derive --stale` (locked: `lithos derive --relock --stale`), or `lithos rebind` if the re-run obligations hold." | hematite | v0.5 | 4.11 |
| `H51301` | `factor_without_source` | "`<case>` has no `factor`, or its factor has no `source`. Write `factor: <n> source \"<clause>\"`." | hematite | v0 | 7.2 |
| `H51401` | `fatigue_modifier_missing` | "`<check>` lacks `<key>`. Write `mean_stress: .goodman \| .gerber \| .swt \| .walker(gamma: ..) source ..` (and `stress_concentration`, `surface`, `size`, `reliability`, `damage_limit`, each with source; an unnotched section is written `stress_concentration: 1.0 source ..`)." | hematite | v0 | 7.5 |
| `H51501` | `vector_without_frame` | "`<vector>` at `<span>` names no frame, or `<case>` has no `at:`. Write `in frame.<f>` / `at: <datum>`." | hematite | v0 | 3.1 |
| `H51502` | `position_without_drf` | "`position:` on `<datum>` has no `in <drf>`, or `<datum>` has no basic location. Write `dist(<d>): <v> basic` and `position: <z> <mod> in <part>.drf`." | hematite | v0 | 4.6 |
| `H51503` | `part_root_frames_mixed` | "`<part>` roots datums in `frame.<a>` and `frame.<b>`. One root frame per part; relate the others by `dist` or `pos`." | hematite | v0 | 3.1 |
| `H51601` | `material_row_split` | "`<part>` reads `<pkg@hash>.<row>` in hematite and `<pkg@hash>.<row2>` in `<fluorite carry>`. One record per part: name the same row." | kernel ledger join | v0.5 | 11.9 |
| `H51701` | `out_of_plane_unmodelled` | "`<case>` has a component `<f>` along the face normal of lug `<part>` (or a moment at it). v0 has no lug bending mode and `transverse` does not cover it. Carry that component on another part." | hematite | v0 | 7.4 |
| `H51702` | `in_plane_transverse_unmodelled` | "`<case>` has an in-plane component `<f>` across the axis of lug `<part>` and `method:` has no `transverse`. Add `+ transverse` and `transverse_efficiency: <band> source ..`." | hematite | v0 | 7.4 |
| `H51801` | `datum_cycle` | "datum relations form a cycle: `<a> -> <b> -> .. -> <a>` (or a DRF of `<feature>` contains a datum the feature places). Point a relation at a datum outside the loop." | hematite | v0 | 3.2 |
| `H51802` | `datum_overconstrained` | "`<datum>` fixes `<n>` degrees of freedom with `<relations>`; a `<kind>` has `<m>`. Drop `<last relation>`." | hematite | v0 | 3.2 |
| `H51803` | `datum_underlocated` | "`<claim>` reads the absolute position of `<datum>` along `<axis>`, which its relations, body binding and mates leave under-located. Add `pos`, `pos_window`, `dist`, or a mate that places it. (Also raised for a primitive's reference or `from:` plane that has no side, section 3.3: add `normal:`.)" | hematite | v0 | 3.2, 3.3 |
| `H51901` | `blend_absent` | "edge `<edge>` (blend, chamfer or break): no face between `<d1>` and `<d2>` in `<body>`, or its `<r\|size>` `<v>` is outside `<band>`. Fix the CAD; hematite builds no blend." | hematite (binding) | v0 | 3.6 |
| `H51902` | `body_face_ambiguous` | "`<part>.<datum>` coincides with faces `<ids>`. Split the datum, one per patch, with `pos` or `pos_window`." | hematite (binding) | v0 | 3.4 |
| `H51903` | `as_made_differs` | "`<claim>` holds at nominal `<band>` but not as made by `<operation>` (`hole_comp` `<c>`): `<band2>`. Resize the nominal to `<v>` (as made `<band3>`)." | hematite | v0 | 3.7 |
| `H51904` | `kernel_tolerance_coarser_than_claim` | "`<claim>` compares a band of width `<w>` over a face of `<body>` with `shape_tol` `<t>` (`2 * shape_tol` = `<2t>`). State the claim over datums, or widen the band." | hematite | v0 | 3.4 |
| `H52001` | `mate_paths_missing` | "`<query>` crosses `<mate>`, which does not list `<projection>` in `paths:` (or has no `paths:`). Add `<projection>` to `paths:`." | hematite | v0 | 5.2 |
| `H52002` | `stack_path_ambiguous` | "`<query>` has two paths: `<p1>` and `<p2>`. Pin one with `through [..]` (a load path: remove `load` from the mate that does not carry it; an engagement with several tapped datums: write `axis: <tapped datum>` on the mate)." | hematite | v0 | 4.4, 5.6 |
| `H52003` | `stack_path_absent` | "no path from `<a>` to `<b>` along `<axis>` through mates listing `<projection>`. Add the missing mate, or (a plane-to-plane `heat`, `load` or `Fastened` mate) give the two planes opposed sides (`normal:` on a datum, or bind it to a body face; section 5.1)." | hematite | v0 | 4.4, 5.1 |
| `H52004` | `chain_disagrees_with_graph` | "`chain` of `<stack>` lists `<l1>`; the query finds `<l2>`. Delete the chain or fix the mates. Missing from the chain: `<l2 - l1>`; extra: `<l1 - l2>`." | hematite | v0 | 4.4 |
| `H52005` | `contact_incomplete` | "heat mate `<mate>` contact lacks `<field>` (after any `..<name>` spread). Write `pressure: <band> source ..` and `roughness`, `h_contact` on `.dry`, or `k`, `t`, `r_contact` (or `impedance: .. @ <pressure>`) on `.filler`, or `r_contact` on `.face`. (Note `face_without_filler_part`: `.face` needs one end on a `Polymer` or `Elastomer` part; write `.dry(h_contact: ..)`.)" | hematite | v0 | 5.3 |
| `H52006` | `mate_not_in_system` | "`<mate>` binds `<sys>.mates.<m>`, which `<sys>` does not export. Declare the mate in the cuprite system." | hematite | v0 | 5.5 |
| `H52007` | `engagement_short` | "`<mate>` engagement `<band>` is below `engagement_min` `<v>` (`<source>`). `select screw = <pkg> where d == <d> and engagement(this).wc.lo >= <v> and engagement(this).wc.hi <= <tap_depth> explain;` (Thread-mismatch form: \"`<mate>`: `thread <t>` of `<datum>` does not take `<row>` (`d` `<d1>` vs `<d2>`). Write `tapped: <the screw's thread>`, or `select screw = <pkg> where d == <thread d> ..`.\")" | hematite | v0 | 5.4 |
| `H52008` | `fit_class_from_facet` | "`<datum>` class `<c>` disagrees with bearing facet `<row>` (`<c2>`). Delete the typed class." | hematite | v0.5 | 5.1 |
| `H52009` | `connector_datum_missing` | "`<part>` has no datum `<name>` named by facet `<row>.mate_datum`. Add the datum, or correct the facet row." | hematite | v0 | 5.5 |
| `H52010` | `engagement_bottoms` | "`<mate>` screw tip reaches `<band>`, past `tap_depth` `<v>` of `<datum>`. `select screw = <pkg> where d == <d> and engagement(this).wc.lo >= <min> and engagement(this).wc.hi <= <tap_depth> explain;`, or `drill_depth: <v>` (`tap_depth` `<v2>`)." | hematite | v0 | 5.4 |
| `H52011` | `conduct_footprint_exceeds_contact` | "`conduct(<part>, ..)` in `<heat_path>` has `source_area` `<s>` above the contact `area` `<a>` of `<mate>`. Set `source_area` at most `<a>`." | hematite | v0 | 5.7 |
| `H52012` | `heat_path_skips_board` | "first mate `<mate>` of `<heat_path>` stands on `<pad>.opposite` with no `conduct(<board>, ..)` before it. Add `conduct(<board>, len: <board>.thickness, area: <a>, source_area: <a>)`." | hematite | v0 | 5.7 |
| `H52013` | `engagement_min_missing` | "`<mate>` ends in tapped datum `<datum>` and declares no `engagement_min`. Write `engagement_min: <expr> source \"..\"` (no library minimum exists)." | hematite | v0 | 5.4 |
| `H52014` | `heat_path_end_unnamed` | "`<heat_path>` begins or ends in a `conduct` node with no end datum beside it. Write the end datum as the first or last node: `<part>.<datum> -> conduct(..) -> ..`." | hematite | v0 | 5.7 |
| `H52015` | `contact_area_exceeds_face` | "`<mate>` contact `area` `<a>` exceeds the area `<b>` of `<datum>`'s face. Set `area` at most `<b>` (when `<b>` is the stated `overlap`, source a larger overlap or reduce `area`)." | hematite | v0 | 5.3 |
| `H52016` | `fastened_hole_missing` | "`<query>` reads an in-plane position across `<mate>`, which names no `hole:` (or names one that is not an `Axis` datum with `d:` of the `a` part: note `<datum> is not a clearance hole of <part>`). Write `hole: <clearance hole datum of the a part>` on the mate (candidates: `<list>`)." | hematite | v0 | 4.4, 5.1 |
| `H52017` | `fastened_hole_off_axis` | "`<mate>`: clearance hole `<hole>` lies `<d>` (`[<dx>, <dy>]` in `frame.<f>`) from the fastener axis `<axis>` at nominal once `<part>` is placed by `<placing mates>`; the holes and tapped axes of one pattern coincide at nominal (within 0.001mm). Move `<hole>` (a board hole: the board owner's `pos`) or `<axis>` by `[<dx>, <dy>]`, then check the pattern at its limits with `floating_fastener(..)` or `fixed_fastener(..)` (section 7.9)." | hematite | v0 | 3.2 |
| `H52101` | `process_cannot_hold` | "`<datum>` tolerance `<t>` (IT`<g>`) is finer than `<process>.<operation>` holds (IT`<a>`..=IT`<b>`). Write `made_by: .<op>` for an operation of `<process>` whose grade covers IT`<g>` (`<list>`), or relax to `+/- <the class at IT a>`. (A zone under `position_min` or `form_min`: another operation or a wider zone. An operation no listed process has: add the process or change `made_by`.)" | hematite | v0 | 6 |
| `H52102` | `below_min_wall` | "wall `<w>` of `<part>` is under `<process>.min_wall` `<m>`. Thicken, or drop the process." | hematite | v0 | 6 |
| `H52103` | `below_min_hole` | "hole `<datum>` `<d>` is under `<process>.min_hole` `<m>`. Enlarge, or another process." | hematite | v0 | 6 |
| `H52104` | `bend_below_min` | "bend `<edge>` radius `<r>` is under `bend_r_min(<t>)` `<m>`. A larger radius or thinner sheet." | hematite | v0.5 | 6 |
| `H52105` | `draft_missing` | "wall `<datum>` of cast part `<part>` is parallel to its pull axis and has no draft, or `<part>` names no `pull:`. Write `pull: <datum>` on the part and `angle(<pull datum>): <a>..=<b>` on the wall." | hematite | v0 | 6 |
| `H52201` | `cutout_misaligned` | "`<check>` `offset_<axis>` `<band>` fails `<bound>`; sensitivities `<list>`. Move `<cutout>` `dist(..)` by `<delta>`, or tighten the first entry of the sensitivity list." | hematite | v0 | 7.11 |
| `H52202` | `access_blocked` | "access box of `<connector>` intersects `<part>`. Overlap `<band>` along `<axis>`: move `<part>` or enlarge the cutout by that amount." | hematite | v0 | 7.11 |
| `H52203` | `route_bend_below_min` | "`<route>` waypoint `<p>` bend `<r>` is under `min_bend_r` `<m>`. Move `<p>` by `<delta>`." | hematite | v0 | 7.11 |
| `H52204` | `route_through_keepout_missing` | "`<route>` `through:` entry `<n>` names no `keepin` or `keepout`. Declare it." | hematite | v0 | 7.11 |
| `H52301` | `uninspectable` | "`<claim>` is released on bench evidence and reads `<quantity>`, which no instrument measures. Add an instrument, or prove the claim by `retire: proof`." | hematite | v0.5 | 10.2 |
| `H52302` | `instrument_uncalibrated` | "`<instrument>` has no calibration row, or it expired `<date>`. Calibrate and record the row." | hematite | v0.5 | 10.3 |
| `H52401` | `part_temp_refuted` | "`<row id>`: fluorite `<system>` finds `temp(<part>)` `<band>` above `<hi>` at `<state>` (`<box>`). Widen the row with a sourced material row, add conductance or lower the load." | fluorite (prover) | v0 | 11.5 |
| `H52402` | `part_temp_unproved` | "`<row id>` has no `proved` or `refuted(..)` proof from `<proved_by>` (`<what>` when `unproved`). Add the `hold` row to fluorite `<system>` (no `network_op` carry, or `missing_fact <medium>.property_envelope`: `lithos derive`; for `bound(<row>)` above the band: add conductance, or widen the upper end with a sourced row; below it: a lower end the row's `source` rates at or below the lower of the coldest sink temperature and `temp_amb.lo`, fluorite 3.5, 3.7; for `no_node`: a `heat_path` that lists the part in a `conduct` node or ends on a datum of it, hematite 5.7, used in the net as a `<k>.<path>` edge, `<k>` the alias of its `Conductances@1` import, fluorite 3.5; for `conductance_upper`: make that `heat_path` meet the one-column rule, hematite 5.7; for `net_not_chain`: a `trace` carry for the state, fluorite 3.6; for `no_prover`: add the prover's member to `lithos.toml`, CANON K3), or remove the row." | kernel ledger join | v0 | 11.5 |
| `H52501` | `characteristics_uncited` | "`<part>` has `<n>` characteristics and names no `drawing:`, or its `drawing:` path names no file in the workspace (note `document file absent`). Write `drawing: \"<path>\" rev \"<rev>\" cites \"<hash>\"` naming the committed document whose notes print the token `<rev>:<hash>` (current hash `<hash>`; `view characteristics(<part>)` prints the list); for an assembly, the same entry at assembly scope, `drawing: \"<path>\" rev \"<rev>\" cites \"<hash>\",`. A purchased part (section 6) needs no `drawing:` and MUST carry `item:` (note `purchased part unidentified`: write `item: \"<vendor part number>\" rev \"<rev>\"`)." (release only) | hematite | v0 | 10.4 |
| `H52502` | `characteristics_stale` | "`<part>` drawing `<path>` rev `<rev>` cites `<old>`; the characteristic list is now `<new>` (`<k>` rows differ: `<ids>`, when `<old>` is in the content store), or `<path>` does not contain the token `<rev>:<old>` in its text (note `cites not found in <path>`, `unreadable document <path>`, or `malformed cites` when `<old>` is not `sha256:` and 64 lower-case hex digits). Reissue the document with the token `<new rev>:<new>` in its notes (a new file and a new `rev`), then write `drawing: \"<path>\" rev \"<new rev>\" cites \"<new>\"`; or revert the rows." (release only) | hematite | v0 | 10.4 |

Renamed slugs (one-edition fix-its, numbers unchanged; current slug per CODES, old slug in parentheses): `H50201 tolerancing_missing` (was `gdt_missing`), `H51902 body_face_ambiguous` (was `skin_face_ambiguous`), `H52001 mate_paths_missing` (was `mate_carries_missing`), `H52009 connector_datum_missing` (was `mated_datum_missing`), `H52011 conduct_footprint_exceeds_contact` (was `through_footprint_exceeds_contact`), `H52302 instrument_uncalibrated` (was `gauge_uncalibrated`).

### 14.2 Kernel codes hematite meets (cited, never restated)
`R00803 kind_unregistered`, `R10201 syntax_unexpected`, `R10204 keyword_foreign`, `R10317 bracket_as_interval`, `R10318 retired_distribution_word`, `R25301 kind_mismatch`, `R25303 absolute_in_delta_position`, `R25304 angle_exponent_lost`, `R25308 frame_mismatch`, `R25313 unit_unknown`, `R25403 interval_as_number`, `R25407 rss_on_hard_limit`, `R25408 rss_kink`, `R25409 stat_without_distribution`, `R25411 ksigma_on_asymmetric`, `R25412 rss_confidence_missing`, `R25413 nominal_in_proof`, `R25901 outside_validity_domain`, `R25902 capability_expired`, `R25903 row_without_source`, `R25904 waiver_expired`, `R26003 subject_unresolved`, `R26004 carry_hand_edited`, `R26005 carry_stale`, `R26205 carry_cycle`, `R26304 fit_as_own_evidence`, `R26305 evidence_conflict`, `R26307 allocated_at_release`, `R26308 sketch_at_release`, `R26310 proof_stale`, `R26327 widening_unretirable`, `R26328 widening_zero`, `R26330 narrow_not_enclosed`, `R26331 fit_serials_short`, `R26332 fit_unpinned`, `R26333 plant_edit_same_fit`, `R26336 premise_reason_unchecked`, `R26337 computed_from_missing`, `M00120 engine_missing`.

### 14.3 Report format
Every refusal prints `<code> <slug>`, the offending span, the printed band or path, and a fix-it naming the words that fill the slot. Ledger rows print `<assembly>.<check>.<require>  <outcome> [<grade>: <cause>]  <posture unless wc>  <band>  <witness or note>`; the bracket is omitted only at grade `proved` (lithos 4.6, 2.4.3: `proved grade=assumed [authored]` means the inequality holds and the weakest leaf under it is an authored fact); on a row at `rss` or `yield` the outcome word `proved` says the inequality holds on the statistical band, never at worst case, and the posture is printed beside it; a `simulated(..)` posture is printed on every row that has it, and on a `static`, `buckling` or `fatigue` row it means the row does not release (2.3); a `static`, `buckling` or `fatigue` row prints `method: <modes>` after the bracket, because the proof covers those modes only; refuted rows print the witness corner and the `.sens` list; fix-its rank tightening options by `cost_per_it_step`.

### 14.4 Unproved reasons and report notes
`unproved: <what>` is an outcome, not a diagnostic: the row is neither proved nor refuted, and a release refuses it unless a counted waiver names it; a `static`, `buckling` or `fatigue` row reads a strength field, so while it is `unproved` no waiver and no `evidence` carry admits it (`R26302 export_refuted_or_undergraded`, lithos 2.4.3; a counted waiver on an `.assumed` material row it reads stays legal, 12.2): the right column names the only move. What releases a strength row is stated once, in 2.4: its inline closed form on exact primitives. FEA, a test report (signed or not; the adapter that would carry one is v0.5 and would not change this) and a traced load are review or design material in v0 and v0.5. (A `bench(static_test)` result that retires a ladder term, 9.2, is not a test report in this sense: it narrows a band the inline closed form reads, and the row is still closed by that form.) A part with no such section carries no released strength claim: where the right column says the row does not release, a workspace that must release deletes that `check` from the released source and keeps the report outside the workspace's claims (16.2 lists the failure as not checked, so its absence is never read as a pass). The reasons hematite raises (each is registered in the kernel reason list, lithos 2.4.3):

| reason | raised by | what to write |
|---|---|---|
| `no_bracket` | `access`, `disjoint` against a producer body with no holding `bounding` solid (7.11, 8.3); `mass` instead reads `MassProps@1` and grades `estimated` (7.10) | add `bounding <csg>` to the body |
| `step_reader_absent` | every row that reads a producer body: `mass`, `access`, `disjoint`, a face-read `edge`, the `MassProps@1` export and its readers (1.3) | draw the body in exact primitives (3.3); none otherwise until an MIT-compatible STEP reader ships |
| `fastener_moment_unmodelled` | `fastener` whose case leaves a nonzero moment at the mate (7.9a) | move the load path so the fastener sees force only, or carry the moment on a second mate; a hand calculation is review evidence |
| `fastener_mode_missing` | `fastener` with a nonzero load component whose mode is not in `method:` (7.9a) | list `bolt_tension`, `bolt_shear` |
| `no_section` | `static`, `buckling`, `fatigue` on a part whose body is a producer body (7.4) | replace the part's body by a CSG of exact primitives that draws the loaded section, or model the loaded feature as a part of its own with a primitive body (7.4; a part has one body, 2.1: a producer body and primitives are not combined, and the redrawn part gives up its STEP binding); nothing else releases the row (an `fea_result` or a test report as `evidence` is review evidence only, 2.4) |
| `no_polymer_method` | `static`, `buckling`, `fatigue` on a `Polymer` or `Elastomer` part (12.1) | none in v0: the row does not release (polymer methods are v0.5, 16.1); a test report is review evidence only (2.4) |
| `nonlinear` | a stack outside the axis-aligned linearised cases (4.10) | restate over axis-aligned contributors; the Monte Carlo producer is v0.5 |
| `johnson_out_of_range` | `.johnson` above the transition slenderness (7.4) | `method: .euler` |
| `euler_out_of_range` | `.euler` below the transition slenderness (7.4) | `method: .johnson` |
| `wall_not_thin` | `thin_wall_pressure` with `d_in / (2 * t)` under 10 (7.4) | none in v0 (no thick-wall method): the row does not release; an `fea_result`, a test report or a thick-wall memo is review evidence only (2.4) |
| `missing_evidence` | a `static`, `buckling` or `fatigue` row whose load case reads a `surge_cases` entry with `marker: unbounded` (11.2; note `surge_unbounded <element>.<event>`) | a fluorite design whose law bound is proved (a valve event only: no v0 law proves a pump trip, fluorite 3.8), or a load case that does not read the entry (below); the second releases the hematite row only: the fluorite `surge` row, and the `rating` rule of an element that declares one, still refuse `check --release` until fluorite closes the entry (fluorite 3.8) |
| `rotation_unconstrained` | an in-plane read at a lever from a part held by one `Fastened` mate with `hole:` (4.4) | a second `Fastened` mate with `hole:`, or a `Pinned` mate |
| `lever_arm` | a form or orientation zone read outside a seat with no face extent (4.6) | bind the datum to a body face or a primitive |
| `zone_unsupported(<key>)` | a `stack`, `fit`, `clearance`, `cutout`, `floating_fastener` or `fixed_fastener` row whose query reads the location, orientation or form of a datum that carries a transcribed zone v0 does not model (4.6: `straightness`, `circularity`, `cylindricity`, `parallelism`, `angularity`, `profile_line`, `profile_surface`, `circular_runout`, `total_runout`) | none that proves the zone in v0. Release: a counted waiver `assumed(zone_unsupported, because: "..", expires: "..")` on the row, whose `because` says which written `+/-` or v0 zone bounds the feature; or move the zone to the drawing only (16.2) |
| `axial_capacity_incomplete` | `static` on a lug whose `method:` lists `transverse` without all of `net_section_tension`, `bearing_stress`, `shear_out` (7.4) | list all three; the row does not release until then |
| `fastener_mass_missing` | `mass(<assembly>)` with a listed fastener row that has no `mass` (7.10) | add `mass` to the package row |
| `mechanical` | cuprite's ledger, for a system mate hematite never binds (5.5) | `mate <m> = <sys>.mates.<m> as Connector { paths: [..] }` |
| `no_node`, `conductance_upper`, `net_not_chain`, `bound(<row>)` | fluorite, proving a `require part_temp` row (11.5) | fix the fluorite `hold` row or the heat path it reads (11.5; `conductance_upper`: the path exports `bound: .upper`, see 5.3 and 5.7) |

Notes (printed after a row; never an outcome): `bracket_sampled` and `bracket_violated` (8.3), `placed_by_declaration` (3.2), `column_not_shown <mate>` (5.3), `mass.lo model_derived` (7.10), `board_pose_exact` (4.4), `tables unverified` (12.2), `item_unidentified` (2.1), `bound (freeform face read as plane)` (3.4), `proved (at the declared placement only)` (7.8), `closure_interferes <d>` (5.1), `vendor_limits_retyped` (6), `surge_unbounded <element>.<event>` (11.2), `surge_traced <element>.<event>` (11.2).

A strength row printed with `surge_traced` is `proved` with posture `simulated(..)` and does not release (2.3). Next step, one of two. (a) A fluorite design whose law bound for that event is proved (a valve event only: no v0 law proves a pump trip, fluorite 3.8), which needs every hypothesis of the event's law (fluorite 3.8), among them the fall bound above vapour pressure at every element of both surge columns of the event, so the entry is `proved(bound)`. (b) A load case that does not read a `simulated` entry. For the traced event itself that is a design pressure authored in `boundary` (`pressure: <band> on <datum>`, a `scope` leaf). The entry of another event and the `pressure_envelope` also release the row, but they state the wall under that event or under the steady states only, never under the traced event. Nothing in hematite compares an authored design pressure with the traced one. On the fluorite side the `surge` row holds the traced step under the demand's limit, and the implicit `rating` rule holds the traced pressure under the `rating` of an element that declares one (in v0 a `Pipe`, fluorite 2.2); an element of any other kind has no `rating` field, so for its wall the traced pressure is compared with nothing, and the load case's `source` is the only record that the design pressure covers it.

The other `simulated(..)` strength rows (2.3) print the posture and no note. Over a term closed by a `sim` or `twin` result: retire the term by its `bench(..)` level instead (9.2); the row then reads the term's band at posture `wc`.

`proved [<grade>: <cause>]` means the inequality holds on the evidence listed and the weakest leaf under it has that grade (2.4); only a bare `proved` is unconditional.

---

## 15. Worked examples (final syntax; expected reports)

All numbers are derived by hand from the stated bands under the rules of sections 3-7 and round toward the refuting side. Material rows come from `shop.example.materials` at `origin: .assumed` and process rows from `shop.example.process` at `.handbook`, unless stated (fixture list: CARDS.md head); every example states its waiver count. Loads and capacities are illustrative.

STEP bodies (decision N14-H73, 1.3). Examples (a), (d), (f) and the lid of (e), (e') write `body: feldspar.cad.step(..)`. No reader exists in v0 or v0.5, so on a real compiler those bodies are unread: the binding lines print `not run: step_reader_absent`, every row that reads the body (`mass` and `access` on the lid, `wheel_mass` in (f)) is `unproved: step_reader_absent`, datum-only rows print the note `body_unread`, and each such part costs one counted waiver at release. The reports printed below are the reports of a toolchain with a reader and are kept as its contract; they are not re-derived here. (b), (c), 15.0, 15.0b and the base of (e) use exact primitives and are unaffected.

### 15.0 First file: a block with a hole, a pin, one fit, one mass check
No STEP file, no board, no heat path. The workspace (lithos 1.7, 10.2):

```
lithos init                                     # root lithos.toml, [toolchain] filled in
lithos init --member mech --product hematite    # mech/ and "mech" in members; no member lithos.toml
```

Save the listing as `mech/first.hem` and add to the root `lithos.toml`:

```toml
[dependencies]
"std.tol.iso"            = "0.1"                                                       # a std package: the toolchain install carries it
"shop.example.materials" = { version = "0.1", path = "pkgs/shop.example.materials" }  # fixture packages: directories of the workspace
"shop.example.process"   = { version = "0.1", path = "pkgs/shop.example.process" }

[policy]
waivers = 1               # workspace ceiling; the file's `policy { waivers: 1 }` may not exceed it (lithos 10.2)
min_grade = "assumed"     # as the lithos 14.5 fixture workspace: every row here grades `assumed`
```

Then `lithos update <package>` for each of the three (the lock pins them, lithos 10.1) and `lithos check`.

The three packages, and the rows this file reads:

| package | origin | where it comes from | rows read |
|---|---|---|---|
| `shop.example.materials` | `.assumed` | a fixture directory `pkgs/shop.example.materials` (the conformance fixture list, CARDS.md head; not a registry package) | `al_6061_t6_plate`: a `Material@1` row (12.1); the file overrides `cte` and `density` |
| `shop.example.process` | `.handbook` | a fixture directory `pkgs/shop.example.process` | `cnc_3axis` (operations `mill` IT10, `ream` IT7, `drill` IT10..=IT12), `cnc_lathe` (`turn` IT7) |
| `std.tol.iso` | `.handbook` | the toolchain install | `H7` at 10mm (`0um..=+15um`), `f7` at 10mm (`-28um..=-13um`), general class `m` (`+/- 0.1mm` up to 6mm, `+/- 0.2mm` over 6 up to 30mm, `+/- 0.3mm` over 30 up to 120mm) |

A user with no licensed table: `lithos update std.tol.iso --verified-against "<licensed edition, who, date>"` records that someone compared the package with a licensed copy of ISO 286 and ISO 2768 (12.2). It is optional. Without it the read of `std.tol.iso` is one more counted waiver, printed `tables unverified`: write `policy { waivers: 2 }` and `[policy] waivers = 2`, and the report ends `waivers: 2 of 2`. The numbers do not change. The report below assumes the lock entry exists.

```hematite
use shop.example.materials as mat assumed;     // material rows; origin .assumed, so each row read is one counted waiver
use shop.example.process as acme;      // what the shop's machines hold
use std.tol.iso;                // ISO 286 class tables (H7, f7) and ISO 2768 general classes

policy { waivers: 1 }

assembly first {
    boundary {
        temp_op: -20degC..=60degC source "product spec 2.1",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] source "shop row r2 (assumed)",
        density: 2.66[g/cm^3]..=2.72[g/cm^3] source "shop row r2 (assumed)" }

    part brk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bottom: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum top: Plane { parallel: bottom, dist(bottom): +12mm +/- 0.1mm, normal: z }
        datum bore: Axis { perpendicular: bottom, pos: x = 20mm, pos: y = 15mm, d: 10mm +/- H7, made_by: .ream }
        body: block(on: bottom, size: [40mm, 30mm, 12mm]) - cylinder(axis: bore, between: [bottom, top]) on skeleton;
    }
    part pin: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 }
        body: cylinder(axis: shank, l: 30mm) on skeleton;
    }

    fit pin_in_bore: Clearance over boundary.temp_op { hole: brk.bore, shaft: pin.shank }
    mate pin_brk: Pinned { a: pin.shank, b: brk.bore, fit: pin_in_bore, paths: none }   // paths: none = no stack, no load and no heat crosses this joint

    check pin_fit: fit(pin_in_bore) {
        require runs_free: c_min >= 0.005mm over boundary.temp_op;
        require not_sloppy: c_max <= 0.050mm over boundary.temp_op;
    }
    check brk_mass: mass(brk) { require light: mass.wc.hi <= 40g; }
}
```

Expected report:
```
first.body.brk             bound                        by construction (exact fragment)
first.body.pin             bound                        by construction (exact fragment)
first.pin_in_bore.kind     proved grade=assumed [authored]   Clearance: c_min 0.013mm >= 0mm
first.pin_fit.runs_free    proved grade=assumed [authored]   c.wc 0.013mm..=0.043mm
first.pin_fit.not_sloppy   proved grade=assumed [authored]   c.wc 0.013mm..=0.043mm
first.brk_mass.light       proved grade=assumed [authored]   mass.wc 34.95g..=37.48g <= 40g  (volume 13140.98[mm^3]..=13776.10[mm^3])
waivers: 1 of 1 (mat.al_6061_t6_plate .assumed)
```

Line by line.
- `use .. as ..` pins three packages. `assumed` after the alias is required because `shop.example.materials` has origin `.assumed`: the import line shows the reader that this file reads counted-waiver rows (on a `.handbook` or `.vendor` package the word is refused). The rows this file reads: `mat.al_6061_t6_plate` (a `Material@1` row: `cte`, `density`, strengths; the file narrows it with `condition`, `product_form`, `thickness`, `valid` and overrides two fields, each with `source`; `basis` is written on strength fields only, 12.1); `acme.cnc_3axis` (operations `mill` IT10, `ream` IT7, `drill` IT10..=IT12) and `acme.cnc_lathe` (`turn` IT7); `iso` (`H7` and `f7` at 10mm; general class `m`).
- `boundary` is the environment: the temperature band the claims hold over and the temperature the dimensions are written at. Every entry has a `source`.
- `policy { waivers: 1 }` stands at file level, before the assembly: it is the file's waiver budget, and it may not exceed the workspace `[policy] waivers` (lithos 10.2). The material row is `.assumed`, so reading it is one counted waiver; that is also why every row prints `grade=assumed [authored]` (2.4; the print form of lithos 4.6, decision N14-L370). The `assumed` on the `use` line and the `waivers: 1` are the same fact seen twice: the import spends the file's one waiver, so the budget is used, not spare (poll r4 S9.6).
- `part brk`: three datums, then the body. `bottom` is the plane z = 0 with material above it (`normal: -z` points out of the material). `top` is 12mm above it, +/- 0.1mm. `bore` is an axis square to `bottom` at x 20, y 15, diameter `10mm +/- H7` (`10.000mm..=10.015mm`), reamed. The body is a 40 x 30 x 12 block standing on `bottom` (its corner at the frame origin) minus a cylinder along `bore` from `bottom` to `top`; the cylinder takes the bore's diameter. The 40 and 30 take the general tolerance (`+/- 0.3mm`, `+/- 0.2mm`); the 12 is the `top` relation and takes its `+/- 0.1mm`.
- `part pin`: one axis datum with diameter `10mm +/- f7` (`9.972mm..=9.987mm`) and a 30mm cylinder on it. The pin has no position of its own: the mate places it.
- `fit` names the hole and the shaft and the temperature set. `Clearance` is a claim (7.7): the pin must never be larger than the hole.
- `mate .. Pinned` makes the two axes collinear and says the joint is that fit. `paths: none`: no stack, load or heat query crosses it (the three projections are `[stack, load, heat]`, 5.2).
- `check pin_fit`: `c` is hole minus shaft: `10.000 - 9.987 = 0.013mm` to `10.015 - 9.972 = 0.043mm`. Both parts name the one `material al`, so the thermal term `d * (alpha_hole - alpha_shaft) * dT` is zero.
- `check brk_mass`: volume is `h * (sx * sy - pi / 4 * d^2)` with the one height source: `11.9 * (39.7 * 29.8 - pi / 4 * 10.015^2) = 13140.98[mm^3]` to `12.1 * (40.3 * 30.2 - pi / 4 * 10.000^2) = 13776.10[mm^3]` (rounded up: an upper bound); times density: `34.955g..=37.471g`, printed outward to 0.01 g as `34.95g..=37.48g` in the report above. In `mass.wc.hi`, `.wc` is the worst-case band of the value and `.hi` its upper end (lithos 3.4).

Try (each a conformance case):
- `d: 10mm +/- p6` on `pin.shank` (`10.015mm..=10.024mm`): `first.pin_in_bore.kind refuted`, `c.wc -0.024mm..=0.000mm`; fix-it a `select` over `iso` shaft classes.
- `made_by: .drill` on `bore`: `H52101 process_cannot_hold` (H7 is IT7; the drill row holds IT10..=IT12).
- Remove `tables iso` from `brk`: `H50402 tol_table_missing`.
- Remove `over boundary.temp_op` from the fit: `H50701 fit_without_temperature`.
- Rename `check brk_mass` to `check brk`: the kernel's duplicate-name refusal (one namespace, 2.2).

### 15.0b Second file: an L bracket with two through holes and one load

Two blocks, two holes, one load case, one `static` check. Same workspace and packages as 15.0; save as `mech/shelf.hem`.

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;

policy { waivers: 1 }

assembly shelf {
    boundary {
        temp_op: -20degC..=60degC source "product spec 2.1",
        hang: load_case { f: [0N, 0N, -4kN] in frame.base, at: brk.hang, factor: 1.5 source "house rule r1 (illustrative)" } source "load table r1 (illustrative)",
    }
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 3mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)" }

    part brk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum bottom: Plane in frame.base { pos: z = 0mm, normal: -z }                                 // underside of the foot; material above
        datum back: Plane { perpendicular: bottom, pos: x = 0mm, normal: -x }                          // back of the wall; material toward +x
        datum mount: Axis { perpendicular: bottom, pos: x = 25mm, pos: y = 15mm, d: 6.6mm +/- 0.1mm }  // screw hole in the foot
        datum hang: Axis { perpendicular: back, pos: y = 15mm, pos: z = 18mm, d: 6.6mm +/- 0.1mm }     // pin hole in the wall
        body: block(on: bottom, size: [40mm, 30mm, 4mm])      // foot: 40 along x, 30 along y, 4 up from `bottom`
            + block(on: back, size: [30mm, 30mm, 4mm])        // wall: 30 along y, 30 along z, 4 in from `back`
            - cylinder(axis: mount) - cylinder(axis: hang)    // through holes: a cut with no length (3.3)
            on skeleton;
    }

    check hang_bearing: static(part: brk, case: boundary.hang.ultimate) {
        method: bearing_stress,
        bearing_diameter: 5.8mm..=6.0mm source "M6 pin, shank diameter range (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

Expected report:
```
shelf.body.brk               bound                        by construction (exact fragment)
shelf.hang_bearing.positive  proved grade=assumed [authored]   method: bearing_stress   margin.wc.lo 0.80
waivers: 1 of 1 (mat.al_6061_t6_plate .assumed)
```

Reading it.
- Placement (3.3, with the figure there). `bottom` has `normal: -z`: the normal points out of the material, so the foot grows toward `+z`. A block on a plane whose normal axis is z takes `sx` along x and `sy` along y; one on a plane whose normal axis is x takes `sx` along y and `sy` along z. With no `from:` the corner is the frame origin projected on the plane. So the foot spans x 0..40, y 0..30, z 0..4 and the wall x 0..4, y 0..30, z 0..30.
- `+` is set union: the two blocks share the corner region x 0..4, z 0..4, and it is counted once.
- `- cylinder(axis: mount)` has no `l:`, `between:` or `span:`: it is a through cut, legal only after `-`, and it takes the axis's `d:`. No top datum is needed to drill through. `mount` (parallel to z at x 25) clears the wall; `hang` (parallel to x at z 18) clears the foot.
- The load case hangs 4kN on the pin hole, downward in `frame.base`; `factor: 1.5` with its source makes the ultimate form `6kN`.
- `bearing_stress` (7.4) is `F / (d * t)`: `d` is the lower end of `bearing_diameter`, `5.8mm`; `t` is the lower limit of the extent, along the hole axis, of the primitive the axis passes through: the wall block's `4mm`, which takes the general tolerance (`+/- 0.1mm`), so `3.9mm`. Stress `6000 / (5.8 * 3.9) = 265.26MPa`; margin `480 / 265.26 - 1 = 0.8095`, printed `0.80` (rounded down).
- The row prints `method: bearing_stress` because that is all it proves (14.3). Bending of the wall at the corner, the foot screw and its thread are not in this file, and no row says they pass (16.2). `net_section_tension`, `shear_out` and `transverse` read a `lug` primitive (7.4).

Try (each a conformance case):
- `+ cylinder(axis: mount)`: `R10201 syntax_unexpected` (a cylinder with no length is a cut only).
- `factor: 1.5` without its source: `H51301 factor_without_source`.
- `bearing_ultimate: 480MPa source "shop row r2 (assumed)"` (no `basis`): `H50301 allowable_without_basis`.
- `f: [0N, 0N, -8kN]`: stress `530.51MPa`, `shelf.hang_bearing.positive refuted`, margin `-0.10`.

### 15.1 Example (a): a hole-shaft fit, three stacks, an engagement and a heat path

The board `sensor_board` (cuprite) authors, in its `mech { }` block, `thickness: 1.6mm +/- 0.16mm ~ norm(3sigma)`, `alpha_z: 50[ppm/K]..=70[ppm/K]` and a thermal pad `u1: { area: 400[mm^2], side: .mount_face, k_z: .., pose: .. }`, each with a source; it is read as `pcb`.

Along x: `slot_l` | spacer 7.0 | standoff 7.3 | board 1.6 | slot_gap 0.30 | `slot_r` (slot 16.2); `relief_floor` is 4.0 beyond `slot_r`; `boss` is 13.9 from `slot_l`.

```hematite
use shop.example.materials as mat assumed;              // rows at origin .assumed (2 read: 2 waivers)
use shop.example.process as acme;               // ream .shop_measured, mill and turn .handbook
use std.tol.iso;                         // ISO 286 / ISO 2768 rows, origin .handbook
use std.fasteners as fast;
use cuprite:sensor_board@b.board_mech as pcb;   // authored mech { } block

policy { waivers: 3 }

assembly sensor_mount {
    boundary {
        temp_op: -40degC..=85degC source "ECSS-Q-ST-70-04 cycle B",
        temp_ref: 20degC source "drawing dimensions hold at 20degC (ISO 1)",
    }
    assume(board_flat, board: pcb, because: "clamped at the standoff and bedded on the pad; flatness confirmed at first article", expires: "2027-06-30");
    frame base;

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] source "shop row al-6061-t6 r2 (assumed)",
        conductivity: 150[W/(m*K)]..=167[W/(m*K)] source "shop row al-6061-t6 r2 (assumed)" }
    material st: Alloy from mat.steel_4140_qt_bar { condition: .qt, product_form: .bar, thickness: 0mm..=50mm,
        valid: { temp: -60degC..=200degC },
        cte: 11.0[ppm/K]..=12.5[ppm/K] source "shop row 4140-qt r1 (assumed)" }

    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum slot_l: Plane { perpendicular: a, pos_window: x = 3mm..=5mm }
        datum slot_r: Plane { parallel: slot_l, dist(slot_l): +16.2mm +/- 0.1mm ~ norm(3sigma) }
        datum end: Plane { perpendicular: a, pos_window: y = 0mm..=2mm }
        datum relief_floor: Plane { parallel: slot_r, dist(slot_r): +4.0mm +/- 0.1mm ~ norm(3sigma) }
        datum boss: Plane { parallel: slot_l, dist(slot_l): +13.9mm +/- 0.1mm ~ norm(3sigma) }
        datum hole_a: Axis { perpendicular: a, d: 10mm +/- H7 ~ norm(3sigma), dist(slot_l): +8.1mm basic, dist(end): +12.5mm basic,
                             position: 0.1mm mmc in lug.drf, made_by: .ream }
        body: feldspar.cad.step("cad/lug.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    part pin: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 10mm +/- f7 ~ norm(3sigma) }
        body: cylinder(axis: shank, l: 30mm) on skeleton;
    }
    part spacer: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base;
        datum bottom: Plane { parallel: top, dist(top): 7.0mm +/- 0.05mm ~ norm(3sigma) }
        body: cylinder(between: [top, bottom], d: 12mm) on skeleton;
    }
    part standoff: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum top: Plane in frame.base;
        datum bottom: Plane { parallel: top, dist(top): 7.3mm +/- 0.08mm ~ norm(3sigma) }
        datum thread: Axis { perpendicular: top, tapped: m3, drill_depth: 6.0mm, tap_chamfer: 0.4mm }
        body: cylinder(between: [top, bottom], d: 6mm) on skeleton;
    }
    part cold_plate: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum face: Plane in frame.base;
        body: block(on: face, size: [60mm, 40mm, 10mm]) on skeleton;
    }
    frame lug.drf from datums(lug.a, lug.slot_l, lug.end);

    fit pin_in_lug: Clearance over boundary.temp_op { hole: lug.hole_a, shaft: pin.shank }
    mate pin_lug: Pinned { a: pin.shank, b: lug.hole_a, fit: pin_in_lug, paths: [load] }
    mate sp_lug: Fixed { a: spacer.bottom, b: lug.slot_l, paths: [stack, heat],
        contact: { area: 110[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate so_sp: Fixed { a: standoff.bottom, b: spacer.top, paths: [stack, heat],
        contact: { area: 27[mm^2], roughness: Ra(0.8um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate pcb_so: Fastened { a: pcb.mount_face, b: standoff.top, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3], paths: [stack, load, heat],
        engagement_min: 1.0 * 3mm source "shop standard r3: steel screw in 6061, strip calc",
        contact: { area: 20[mm^2], roughness: Ra(1.6um), pressure: 1MPa..=3MPa source "clamp calc r1",
                   interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)" }
    mate die_pad: Fixed { a: pcb.u1.thermal_pad, b: lug.boss, paths: [heat],
        contact: { area: 400[mm^2], overlap: 400[mm^2]..=400[mm^2] source "layout rev b and lug drawing r3: the pad lies inside the boss face at every placement limit", roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r2, deflection curve",
                   interface: .filler(k: 5.0[W/(m*K)]..=6.0[W/(m*K)], t: pad_gap.wc, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r2" }
    mate lug_plate: Fixed { a: lug.a, b: cold_plate.face, paths: [heat],
        contact: { area: 400[mm^2], overlap: 400[mm^2]..=400[mm^2] source "cold plate ICD r1: the lug foot lies inside the plate face", roughness: Ra(0.8um), pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r1, deflection curve",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: 0.25mm..=0.30mm, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r1" }

    heat_path die_to_plate = die_pad -> conduct(lug, len: 10mm, area: 400[mm^2], source_area: 400[mm^2]) -> lug_plate;
    stack slot_gap = gap(pcb.far_face, lug.slot_r) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;
    stack head_gap = gap(pcb.far_face, lug.relief_floor) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;
    stack pad_gap = gap(lug.boss, pcb.u1.thermal_pad) along x in frame.base through [sp_lug, so_sp, pcb_so] over boundary.temp_op;

    check pin_fit: fit(pin_in_lug) {
        require runs_free: c_min >= 0.005mm over boundary.temp_op;
        require not_sloppy: c_max <= 0.060mm over boundary.temp_op;
    }
    check gap: stack(slot_gap) {                    // gap inside the braces is the stack, not this check's name
        require assembles: gap >= 0mm at rss(3sigma);
        require rattle: gap.wc.hi <= 0.75mm;
    }
    check head: stack(head_gap) { require head_clear: head_gap.wc.lo >= fast.iso4762.m3x6.head_h.hi + fast.iso7089.m3.t.hi; }
    check pad: stack(pad_gap) { require pad_fits: pad_gap.wc within 0.15mm..=0.65mm; }
    carry conductances: Conductances role value { die_to_plate: die_to_plate.conductance() }
}
```

`spacer.top` and `standoff.top` state no axis, so `dist(top)` is a pure offset and its sign is irrelevant (3.2); once a datum states `pos`, `pos_window` or `normal` the sign matters, as in 15.3.

Expected report:
```
sensor_mount.body.lug               bound                       datums bound 7/7, unbound body faces: 2 (unnamed, fine)
sensor_mount.pin_fit.runs_free      proved grade=assumed [authored]  c.wc 0.0052mm..=0.0515mm  worst at temp_op=-40degC
sensor_mount.pin_fit.not_sloppy     proved grade=assumed [authored]  c.wc 0.0052mm..=0.0515mm  worst at temp_op=85degC
sensor_mount.pin_in_lug.kind        proved grade=assumed [authored]  Clearance: c_min 0.0052mm >= 0mm
sensor_mount.gap.assembles          proved grade=assumed [authored]  statistical(3sigma)  wc -0.0946mm..=0.6942mm  stat 0.0845mm..=0.5152mm  yield 99.998% (centered, no shift)
                                                                sens pcb.thickness 0.160mm, lug.slot_r 0.100mm, standoff 0.080mm, spacer 0.050mm  path sp_lug, so_sp, pcb_so
sensor_mount.gap.rattle             proved grade=assumed [authored]  wc.hi 0.6942mm <= 0.75mm
sensor_mount.head.head_clear        proved grade=assumed [authored]  wc.lo 3.806mm >= 3.55mm
sensor_mount.pad.pad_fits           proved grade=assumed [authored]  wc 0.1694mm..=0.6307mm within 0.15mm..=0.65mm
sensor_mount.pcb_so.engagement      proved                      wc 3.45mm..=4.35mm within 3.0mm (engagement_min, shop standard r3)..=5.6mm (tap_depth); geometric engagement
sensor_mount.die_to_plate           conductance                 1.07[W/K]..=2.01[W/K]  bound: .lower (one column)  nodes [lug]  from pcb.u1.thermal_pad to cold_plate.face  valid.temp -40degC..=85degC
waivers: 3 of 3 (mat.al_6061_t6_plate .assumed, mat.steel_4140_qt_bar .assumed, board_flat)
```

Derivation.
- Fit: `H7` at 10mm is `10.000mm..=10.015mm`, `f7` is `9.972mm..=9.987mm`; at `temp_ref` `c = 0.013mm..=0.043mm`. Shared `dT = -60K..=+65K`; `alpha_al - alpha_st = 10..=13 ppm/degC`; the thermal term is `10mm * (10..=13)e-6 * dT`: at -40degC `-7.8um..=-6.0um`, at 85degC `+6.5um..=+8.45um`. `c_min = 0.013 - 0.0078 = 0.0052mm`; `c_max = 0.043 + 0.00845 = 0.05145mm`, printed `0.0515mm`.
- Slot stack: nominal `16.2 - 7.0 - 7.3 - 1.6 = 0.30mm`; `sum |s_k| = 0.10 + 0.05 + 0.16 + 0.08 = 0.39mm`. CTE-sensitive (aluminium and FR4). Thermal: aluminium nets `16.2 - 7.0 - 7.3 = 1.9mm`, the board `1.6mm` through its thickness; hot (`+65K`) aluminium `+2.779um..=+2.964um`, board `-7.28um..=-5.20um`; cold (`-60K`) aluminium `-2.736um..=-2.565um`, board `+4.80um..=+6.72um`; union `-4.501um..=+4.155um`. `wc = -0.09450mm..=0.694155mm`, printed `-0.0946mm..=0.6942mm`. `stat`: `sqrt(0.0445) = 0.21095mm`, so `0.0845mm..=0.5152mm` after the thermal shift. `yield`: `z = (0.30 - 0.0045) / 0.0703 = 4.20`, one-sided tail `1.3e-5`, printed 99.998%.
- Head stack: nominal `4.30mm`, `sum |s_k| = 0.49mm`, thermal over 5.9mm of aluminium and the board `-3.696um..=+4.004um`; `wc.lo = 3.8063mm`; bound `3.00 + 0.55 = 3.55mm` (ISO 4762 M3 head height maximum plus the ISO 7089 washer maximum, package rows).
- Pad stack: the pad lies in the `mount_face` plane; nominal `7.0 + 7.3 - 13.9 = 0.40mm`, `sum |s_k| = 0.23mm`, thermal over 0.4mm of aluminium `-0.576um..=+0.624um`; `wc = 0.16942mm..=0.63062mm`.
- Engagement (section 5.4): `5.76 - 0.55 - 1.76 = 3.45mm` to `6.24 - 0.45 - 1.44 = 4.35mm` (`m3x6` length `5.76mm..=6.24mm`, washer `0.45mm..=0.55mm`, grip = board thickness); `tap_depth = 6.0 - 0.4 = 5.6mm`.
- Conductance: `die_pad` filler `1 / (t / (k * A) + 2 * r / A)` with `t = pad_gap.wc`: `2.408[W/K]..=8.293[W/K]`; `conduct(lug)` `150..=167 * 400e-6 / 10e-3 = 6.00[W/K]..=6.68[W/K]`; `lug_plate` `2.857[W/K]..=4.375[W/K]`; series `1 / (0.41535 + 0.16667 + 0.35) = 1.0729[W/K]` to `1 / (0.12058 + 0.14970 + 0.22857) = 2.0046[W/K]`. One column: `conduct(lug)` area 400 = source_area 400 = both adjoining contact areas 400, so `bound: .lower`. `contact_area_exceeds_face` holds: `sp_lug` 110mm^2 and `so_sp` 27mm^2 lie under the spacer end face (`pi / 4 * 11.9^2 = 111.22[mm^2]` at `d.lo`, general class f) and the standoff end face (`pi / 4 * 5.95^2 = 27.81[mm^2]`); the pad face is 400mm^2 (board row), the `lug.boss` face-table area exceeds 400mm^2, `cold_plate.face` is 2400mm^2.
- `H50702 isothermal_over_heat_path` does not fire: the stacks cross `sp_lug`, `so_sp`, `pcb_so`, none of which `die_to_plate` lists (`die_pad` is a closure the stacks read, never cross).

Edits (each a conformance case):
- Add `require never_interferes: gap.wc.lo >= 0mm;`: refuted, witness "all four at their adverse limit at 85degC: -0.0946mm"; fix-it ranks `pcb.thickness` (the board owner's fact) and `lug.slot_r` by `cost_per_it_step`.
- `pin.shank` `d: 10mm +/- g6` (`9.986mm..=9.995mm`): `runs_free` refuted at -40degC, `c_min = 0.005 - 0.0078 = -0.0028mm`; fix-it `+/- f7`.
- The board owner changes `pcb.thickness` to `2.4mm +/- 0.2mm` at revision `d` and the `use` line names `@d`: `H52007 engagement_short` (`2.61mm..=3.59mm` below 3.0mm), `gap.assembles` refuted (nominal -0.50mm; `stat -0.7509mm..=-0.2497mm`, thermal `-8.141um..=+7.515um`), `head_clear` refuted (`wc.lo 2.967mm < 3.55mm`). Fix-its: the `select` over `fast.iso4762` returns `{}` (`m3x8` engages `4.56mm..=5.64mm`, past `tap_depth` 5.6mm: `H52010 engagement_bottoms`); the pair `m3x8` with `drill_depth: 6.1mm` (`tap_depth` 5.7mm) closes the engagement; `slot_r dist(slot_l): +17.0mm` restores the slot (`assembles stat 0.0503mm..`, `rattle wc.hi 0.7365mm`) and the relief (`head_clear wc.lo 3.767mm`).
- Remove `tables iso` from `lug`: `H50402 tol_table_missing`.

### 15.2 Example (b): a lug static check with a ladder term

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;

policy { waivers: 1 }

assembly hinge {
    boundary {
        limit_1: load_case { f: [0N, 10kN, 0N] in frame.base, at: lug.hole_a, factor: 1.5 source "FAR 25.303" } source "hinge load table r1 (illustrative)",
        temp_op: -55degC..=70degC source "DO-160G cat. B2",
    }
    frame base;
    frame lug_l from base by pose(t: [0mm, 0mm, 40mm], r: rot_y(90deg));

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -60degC..=100degC },
        yield_strength: 241MPa basis .b_basis source "shop row al-6061-t6 r2 (assumed; MMPDS 3.6.2.0(b) is the licensed source)",
        ultimate_strength: 290MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_yield: 386MPa basis .b_basis source "shop row r2 (assumed)",
        bearing_ultimate: 480MPa basis .b_basis source "shop row r2 (assumed)",
        shear_yield: 139MPa basis .b_basis source derived("0.577 * yield_strength, von Mises"),
        shear_ultimate: 186MPa basis .b_basis source "shop row r2 (assumed)" }

    part lug: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum a: Plane in frame.lug_l { normal: -x }
        datum hole_a: Axis { perpendicular: a, d: 10mm +/- H7, made_by: .ream }
        body: lug(face: a, hole: hole_a, toward: +y, w: 25mm +/- 0.1mm, t: 6.35mm +/- 0.05mm, e: 12.5mm +/- 0.1mm) on skeleton;
    }

    unmodelled lug_eps {
        method_scatter: gain on stress = band(1.0..=1.10) source("lug method vs test scatter, shop memo r1 (illustrative)") retire: bench(static_test)
    }

    check lug_yield: static(part: lug, case: boundary.limit_1) within(lug_eps) {
        method: net_section_tension + bearing_stress + shear_out,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit hinge pin: bearing taken on the hole diameter, shop memo r1 (illustrative)",
        require positive: margin >= 0.0;
    }
    check lug_ult: static(part: lug, case: boundary.limit_1.ultimate) within(lug_eps) {
        method: net_section_tension + bearing_stress + shear_out,
        bearing_diameter: 10.000mm..=10.015mm source "close-fit hinge pin: bearing taken on the hole diameter, shop memo r1 (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

Expected report:
```
hinge.lug_ult.positive    proved grade=assumed [authored]  method: net_section_tension + bearing_stress + shear_out   margin.wc.lo 0.15 (shear_out governs; net_section_tension 0.81, bearing_stress 1.01)
                                                      sens shear_out: e 0.016, t 0.009, d 0.001
                                                      terms: method_scatter open bench(static_test) at 0 in margin
                                                      hil_debt about 0.75 (1.155 * 0.10 / 0.155)   gating_debt 0.75
hinge.lug_yield.positive  proved grade=assumed [authored]  method: net_section_tension + bearing_stress + shear_out   margin.wc.lo 0.29 (shear_out governs; net_section_tension 1.26, bearing_stress 1.43)   hil_debt about 0.44
waivers: 1 of 1
```

Derivation (section 7.4; `w.lo = 24.9mm`, `t.lo = 6.30mm`, `e.lo = 12.4mm`, `d = 10.000mm..=10.015mm`). Ultimate `F = 15kN`: net section `15000 / ((24.9 - 10.015) * 6.30) = 159.96MPa`, margin `290 / 159.96 - 1 = 0.813`; bearing `15000 / (10.0 * 6.30) = 238.10MPa`, margin `1.016`; shear-out `15000 / (2 * (12.4 - 5.0075) * 6.30) = 161.04MPa`, margin `186 / 161.04 - 1 = 0.155`. Limit `F = 10kN`: shear-out `107.36MPa`, margin `139 / 107.36 - 1 = 0.295`; net section 1.26; bearing 1.43. Sensitivities are `|dMargin/dx| * half-width`: `e` `0.1562 * 0.1`, `t` `0.1833 * 0.05`, `d` `0.0781 * 0.0075`. Debt: `(1 + 0.155) * 0.10 / 0.155 = 0.745`; `(1 + 0.295) * 0.10 / 0.295 = 0.439`. The open term sits outside the margin (section 9.3); its band is an authored fact like the `.assumed` material row, so the rows grade `assumed` (cause `authored`). A release `envelope { max_hil_debt: 0.5 }` refuses `lug_ult` until `bench(static_test)` closes the term or `e` is widened (`e = 13.5mm +/- 0.1mm`: shear-out margin 0.31, debt about 0.42). Load resolution (7.4): `lug_l` is `base` turned about `y`, so `u_a` (`toward: +y`) is base `y`, the face normal `u_n` is base `z` and `u_t` is base `x`. The load is along `+y`: `F_axial = |f|`, `F_tr = 0`, `F_oop = 0`, and no `transverse` mode is needed.

Edits:
- `require positive: margin >= 0.0 at rss(3sigma);` on either check: `R25407 rss_on_hard_limit`.
- The key `stress_concentration: 1.0..=1.25 source "peterson ch4"` on `lug_ult` instead of the term: margin `1.155 / 1.25 - 1 = -0.076`, refuted, no debt.
- `valid: { temp: -50degC..=100degC }`: `R25901 outside_validity_domain` printing `-55degC`.
- `factor: 1.5` without its source: `H51301 factor_without_source`.
- `f: [3kN, 10kN, 0N] in frame.base`: base `x` is `u_t`, so `F_tr = 3kN` and both checks raise `H51702 in_plane_transverse_unmodelled`. Adding `+ transverse` and `transverse_efficiency: 0.70..=0.75 source "lug method chart, ultimate (illustrative)"` to `lug_ult`: `F_axial = 15kN`, `F_tr = 4.5kN`; `R_a = 161.04 / 186 = 0.8658` (shear-out), `R_tr = 4500 / (0.70 * 10.0 * 6.30 * 290) = 0.3519`; `0.8658^1.6 + 0.3519^1.6 = 0.7941 + 0.1880 = 0.9821`; margin `1 / 0.9821^0.625 - 1 = 0.011`, printed `0.01` (`transverse` governs; the axial modes alone would have printed 0.15).
- `f: [0N, 10kN, 1kN] in frame.base`: base `z` is the face normal, `F_oop = 1kN`: `H51701 out_of_plane_unmodelled`, with or without `transverse`.
- `yield_strength: 276MPa typ source "vendor sheet"`: `H50301 allowable_without_basis` on `lug_yield`.

### 15.3 Example (c): a late change on a load path

Modelled after the 1981 Hyatt Regency walkway change; NBSIR 82-2465 states the hanger change "essentially doubled the load" on the connection [B]. Two walkway box beams hang from the roof on one continuous rod; the box4 connection carries only the upper walkway.

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;

policy { waivers: 1 }

assembly walkway {
    boundary {
        walk4: load_case { f: [0kN, 0kN, -90kN] in frame.base, at: box4.web_hole, factor: 1.6 source "load table r1 (illustrative)" } source "load table r1 (illustrative)",
        walk2: load_case { f: [0kN, 0kN, -90kN] in frame.base, at: box2.web_hole, factor: 1.6 source "load table r1 (illustrative)" } source "load table r1 (illustrative)",
    }
    frame base;
    material st: Alloy from mat.a36_plate { condition: .as_rolled, product_form: .plate, thickness: 6mm..=40mm,
        valid: { temp: -20degC..=50degC },
        bearing_ultimate: 486MPa basis .min_spec source "shop row a36 r1 (assumed)" }

    part roof: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_c, process: any_of(acme.structural),
        datum anchor_a: Plane in frame.base { pos: z = 12000mm, normal: -z }
        body: plate(on: anchor_a, size: [400mm, 400mm], t: 30mm) on skeleton;
    }
    part rod_u: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_c, process: any_of(acme.structural),
        datum top: Plane in frame.base { normal: z }
        datum axis: Axis { perpendicular: top, d: 32mm +/- 0.5mm }
        body: cylinder(axis: axis, l: 4000mm) on skeleton;
    }
    part box4: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_c, process: any_of(acme.structural),
        datum web: Plane in frame.base { normal: z }
        datum web_hole: Axis { perpendicular: web, pos: x = 100mm, pos: y = 1500mm, d: 34mm +/- 0.5mm }
        body: plate(on: web, size: [200mm, 3000mm], t: 10mm +/- 0.1mm) - cylinder(axis: web_hole, l: 12mm) on skeleton;
    }
    part box2: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_c, process: any_of(acme.structural),
        datum web: Plane in frame.base { normal: z }
        datum web_hole: Axis { perpendicular: web, pos: x = 100mm, pos: y = 1500mm, d: 34mm +/- 0.5mm }
        body: plate(on: web, size: [200mm, 3000mm], t: 10mm +/- 0.1mm) - cylinder(axis: web_hole, l: 12mm) on skeleton;
    }

    mate roof_rod: Fastened { a: roof.anchor_a, b: rod_u.top, fasteners: fast.nut_washer.m32, paths: [load] }
    mate box4_rod: Fastened { a: box4.web_hole, b: rod_u.axis, fasteners: fast.nut_washer.m32, paths: [load] }
    mate box2_rod: Fastened { a: box2.web_hole, b: rod_u.axis, fasteners: fast.nut_washer.m32, paths: [load] }

    load_path p4 = path(box4.web_hole -> roof.anchor_a);
    check box4_conn: static(part: box4, case: p4.ultimate) {
        method: bearing_stress,
        bearing_diameter: 33.5mm..=34.5mm source "bearing taken on the hole diameter; stands in for the nut-and-washer bearing (illustrative)",
        require positive: margin >= 0.0;
    }
}
```

First run: the query finds that only `walk4` reaches `roof.anchor_a` through `box4.web_hole`; `walk2` enters the rod at `box2_rod` and goes straight up. Demand `90kN * 1.6 = 144kN`; capacity `d.lo * t.lo * bearing_ultimate = 33.5mm * 9.9mm * 486MPa = 161.18kN`; `walkway.box4_conn.positive proved grade=assumed [authored] method: bearing_stress margin 0.11` (`161.18 / 144 - 1 = 0.119`). The bearing mode stands in for the nut-and-washer bearing on the web; the capacity is illustrative.

The late change splits the rod: one new part, one new mate, one changed mate end.
```hematite
    part rod_l: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_c, process: any_of(acme.structural),
        datum top: Plane in frame.base { normal: z }
        datum axis: Axis { perpendicular: top, d: 32mm +/- 0.5mm }
        datum bottom: Plane { parallel: top, dist(top): -4000mm +/- 5mm }
        body: cylinder(axis: axis, between: [top, bottom]) on skeleton;
    }
    mate rod_splice: Fastened { a: box4.web_hole, b: rod_l.top, fasteners: fast.nut_washer.m32, paths: [load] }   // new
    mate box2_rod: Fastened { a: box2.web_hole, b: rod_l.bottom, fasteners: fast.nut_washer.m32, paths: [load] }  // b changed
```
Nobody edited `box4_conn`. Expected:
```
walkway.box4_conn.positive   refuted   margin -0.45 (demand 288kN = 2 x 90kN x 1.6, capacity 161.18kN)
  stale by mate rod_splice (new), mate box2_rod.b (rod_u.axis -> rod_l.bottom)
  path p4: box2.web_hole -> box2_rod -> rod_l -> rod_splice -> box4.web_hole -> box4_rod -> rod_u -> roof_rod -> roof.anchor_a
```
`161.18 / 288 - 1 = -0.4403`, printed `-0.45` (rounded down). The refusal arrives at the edit, attached to the claim the edit invalidated, with the path that explains why.

### 15.4 Example (d): a late edit with stable identity

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;

policy { waivers: 2 }

assembly bracket_edit {
    boundary {
        temp_op: -20degC..=60degC source "ICD r2",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 6.35mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] source "shop row al-6061-t6 r2 (assumed)" }
    material st: Alloy from mat.steel_4140_qt_bar { condition: .qt, product_form: .bar, thickness: 0mm..=50mm,
        valid: { temp: -60degC..=200degC },
        cte: 11.0[ppm/K]..=12.5[ppm/K] source "shop row 4140-qt r1 (assumed)" }

    part brk: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum base: Plane in frame.base { pos: z = 0mm, normal: -z }
        datum top: Plane { parallel: base, dist(base): +18mm +/- 0.05mm }      // was +12mm
        datum boss: Axis { perpendicular: base, d: 8mm +/- H7, made_by: .ream }
        body: feldspar.cad.step("cad/brk.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    part lid: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum rim: Plane in frame.base { normal: -z }
        datum inner: Plane { parallel: rim, dist(rim): +25mm +/- 0.1mm }
        body: feldspar.cad.step("cad/lid.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    part pin: Solid {
        material: st, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_f, process: any_of(acme.cnc_lathe),
        datum shank: Axis in frame.base { d: 8mm +/- f7 }
        body: cylinder(axis: shank, l: 20mm) on skeleton;
    }

    fit pin_in_boss: Clearance over boundary.temp_op { hole: brk.boss, shaft: pin.shank }
    mate lid_brk: Fixed { a: lid.rim, b: brk.base, paths: [stack], align: 0mm +/- 0.05mm source "lid rim set flush with the base plane on assembly fixture r1" }
    mate pin_brk: Pinned { a: pin.shank, b: brk.boss, fit: pin_in_boss, paths: [load] }
    stack lid_gap = gap(brk.top, lid.inner) along z in frame.base over boundary.temp_op;
    check lid_clear: stack(lid_gap) { require clear: lid_gap.wc.lo >= 0.5mm; }
    check boss_fit: fit(pin_in_boss) { require runs_free: c_min >= 0.005mm over boundary.temp_op; }
}
```
The designer raises the top to 18mm in CAD and edits the relation. The kernel rebuilds the body and renumbers its faces. Expected:
```
bracket_edit.body.brk           bound                       datums bound 3/3; brk.top -> face 9 (was face 6; plane offset +6mm, same surface family)
stale: bracket_edit.lid_clear.clear (reads brk.top)
untouched: bracket_edit.boss_fit.runs_free (reads brk.boss, brk.base)
untouched: bracket_edit.pin_in_boss.kind (reads brk.boss, pin.shank)
bracket_edit.lid_clear.clear    proved grade=assumed [authored]  wc.lo 6.793mm >= 0.5mm
bracket_edit.boss_fit.runs_free proved grade=assumed [authored]  c.wc.lo 0.0088mm >= 0.005mm (at -20degC)
waivers: 2 of 2
```
`lid_gap`: `25 - 18 = 7.0mm`, contributors `0.10 + 0.05 + 0.05 (lid_brk align: `lid.rim` and `brk.base` both face `-z`, a flush mate, section 5.1) = 0.20mm`, one CTE source (the one `material al`: not CTE-sensitive; `over` is written because the assembly declares `temp_op`, 4.5), evaluated over `temp_op` (`dT = -40K..=+40K`) with the single-material term over the net 7.0mm of aluminium, `-6.72um..=+6.72um`, so `wc.lo = 6.80 - 0.00672 = 6.79328mm`, printed `6.793mm`. Fit: `H7` at 8mm `8.000mm..=8.015mm`, `f7` `7.972mm..=7.987mm`, at -20degC the thermal term `8mm * (10..=13)e-6 * -40K = -4.16um..=-3.2um`, `c_min = 0.013 - 0.00416 = 0.00884mm`.

CAD moved, source not edited: `H50801 datum_unbound` ("`brk.top` coincides with no face of `brk.body` within `2 * shape_tol` (0.02mm); nearest planar face at +6.000mm (not matched)"). Evidence for the failure class this prevents: [A] FreeCAD/FreeCAD#17041, #27266, #29154.

### 15.5 Example (e): an enclosure for the cuprite BLDC board `esc_a`

The cuprite board `esc_a` (rev `r1`) authors its `mech { }` block; shown here with every elided entry written out:
```cuprite
  mech {
    outline: rect(80mm, 50mm) in frame.board source "layout r1 (authored)",
    mount_face: .bottom,
    thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
    alpha_z: 50[ppm/K]..=70[ppm/K] source "FR4 ds", alpha_xy: 14[ppm/K]..=17[ppm/K] source "FR4 ds",
    bow_twist: 0mm..=0.71mm source "IPC-6012 0.75% of the 94.3mm diagonal",
    mounting_holes: { mh1: { pos: [5mm, 5mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false }, mh2: { pos: [75mm, 5mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false },
                      mh3: { pos: [5mm, 45mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false }, mh4: { pos: [75mm, 45mm] +/- 0.1mm source "drill registration, fab class 2", d: 3.2mm +/- 0.1mm, plated: false } }
                      source "drill table r1",
    connectors: { j_vin: { pose: [80mm, 25mm, 0mm] facing +x, access_box: box(12mm, 10mm, 8mm) } },
    thermal_pads: { q[0]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [20mm, 15mm] },
                    q[1]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [30mm, 15mm] },
                    q[2]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [40mm, 15mm] },
                    q[3]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [20mm, 35mm] },
                    q[4]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [30mm, 35mm] },
                    q[5]: { area: 30[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "via array 16 x 0.3mm calc r2", pose: [40mm, 35mm] } },
    height_max: { mount_face: 12.5mm source "c_bus ds (12.0mm) + seating 0.5mm", far_face: 0mm source "test pads only on far face (no height)" },
    mass: 42g..=48g source "BOM roll-up r1",
  }
```
The FETs stand on `mount_face`; the board's `far_face` sits on the enclosure bosses, and heat leaves each FET through the board's via array into a pedestal.

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:esc_a@r1.board_mech as pcb;

policy { waivers: 2 }

assembly esc_box {
    boundary {
        temp_op: -20degC..=70degC source "enclosure ICD r1 (authored; no fluorite system in this workspace, so no part_temp row)",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    frame lid_f;                                    // placed by the lid's mates
    assume(board_flat, board: pcb, because: "four M3 screws and the pad preload flatten the board; flatness confirmed at first article", expires: "2027-06-30");

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 3mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] source "shop row r2 (assumed)",
        conductivity: 150[W/(m*K)]..=167[W/(m*K)] source "shop row r2 (assumed)",
        density: 2.66[g/cm^3]..=2.72[g/cm^3] source "shop row r2 (assumed)" }

    part base: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }                  // inner floor
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }     // outer face
        datum boss_top: Plane { parallel: floor, dist(floor): +6.0mm +/- 0.05mm ~ norm(3sigma) }
        datum ped_top: Plane { parallel: floor, dist(floor): +5.6mm +/- 0.05mm ~ norm(3sigma) }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum boss_ax_1: Axis { perpendicular: floor, pos: x = 7mm basic, pos: y = 7mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 77mm basic, pos: y = 7mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_3: Axis { perpendicular: floor, pos: x = 7mm basic, pos: y = 47mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_4: Axis { perpendicular: floor, pos: x = 77mm basic, pos: y = 47mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum ped_ax_0: Axis { perpendicular: floor, pos: x = 22mm, pos: y = 17mm }
        datum ped_ax_1: Axis { perpendicular: floor, pos: x = 32mm, pos: y = 17mm }
        datum ped_ax_2: Axis { perpendicular: floor, pos: x = 42mm, pos: y = 17mm }
        datum ped_ax_3: Axis { perpendicular: floor, pos: x = 22mm, pos: y = 37mm }
        datum ped_ax_4: Axis { perpendicular: floor, pos: x = 32mm, pos: y = 37mm }
        datum ped_ax_5: Axis { perpendicular: floor, pos: x = 42mm, pos: y = 37mm }
        body: block(on: floor_out, size: [84mm, 54mm, 3.0mm], from: [x_lo, y_lo])          // 3.0mm spans floor_out..floor: takes +/- 0.1mm
            + cylinder(axis: boss_ax_1, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm)
            + cylinder(axis: boss_ax_3, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_4, between: [floor, boss_top], d: 6mm)
            + cylinder(axis: ped_ax_0, between: [floor, ped_top], d: 6.4mm +/- 0.05mm) + cylinder(axis: ped_ax_1, between: [floor, ped_top], d: 6.4mm +/- 0.05mm)
            + cylinder(axis: ped_ax_2, between: [floor, ped_top], d: 6.4mm +/- 0.05mm) + cylinder(axis: ped_ax_3, between: [floor, ped_top], d: 6.4mm +/- 0.05mm)
            + cylinder(axis: ped_ax_4, between: [floor, ped_top], d: 6.4mm +/- 0.05mm) + cylinder(axis: ped_ax_5, between: [floor, ped_top], d: 6.4mm +/- 0.05mm)
            on skeleton;
    }
    frame base.drf from datums(base.floor, base.x_lo, base.y_lo);

    part lid: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum lip: Plane in frame.lid_f { pos_window: z = -1mm..=1mm, normal: -z }
        datum inner: Plane { parallel: lip, dist(lip): +20.0mm +/- 0.1mm ~ norm(3sigma) }      // first attempt
        datum x_lo: Plane { perpendicular: lip, pos_window: x = -1mm..=1mm, normal: -x }
        datum y_lo: Plane { perpendicular: lip, pos_window: y = -1mm..=1mm, normal: -y }
        datum cut_vin: Axis { perpendicular: x_lo, dist(y_lo): +27.0mm +/- 0.10mm, dist(lip): +7.6mm +/- 0.15mm, d: 16mm +/- 0.2mm }
        body: feldspar.cad.step("cad/lid.step", units: .mm, shape_tol: 0.01mm)
            bounding block(on: lip, size: [84.4mm, 54.4mm, 22.2mm], from: [x_lo, y_lo], offset: [-0.2mm, -0.2mm])
                   - block(on: lip, size: [79.6mm, 49.6mm, 19.8mm], from: [x_lo, y_lo], offset: [2.2mm, 2.2mm])
                   - cylinder(axis: cut_vin, from: x_lo, span: 81.0mm..=86.0mm, d: 15.8mm)
            on skeleton;
    }

    mate pcb_base_1: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_1, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_2: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_3: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_3, hole: pcb.mh3, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_4: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_4, hole: pcb.mh4, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate lid_base: Fixed { a: lid.lip, b: base.floor, paths: [stack] }
    mate lid_x: Fixed { a: lid.x_lo, b: base.x_lo, paths: [stack], align: 0mm +/- 0.05mm source "assembly instruction r1: lid edges set flush on two stops" }
    mate lid_y: Fixed { a: lid.y_lo, b: base.y_lo, paths: [stack], align: 0mm +/- 0.05mm source "assembly instruction r1: lid edges set flush on two stops" }
    contact gp_ped = { area: 30[mm^2], roughness: Ra(1.6um), pressure: 0.1MPa..=0.3MPa source "gap pad ds r2, deflection curve",
                       interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: ped_gap.wc, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad ds r2";   // one record, six mates (5.3)
    mate fet_pad_0: Fixed { a: pcb.q[0].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }
    mate fet_pad_1: Fixed { a: pcb.q[1].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }
    mate fet_pad_2: Fixed { a: pcb.q[2].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }
    mate fet_pad_3: Fixed { a: pcb.q[3].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }
    mate fet_pad_4: Fixed { a: pcb.q[4].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }
    mate fet_pad_5: Fixed { a: pcb.q[5].thermal_pad.opposite, b: base.ped_top, paths: [heat], contact: gp_ped }

    stack lid_gap = gap(pcb.mount_face, lid.inner) along z in frame.base through [pcb_base_1, lid_base] over boundary.temp_op;
    stack ped_gap = gap(base.ped_top, pcb.far_face) along z in frame.base through [pcb_base_1] over boundary.temp_op;   // aluminium only: one CTE source
    heat_path q0_to_base = pcb.q[0].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_0
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;   // pedestal 5.6mm plus floor 3.0mm, one column
    heat_path q1_to_base = pcb.q[1].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_1
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;
    heat_path q2_to_base = pcb.q[2].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_2
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;
    heat_path q3_to_base = pcb.q[3].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_3
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;
    heat_path q4_to_base = pcb.q[4].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_4
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;
    heat_path q5_to_base = pcb.q[5].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_5
        -> conduct(base, len: 8.45mm..=8.75mm, area: 30[mm^2], source_area: 30[mm^2]) -> base.floor_out;

    check tall: stack(lid_gap) { require parts_clear: lid_gap.wc.lo >= pcb.height_max.mount_face; }
    check pad: stack(ped_gap) { require pad_fits: ped_gap.wc within 0.25mm..=0.55mm; }
    check vin: cutout(lid.cut_vin, pcb.connector(j_vin)) {
        require aligned_y: offset_y.wc within -0.65mm..=0.65mm over boundary.temp_op;    // bezel bound: the 16mm cut leaves 3mm around the 10mm-wide access box
        require aligned_z: offset_z.wc within -0.5mm..=0.5mm over boundary.temp_op;
    }
    check vin_access: access(pcb.connector(j_vin)) { require reachable: clear; }
    check base_mass: mass(base) { require light: mass.wc.hi <= 45g; }

    carry conductances: Conductances role value { q0_to_base: q0_to_base.conductance(), q1_to_base: q1_to_base.conductance(),
        q2_to_base: q2_to_base.conductance(), q3_to_base: q3_to_base.conductance(), q4_to_base: q4_to_base.conductance(),
        q5_to_base: q5_to_base.conductance() }
    carry mech_intent: MechIntent role value {
        outline: box(0mm..=84mm, 0mm..=54mm, -3mm..=22mm) in frame.base,
        height_zones: [zone { region: box(2mm..=82mm, 2mm..=52mm, 7.6mm..=20mm) in frame.base, max: lid_gap.wc.lo, from: .mount_face }],
        pd: 2, ip: .ip40, altitude: 0m..=2000m,
        mounts: { boss_top: { conductive: true source "bare machined 6061, no finish", board_loads: 0N..=20N source "M3 clamp calc r1",
                              spacing_to_chassis: { far_face: ped_gap.wc } } },
    } source "enclosure ICD r1";
}
```
The expected report lists the `q0` rows; `q1` .. `q5` print the same values.

Expected first run:
```
esc_box.body.base                bound                       by construction (exact fragment)
esc_box.body.lid                 bound                       datums bound 5/5, unbound body faces: 9 (unnamed, fine); bracket holds (0 probe points outside)
esc_box.pcb_base_1.engagement    H52007 engagement_short     wc 3.45mm..=4.35mm < 4.5mm (engagement_min 1.5 * 3mm, shop standard r3)
  fix: select screw = fast.iso4762 where d == 3mm and engagement(this).wc.lo >= 4.5mm and engagement(this).wc.hi <= 6.6mm explain;
       -> m3x8 (engages 5.40mm..=6.40mm; tap_depth 6.6mm)
  (pcb_base_2 .. pcb_base_4: the same)
esc_box.tall.parts_clear         refuted                     wc.lo 12.079mm < 12.5mm (c_bus)   witness: lid.inner, base.boss_top, pcb.thickness at adverse limits, -20degC
  path pcb_base_1, lid_base   sens pcb.thickness 0.160mm, lid.inner 0.100mm, base.boss_top 0.050mm   thermal -0.0103mm..=+0.0128mm
  fix: lid.inner dist(lip) +20.0mm -> +21.0mm  (wc.lo 13.079mm)
esc_box.pad.pad_fits             proved grade=assumed [authored]  wc 0.299mm..=0.501mm within 0.25mm..=0.55mm
esc_box.vin.aligned_y            proved grade=assumed [authored]  offset_y.wc -0.60mm..=0.60mm within -0.65mm..=0.65mm  (cut_vin dist(y_lo) 0.10mm; lid_y align 0.05mm; boss_ax_1 position 0.077mm (projected); pcb.mh1 pos 0.10mm; mh1 float 0.213mm; pattern rotation 0.048mm; thermal -0.008mm..=+0.010mm)  note board_pose_exact (pcb.connector(j_vin))
esc_box.vin.aligned_z            proved grade=assumed [authored]  offset_z.wc -0.37mm..=0.37mm  (cut_vin dist(lip) 0.15mm, pcb.thickness 0.16mm, boss_top 0.05mm; thermal -0.0038mm..=+0.0031mm)  note board_pose_exact (pcb.connector(j_vin))
esc_box.vin_access.reachable     proved grade=assumed [authored]  access box 12 x 10 x 8mm (widened by the offset bands) disjoint from base (exact) and the lid bracket (sampled: the lid has a cylindrical face)  note bracket_sampled, board_pose_exact (pcb.connector(j_vin))
esc_box.base_mass.light          proved grade=assumed [authored]  mass.wc 39.20g..=43.54g <= 45g  (volume 14739.87[mm^3]..=16005.13[mm^3] over primitive tolerances)
esc_box.q0_to_base               conductance                 0.0680[W/K]..=0.1190[W/K]  bound: .upper (fet_pad_0 states no overlap:)  nodes [pcb, base]  from pcb.q[0].thermal_pad to base.floor_out
                                                             conduct(pcb) 0.170..=0.313 W/K, fet_pad_0 0.145..=0.285 W/K, conduct(base) 0.514..=0.593 W/K in series
esc_box.mech_intent              exported                    mounts.boss_top.spacing_to_chassis.far_face 0.299mm..=0.501mm (read by cuprite from v0.5)
waivers: 2 of 2 (mat.al_6061_t6_plate .assumed, board_flat)
```

Derivation.
- Lid gap: nominal `20.0 - 6.0 - 1.6 = 12.4mm`; contributors `0.10 + 0.05 + 0.16 = 0.31mm`. CTE-sensitive: net aluminium `+14.0mm` (lid 20.0 up, boss 6.0 down), board `1.6mm` (`alpha_z`); `dT = -40K..=+50K`. Hot: aluminium `+15.75um..=+16.8um`, board `-5.6um..=-4.0um`; cold: aluminium `-13.44um..=-12.6um`, board `+3.2um..=+4.48um`; union `-10.24um..=+12.8um`. `wc.lo = 12.4 - 0.31 - 0.01024 = 12.07976mm`, printed `12.079mm`; with `+21.0mm`, `13.079mm`.
- Pedestal gap: `6.0 - 5.6 = 0.40mm +/- 0.10mm`, one material (not CTE-sensitive; `over` is written because the assembly declares `temp_op`, 4.5), evaluated over `temp_op` with the single-material term over the net 0.4mm (`-0.384um..=+0.480um`): `0.29962mm..=0.50048mm`, printed `0.299mm..=0.501mm`.
- Engagement with `m3x6`: `5.76 - 0.55 - 1.76 = 3.45mm` to `6.24 - 0.45 - 1.44 = 4.35mm`; `tap_depth = 7.0 - 0.4 = 6.6mm`; with `m3x8` (`7.71mm..=8.29mm`): `5.40mm..=6.40mm`.
- Cutout y: placement path `lid.cut_vin -> lid.y_lo -> lid_y -> base.y_lo -> base.boss_ax_1 -> pcb_base_1 -> pcb.mh1 -> pcb.connector(j_vin)`; float at `pcb_base_1` `f = (3.3 - 2.874) / 2 = 0.213mm` (hole `d.hi` 3.3mm, ISO 965 M3 6g major diameter minimum 2.874mm); the boss position half-zone `0.05mm`, read at the board hole one grip above the tapped hole, is scaled by the projection factor `1 + 2 * P / D = 1 + 2 * 1.76 / 6.6 = 1.5333` (grip `.hi` 1.76mm, `tap_depth.lo` 6.6mm; sections 4.4, 7.9): `0.07667mm`; the board states `pos +/- 0.1mm` on `mh1` (drill registration), a source here and part of `p`; pattern rotation (section 4.4) `2 * (f + p) * r / s = 2 * (0.213 + 0.07667 + 0.1) * 5 / 80.62 = 0.04833mm` (`r = 80 - 75 = 5mm` from the nearest fastener axes to the connector across y, `s = sqrt(70^2 + 40^2) = 80.62mm` the diagonal of the pattern); contributors `0.10 + 0.05 (lid_y align) + 0.07667 + 0.10 + 0.213 + 0.04833 = 0.58800mm`; thermal over net 20mm of aluminium and 20mm of board (`alpha_xy`): `-8.0um..=+10.0um`; `-0.59600mm..=0.59800mm`, printed `-0.60mm..=0.60mm`, inside the bezel bound `-0.65mm..=0.65mm`. The connector pose is untoleranced in the board file, so the row prints `board_pose_exact`. Cutout z: `0.15 + 0.16 + 0.05 = 0.36mm`; thermal over net 1.6mm aluminium and the 1.6mm board `-3.8um..=+3.04um`; printed `-0.37mm..=0.37mm`.
- Access: the box spans x `82mm..=94mm` from the connector face, y `22mm..=32mm`, z `3.6mm..=11.6mm` (centered on the pose), each side widened by the offset bands (`0.60mm`, `0.37mm`). In the bracket the box lies in the pocket void for x below 81.8mm and inside the 15.8mm hole through the wall (corner distance `sqrt(5.60^2 + 4.37^2) = 7.10mm < 7.9mm`); no base solid lies at x above 80mm in that y and z range. The lid's STEP body has a cylindrical face (`cut_vin`), so the bracket test is a sample (section 8.3): the row prints `bracket_sampled`, which grades it `estimated`, above the `assumed` its material row already sets.
- Mass: block `83.7..=84.3 x 53.7..=54.3 x 2.9..=3.1mm` (general tolerance m: +/- 0.3mm at 84 and 54; the 3.0mm thickness takes the floor relation); four bosses `d 5.9..=6.1mm`, height `5.95..=6.05mm`; six pedestals `d 6.35..=6.45mm`, height `5.55..=5.65mm`: volume `14739.87[mm^3]..=16005.13[mm^3]`, times `2.66..=2.72 g/cm^3`. The tapped holes are not in the declared solid, which keeps `mass.wc.hi` conservative.
- Conductance: `conduct(pcb) = k_z * A / L` with `L = pcb.thickness`: `10 * 30e-6 / 1.76e-3 = 0.1705` to `15 * 30e-6 / 1.44e-3 = 0.3125 W/K`; filler with `t = ped_gap.wc`: `1 / (0.50048e-3 / (3.0 * 30e-6) + 2 * 0.2e-4 / 30e-6) = 0.1450` to `1 / (0.29962e-3 / (3.5 * 30e-6) + 2 * 0.1e-4 / 30e-6) = 0.2841 W/K`; `conduct(base)` `150 * 30e-6 / 8.75e-3 = 0.5143` to `167 * 30e-6 / 8.45e-3 = 0.5929 W/K`; series `0.06800[W/K]..=0.11895[W/K]`. One column at 30mm^2 in both node parts, but `fet_pad_0` joins a board pad, whose outline the `esc_a@r1` block does not carry (`outline` is optional in `BoardMech@1`, section 5.3), to a 6.35mm round pedestal and states no `overlap:` (section 5.3), so the export is `bound: .upper` and no fluorite supply may read its `.lo`; `computed_from = [cuprite:esc_a@r1.board_mech]` (the path reads `k_z`). Contact area 30mm^2 does not exceed the pad face (30mm^2) or the pedestal face (`pi * 3.175^2 = 31.67[mm^2]` at `d.lo`).

Edits (each a conformance case):
- Omit `conduct(pcb, ..)` from `q0_to_base`: `H52012 heat_path_skips_board` ("first mate `fet_pad_0` stands on `pcb.q[0].thermal_pad.opposite`; add `conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2])` before it").
- `interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)])` alone in `gp_ped`: `H52005 contact_incomplete` on each of the six mates that read it.
- `contact: { ..gp_ped, area: 40[mm^2] }` on `fet_pad_0`: `H52015 contact_area_exceeds_face` (pad face 30mm^2).
- Drop `engagement_min` on `pcb_base_1`: `H52013 engagement_min_missing`.
- Drop `axis: base.boss_ax_1` on `pcb_base_1`: `H52002 stack_path_ambiguous` (four tapped datums perpendicular to `boss_top`).
- Drop `over boundary.temp_op` on `lid_gap` or on `ped_gap`: `H50701 fit_without_temperature` (the assembly declares `temp_op`, 4.5; `lid_gap` is also CTE-sensitive: aluminium and FR4).
- `require parts_clear: lid_gap >= pcb.height_max.mount_face at rss(3sigma);`: legal (a stack); `stat.lo = 12.4 - 0.1952 - 0.0102 = 12.194mm`, still refuted, posture `statistical(3sigma)`. Written as a `clearance(..)` check with `at rss(3sigma)`: `R25407 rss_on_hard_limit`.
- `tolerancing: .iso_gps(.independency)` on `base` and a `clearance(base.boss_top, pcb.far_face)` check, with no `flatness:` on `boss_top`: `H50202 form_unbounded_independency`.
- Remove the lid's `bounding` solid: `esc_box.vin_access.reachable unproved: no_bracket`.
- Drop `hole: pcb.mh1` on `pcb_base_1`: `H52016 fastened_hole_missing` on `vin.aligned_y` (the cutout reads y across the mate).
- Delete the `assume(board_flat, ..)` line: `pad_fits` refuted, `wc -0.411mm..=1.211mm`, and `vin.aligned_z` refuted, `offset_z.wc -1.08mm..=1.08mm`, and `tall.parts_clear` stays refuted with `wc.lo 11.369mm` (12.079mm less the 0.71mm bow, since `lid_gap` ends on `pcb.mount_face`) (the board's `bow_twist` 0.71mm enters every stack that ends on the board along its normal, both ways); `waivers: 1 of 2` is then a kernel budget note.
- Drop `align:` on `lid_y`: `H52001 mate_paths_missing` naming `align:` (both sides are `-y`).
- Restore the r1 bezel bound `within -0.5mm..=0.5mm` on `aligned_y`: `H52201 cutout_misaligned`, `offset_y.wc -0.60mm..=0.60mm`, sensitivities `mh1 float 0.213mm`, `cut_vin dist(y_lo) 0.100mm`, `pcb.mh1 pos 0.100mm`, `boss_ax_1 position 0.077mm`, `lid_y align 0.050mm`, `pattern rotation 0.048mm`: the largest are the board's hole size and drill registration, which the board file ships.
- Add `check mount: fixed_fastener(hole: pcb.mh1, tapped: base.boss_ax_1, fastener: fast.iso4762.m3x6) { require fits: slack >= 0mm; }`: `esc_box.mount.fits refuted`, `slack -0.234mm` (`H - F = 3.100 - 2.980 = 0.120mm`; `t_h = 2 * 0.1 = 0.200mm`, the board's drill registration; `t_p * (1 + 2 * P / D) = 0.1 * 1.5333 = 0.1533mm`; section 7.9). The r1 holes do not let every lot assemble, and the float term of `vin.aligned_y` bounds only the lots that do (section 3.2); the two rows trade against each other. With `d: 3.5mm +/- 0.1mm` on the four board holes `mount.fits` is proved (`slack 0.066mm`) and `vin.aligned_y` is `H52201 cutout_misaligned` (`offset_y.wc -0.77mm..=0.77mm`: `mh1 float 0.363mm`, `pattern rotation 0.067mm`). With `pos: .. +/- 0.05mm` and `d: 3.35mm +/- 0.05mm` (the board owner's edit) `mount.fits` is proved (`slack 0.066mm`: `H - F = 0.320mm`, `t_h = 0.100mm`) and `vin.aligned_y` keeps `-0.60mm..=0.60mm` (`pcb.mh1 pos 0.05mm`, `mh1 float 0.263mm`, `pattern rotation 0.048mm`). 15.5 and 15.5a keep the r1 board and do not write the check, so their reports say nothing about whether the pattern assembles (section 16.2).
- Move `mh4` to `pos: [75.6mm, 45mm]` in the board block: `H52017 fastened_hole_off_axis` on `pcb_base_4` (0.6mm at nominal).
- `contact: { ..gp_ped, overlap: 25[mm^2]..=27[mm^2] source ".." }` on `fet_pad_0`: `H52015 contact_area_exceeds_face` (contact `area` 30mm^2 above the stated overlap 25mm^2).
- Commit `dwg/DWG-4471-203.pdf` whose notes print `B:sha256:0000000000000000000000000000000000000000000000000000000000000000`, write `lid` with `drawing: "dwg/DWG-4471-203.pdf" rev "B" cites "sha256:0000000000000000000000000000000000000000000000000000000000000000"` and run `lithos check --release`: `H52502 characteristics_stale` naming `lid` (the list hash is not `sha256:0000000000000000000000000000000000000000000000000000000000000000`); with the file not committed: `H52501 characteristics_uncited` (note `document file absent`); `base` with no `drawing:`, and `esc_box` (its `fasteners`, `align` and `pressure` rows) with no assembly `drawing:` entry: `H52501 characteristics_uncited` naming each.

### 15.5a Example (e'): the heatsink-wall variant esc_sink

The same board `esc_a@r1` (its `mech { }` block as in 15.5), on the same four bosses, under the same lid, with the same fastened and lid mates; the six pedestals are gone. The FET heat leaves through the board's via arrays into one gap pad sheet `pad` (the higher-conductivity grade of 15.1, `gap pad datasheet r2`) and a heatsink `sink` set into a window of the base floor: its flange rests on the inner floor (the wall contact), its core rises to the pad, and its fin envelope passes down through the window into outside air. A thermal `standoff` under the board joins the board to the floor through a gap pad interface. The assembly carries a `require part_temp` row for the pad, proved by fluorite, and keeps its authored `boundary.temp_op` (CANON K45 admits both). hematite has no inheritance: the full assembly is written; every line not named above is the 15.5 line verbatim.

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;
use std.fasteners as fast;
use cuprite:esc_a@r1.board_mech as pcb;

policy { waivers: 3 }

assembly esc_sink {
    boundary {
        temp_op: -20degC..=70degC source "enclosure ICD r1 (authored; CANON K45 admits it beside the part_temp row)",
        temp_ref: 20degC source "ISO 1",
    }
    frame base;
    frame lid_f;                                    // placed by the lid's mates
    assume(board_flat, board: pcb, because: "four M3 screws and the pad preload flatten the board; flatness confirmed at first article", expires: "2027-06-30");

    material al: Alloy from mat.al_6061_t6_plate { condition: .t6, product_form: .plate, thickness: 3mm..=25.4mm,
        valid: { temp: -50degC..=100degC },
        cte: 22.5[ppm/K]..=24.0[ppm/K] source "shop row r2 (assumed)",
        conductivity: 150[W/(m*K)]..=167[W/(m*K)] source "shop row r2 (assumed)",
        density: 2.66[g/cm^3]..=2.72[g/cm^3] source "shop row r2 (assumed)" }
    material gp: Elastomer from mat.gap_pad_r2 { condition: .as_supplied, product_form: .sheet, thickness: 0.5mm..=1.0mm,
        valid: { temp: -40degC..=120degC },
        conductivity: 5.0[W/(m*K)]..=6.0[W/(m*K)] source "gap pad datasheet r2" }

    part base: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum floor: Plane in frame.base { pos: z = 0mm, normal: z }                  // inner floor
        datum floor_out: Plane { parallel: floor, dist(floor): -3.0mm +/- 0.1mm, normal: -z }     // outer face
        datum boss_top: Plane { parallel: floor, dist(floor): +6.0mm +/- 0.05mm ~ norm(3sigma) }
        datum x_lo: Plane { perpendicular: floor, pos: x = 0mm, normal: -x }
        datum y_lo: Plane { perpendicular: floor, pos: y = 0mm, normal: -y }
        datum boss_ax_1: Axis { perpendicular: floor, pos: x = 7mm basic, pos: y = 7mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_2: Axis { perpendicular: floor, pos: x = 77mm basic, pos: y = 7mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_3: Axis { perpendicular: floor, pos: x = 7mm basic, pos: y = 47mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        datum boss_ax_4: Axis { perpendicular: floor, pos: x = 77mm basic, pos: y = 47mm basic, position: 0.1mm rfs in base.drf,
                                tapped: m3, drill_depth: 7.0mm, tap_chamfer: 0.4mm, made_by: .tap }
        body: block(on: floor_out, size: [84mm, 54mm, 3.0mm], from: [x_lo, y_lo])          // 3.0mm spans floor_out..floor: takes +/- 0.1mm
            - block(between: [floor_out, floor], size: [28.6mm, 28.6mm], from: [x_lo, y_lo], offset: [17.7mm, 12.7mm])   // window for the sink
            + cylinder(axis: boss_ax_1, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_2, between: [floor, boss_top], d: 6mm)
            + cylinder(axis: boss_ax_3, between: [floor, boss_top], d: 6mm) + cylinder(axis: boss_ax_4, between: [floor, boss_top], d: 6mm)
            on skeleton;
    }
    frame base.drf from datums(base.floor, base.x_lo, base.y_lo);

    part lid: Solid {
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum lip: Plane in frame.lid_f { pos_window: z = -1mm..=1mm, normal: -z }
        datum inner: Plane { parallel: lip, dist(lip): +20.0mm +/- 0.1mm ~ norm(3sigma) }      // first attempt
        datum x_lo: Plane { perpendicular: lip, pos_window: x = -1mm..=1mm, normal: -x }
        datum y_lo: Plane { perpendicular: lip, pos_window: y = -1mm..=1mm, normal: -y }
        datum cut_vin: Axis { perpendicular: x_lo, dist(y_lo): +27.0mm +/- 0.10mm, dist(lip): +7.6mm +/- 0.15mm, d: 16mm +/- 0.2mm }
        body: feldspar.cad.step("cad/lid.step", units: .mm, shape_tol: 0.01mm)
            bounding block(on: lip, size: [84.4mm, 54.4mm, 22.2mm], from: [x_lo, y_lo], offset: [-0.2mm, -0.2mm])
                   - block(on: lip, size: [79.6mm, 49.6mm, 19.8mm], from: [x_lo, y_lo], offset: [2.2mm, 2.2mm])
                   - cylinder(axis: cut_vin, from: x_lo, span: 81.0mm..=86.0mm, d: 15.8mm)
            on skeleton;
    }
    part sink: Solid {                              // heatsink: flange on the inner floor, core up to the pad, fin envelope down through the window
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
        datum seat: Plane in frame.base { normal: -z }                                      // flange underside, on base.floor
        datum flange_top: Plane { parallel: seat, dist(seat): +2.0mm +/- 0.1mm }
        datum base: Plane { parallel: seat, dist(seat): +5.6mm +/- 0.05mm ~ norm(3sigma) }  // core top, under the pad
        datum fin_tip: Plane { parallel: seat, dist(seat): -25.0mm +/- 0.3mm, normal: -z }
        datum x_lo: Plane { perpendicular: seat, pos: x = 7mm, normal: -x }
        datum y_lo: Plane { perpendicular: seat, pos: y = 10.5mm, normal: -y }
        body: block(on: seat, size: [50mm, 32mm, 2.0mm], from: [x_lo, y_lo])                // flange; 2.0mm takes flange_top; 32mm clears boss 3
            + block(between: [fin_tip, base], size: [28mm, 28mm], from: [x_lo, y_lo], offset: [11mm, 2.5mm])   // core and fin envelope
            on skeleton;
    }
    part pad: Solid {                               // one gap pad sheet; the six FET footprints bear on it
        material: gp, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.die_cut),
        datum bottom: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bottom, dist(bottom): +0.6mm +/- 0.05mm }               // free thickness; compressed to sink_gap
        datum x_lo: Plane { perpendicular: bottom, pos: x = 18mm, normal: -x }
        datum y_lo: Plane { perpendicular: bottom, pos: y = 13mm, normal: -y }
        body: plate(on: bottom, size: [28mm, 28mm], t: 0.6mm, from: [x_lo, y_lo]) on skeleton;
    }
    part standoff: Solid {                          // thermal standoff under the board, clear of the flange and the bosses
        material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_lathe),
        datum bottom: Plane in frame.base { normal: -z }
        datum top: Plane { parallel: bottom, dist(bottom): +5.6mm +/- 0.05mm ~ norm(3sigma) }
        datum ax: Axis { perpendicular: bottom, pos: x = 68.5mm, pos: y = 27mm }
        body: cylinder(axis: ax, between: [bottom, top], d: 21mm) on skeleton;
    }

    mate pcb_base_1: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_1, hole: pcb.mh1, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_2: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_2, hole: pcb.mh2, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_3: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_3, hole: pcb.mh3, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate pcb_base_4: Fastened { a: pcb.far_face, b: base.boss_top, axis: base.boss_ax_4, hole: pcb.mh4, fasteners: [fast.iso4762.m3x6, fast.iso7089.m3],
        paths: [stack, load], engagement_min: 1.5 * 3mm source "shop standard r3" }
    mate lid_base: Fixed { a: lid.lip, b: base.floor, paths: [stack] }
    mate lid_x: Fixed { a: lid.x_lo, b: base.x_lo, paths: [stack], align: 0mm +/- 0.05mm source "assembly instruction r1: lid edges set flush on two stops" }
    mate lid_y: Fixed { a: lid.y_lo, b: base.y_lo, paths: [stack], align: 0mm +/- 0.05mm source "assembly instruction r1: lid edges set flush on two stops" }
    contact gp_face = { area: 30[mm^2], overlap: 30[mm^2]..=30[mm^2] source "layout r1 and esc_sink skeleton: each FET footprint (6mm x 5mm about its pose) lies 1.0mm or more inside the 28mm pad sheet and the sink core at nominal and 0.1mm or more inside at every placement limit",
                        pressure: 0.1MPa..=0.3MPa source "gap pad datasheet r2, deflection curve",
                        interface: .face(r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad datasheet r2";   // one face of the pad part (5.3); twelve mates read it
    contact clamp = { roughness: Ra(0.8um), pressure: 1MPa..=3MPa source "clamp calc r1",
                      interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1 (illustrative)";   // no area: each mate adds its own
    mate fet_pad_0: Fixed { a: pcb.q[0].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate fet_pad_1: Fixed { a: pcb.q[1].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate fet_pad_2: Fixed { a: pcb.q[2].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate fet_pad_3: Fixed { a: pcb.q[3].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate fet_pad_4: Fixed { a: pcb.q[4].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate fet_pad_5: Fixed { a: pcb.q[5].thermal_pad.opposite, b: pad.top, paths: [heat], contact: gp_face }
    mate pad_sink_0: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[0]
    mate pad_sink_1: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[1]
    mate pad_sink_2: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[2]
    mate pad_sink_3: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[3]
    mate pad_sink_4: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[4]
    mate pad_sink_5: Fixed { a: pad.bottom, b: sink.base, paths: [heat], contact: gp_face }   // the column under q[5]
    mate sink_floor: Fixed { a: sink.seat, b: base.floor, paths: [stack, heat],               // flange ring around the window
        contact: { ..clamp, area: 700[mm^2] } }
    mate so_base: Fixed { a: standoff.bottom, b: base.floor, paths: [stack, heat],
        contact: { ..clamp, area: 300[mm^2] } }
    mate pcb_so: Fixed { a: pcb.far_face, b: standoff.top, paths: [heat],
        contact: { area: 300[mm^2], overlap: 300[mm^2]..=300[mm^2] source "layout r1: the board covers the 20.8mm standoff face, no hole or cutout inside it", roughness: Ra(1.6um), pressure: 0.1MPa..=0.3MPa source "gap pad ds r2, deflection curve",
                   interface: .filler(k: 3.0[W/(m*K)]..=3.5[W/(m*K)], t: so_gap.wc, r_contact: 0.1e-4[m^2*K/W]..=0.2e-4[m^2*K/W]) } source "gap pad ds r2" }

    stack lid_gap = gap(pcb.mount_face, lid.inner) along z in frame.base through [pcb_base_1, lid_base] over boundary.temp_op;
    stack sink_gap = gap(sink.base, pcb.far_face) along z in frame.base through [sink_floor, pcb_base_1]
        over { base: -20degC..=70degC, sink: -20degC..=120degC };      // sink_floor carries heat: per-part bands (sink up to the pad limit)
    stack so_gap = gap(standoff.top, pcb.far_face) along z in frame.base through [so_base, pcb_base_1]
        over { base: -20degC..=70degC, standoff: -20degC..=85degC };   // so_base carries heat; the standoff reads the board (mcu limit)
    heat_path q0_to_sink = pcb.q[0].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_0
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_0;             // ends at sink.base
    heat_path q1_to_sink = pcb.q[1].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_1
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_1;
    heat_path q2_to_sink = pcb.q[2].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_2
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_2;
    heat_path q3_to_sink = pcb.q[3].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_3
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_3;
    heat_path q4_to_sink = pcb.q[4].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_4
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_4;
    heat_path q5_to_sink = pcb.q[5].thermal_pad -> conduct(pcb, len: pcb.thickness, area: 30[mm^2], source_area: 30[mm^2]) -> fet_pad_5
        -> conduct(pad, len: sink_gap.wc, area: 30[mm^2], source_area: 30[mm^2]) -> pad_sink_5;
    heat_path sink_to_wall = sink.flange_top -> conduct(sink, len: 1.9mm..=2.1mm, area: 700[mm^2], source_area: 700[mm^2]) -> sink_floor;   // the flange column over the contact ring; ends at base.floor
    heat_path pcb_to_wall = pcb_so -> conduct(standoff, len: 5.55mm..=5.65mm, area: 300[mm^2], source_area: 300[mm^2]) -> so_base;
    check tall: stack(lid_gap) { require parts_clear: lid_gap.wc.lo >= pcb.height_max.mount_face; }
    check pad_gap: stack(sink_gap) { require pad_fits: sink_gap.wc within 0.25mm..=0.55mm; }
    check vin: cutout(lid.cut_vin, pcb.connector(j_vin)) {
        require aligned_y: offset_y.wc within -0.65mm..=0.65mm over boundary.temp_op;    // bezel bound: the 16mm cut leaves 3mm around the 10mm-wide access box
        require aligned_z: offset_z.wc within -0.5mm..=0.5mm over boundary.temp_op;
    }
    check vin_access: access(pcb.connector(j_vin)) { require reachable: clear; }
    check base_mass: mass(base) { require light: mass.wc.hi <= 45g; }

    require part_temp pad: -40degC..=120degC source "gap pad datasheet r2" proved_by fluorite:esc_cooling at assumed;

    carry conductances: Conductances role value { q0_to_sink: q0_to_sink.conductance(), q1_to_sink: q1_to_sink.conductance(),
        q2_to_sink: q2_to_sink.conductance(), q3_to_sink: q3_to_sink.conductance(), q4_to_sink: q4_to_sink.conductance(),
        q5_to_sink: q5_to_sink.conductance(), sink_to_wall: sink_to_wall.conductance(), pcb_to_wall: pcb_to_wall.conductance() }
    carry mech_intent: MechIntent role value {
        outline: box(0mm..=84mm, 0mm..=54mm, -25.3mm..=22mm) in frame.base,
        height_zones: [zone { region: box(2mm..=82mm, 2mm..=52mm, 7.6mm..=20mm) in frame.base, max: lid_gap.wc.lo, from: .mount_face }],
        pd: 2, ip: .ip40, altitude: 0m..=2000m,
        mounts: { boss_top: { conductive: true source "bare machined 6061, no finish", board_loads: 0N..=20N source "M3 clamp calc r1",
                              spacing_to_chassis: { far_face: sink_gap.wc } } },
    } source "enclosure ICD r1";
}
```
The expected report lists the `q0` rows; `q1` .. `q5` print the same values.

Expected first run:
```
esc_sink.body.base                bound                       by construction (exact fragment)
esc_sink.body.sink                bound                       by construction (exact fragment)
esc_sink.body.pad                 bound                       by construction (exact fragment)
esc_sink.body.standoff            bound                       by construction (exact fragment)
esc_sink.body.lid                 bound                       datums bound 5/5, unbound body faces: 9 (unnamed, fine); bracket holds (0 probe points outside)
esc_sink.pcb_base_1.engagement    H52007 engagement_short     wc 3.45mm..=4.35mm < 4.5mm (engagement_min 1.5 * 3mm, shop standard r3)
  fix: select screw = fast.iso4762 where d == 3mm and engagement(this).wc.lo >= 4.5mm and engagement(this).wc.hi <= 6.6mm explain;
       -> m3x8 (engages 5.40mm..=6.40mm; tap_depth 6.6mm)
  (pcb_base_2 .. pcb_base_4: the same)
esc_sink.tall.parts_clear         refuted                     wc.lo 12.079mm < 12.5mm (c_bus)   witness: lid.inner, base.boss_top, pcb.thickness at adverse limits, -20degC
  path pcb_base_1, lid_base   sens pcb.thickness 0.160mm, lid.inner 0.100mm, base.boss_top 0.050mm   thermal -0.0103mm..=+0.0128mm
  fix: lid.inner dist(lip) +20.0mm -> +21.0mm  (wc.lo 13.079mm)
esc_sink.pad_gap.pad_fits         proved grade=assumed [authored]  wc 0.280mm..=0.513mm within 0.25mm..=0.55mm  (over { base: -20degC..=70degC, sink: -20degC..=120degC })
esc_sink.vin.aligned_y            proved grade=assumed [authored]  offset_y.wc -0.60mm..=0.60mm within -0.65mm..=0.65mm  (cut_vin dist(y_lo) 0.10mm; lid_y align 0.05mm; boss_ax_1 position 0.077mm (projected); pcb.mh1 pos 0.10mm; mh1 float 0.213mm; pattern rotation 0.048mm; thermal -0.008mm..=+0.010mm)  note board_pose_exact (pcb.connector(j_vin))
esc_sink.vin.aligned_z            proved grade=assumed [authored]  offset_z.wc -0.37mm..=0.37mm  (cut_vin dist(lip) 0.15mm, pcb.thickness 0.16mm, boss_top 0.05mm; thermal -0.0038mm..=+0.0031mm)  note board_pose_exact (pcb.connector(j_vin))
esc_sink.vin_access.reachable     proved grade=assumed [authored]  access box 12 x 10 x 8mm (widened by the offset bands) disjoint from base, sink, pad, standoff (exact) and the lid bracket (sampled: the lid has a cylindrical face)  note bracket_sampled, placed_by_declaration (sink, pad, standoff), board_pose_exact (pcb.connector(j_vin))
esc_sink.base_mass.light          proved grade=assumed [authored]  mass.wc 30.00g..=33.73g <= 45g  (volume 11279.91[mm^3]..=12397.12[mm^3] over primitive tolerances)
esc_sink.q0_to_sink               conductance                 0.0941[W/K]..=0.1843[W/K]  bound: .lower (one column 30[mm^2])  note placed_by_declaration (pad, sink), closure_interferes -0.20mm (pad_sink_0)  nodes [pcb, pad]  from pcb.q[0].thermal_pad to sink.base
                                                              conduct(pcb) 0.170..=0.313 W/K, fet_pad_0 1.500..=3.000 W/K, conduct(pad) 0.292..=0.642 W/K, pad_sink_0 1.500..=3.000 W/K in series
esc_sink.sink_to_wall             conductance                 2.0153[W/K]..=3.9317[W/K]  bound: .lower (one column 700[mm^2])  note placed_by_declaration (sink)  nodes [sink]  from sink.flange_top to base.floor
                                                              conduct(sink) 50.00..=61.53 W/K, sink_floor 2.100..=4.200 W/K in series
esc_sink.pcb_to_wall              conductance                 0.5155[W/K]..=0.9952[W/K]  bound: .lower (one column 300[mm^2])  note placed_by_declaration (standoff)  nodes [standoff]  from pcb.far_face to base.floor
                                                              pcb_so 1.422..=2.954 W/K, conduct(standoff) 7.964..=9.028 W/K, so_base 0.900..=1.800 W/K in series
esc_sink.conductances             exported                    q0_to_sink .. q5_to_sink 0.0941[W/K]..=0.1843[W/K] each, sink_to_wall 2.0153[W/K]..=3.9317[W/K], pcb_to_wall 0.5155[W/K]..=0.9952[W/K], each bound: .lower
esc_sink.mech_intent              exported                    mounts.boss_top.spacing_to_chassis.far_face 0.280mm..=0.513mm (read by cuprite from v0.5)
waivers: 3 of 3 (mat.al_6061_t6_plate .assumed, mat.gap_pad_r2 .assumed, board_flat)
```

Derivation.
- Unchanged rows. `tall`, `vin.aligned_y`, `vin.aligned_z` and the engagement rows cross only the board, bosses, lid and the fastened and lid mates, none of which a heat path lists, so their derivations are those of 15.5 and their values are the 15.5 values. `vin_access`: the box spans x `82mm..=94mm`, widened in y and z as in 15.5; `sink`, `pad` and `standoff` are placed in x and y by their own declared `pos` (no mate places them in-plane), so the row prints `placed_by_declaration` (section 3.2); the nearest new solid is the standoff, whose surface reaches x `68.8 + 10.6 = 79.4mm` (`pos: x = 68.5mm` takes the general tolerance +/- 0.3mm), so the box stays disjoint from every part. The conductance rows read the declared in-plane placement too (their overlaps are computed from it) and print the same note; their column rule (section 5.3): `sink_to_wall` has one computed mate; `pcb_to_wall` is located by `pcb_so` and `so_base` passes case (a) (the 339.79mm^2 standoff face lies inside the floor); `q<k>_to_sink` is located by `fet_pad_<k>` and `pad_sink_<k>` passes case (c) (its `overlap:` source locates each FET footprint).
- Pad gap. `sink_gap` crosses `sink_floor`, which `sink_to_wall` lists, so it carries a per-part map (section 4.5): the base at `temp_op`, the sink up to the pad limit 120degC (it lies on the heat path below the pad). Nominal `6.0 - 5.6 = 0.40mm`, contributors `base.boss_top 0.05mm + sink.base 0.05mm = 0.10mm`. One material row, CTE one shared source, temperatures separate: thermal term `alpha * (6.0mm * dT_base - 5.6mm * dT_sink)` with `alpha 22.5..=24.0 ppm/degC`, `dT_base -40..=+50 K`, `dT_sink -40..=+100 K`: lowest `24.0e-6 * (6.0 * -40 - 5.6 * 100) mm = -19.200um`, highest `24.0e-6 * (6.0 * 50 + 5.6 * 40) mm = +12.576um`. `wc = 0.28080mm..=0.512576mm`, printed `0.280mm..=0.513mm`. `so_gap` (the standoff interface) is the same form with the standoff up to 85degC (`dT -40..=+65 K`, the board limit it touches): `0.285504mm..=0.512576mm`.
- Mass. Block `83.7..=84.3 x 53.7..=54.3 x 2.9..=3.1mm` less the window `28.4..=28.8mm` square through the same thickness (general tolerance m: +/- 0.2mm in 6..=30mm), plus four bosses `d 5.9..=6.1mm`, height `5.95..=6.05mm`: `(83.7 * 53.7 - 28.8^2) * 2.9 + 4 * pi / 4 * 5.9^2 * 5.95 = 11279.91[mm^3]` to `(84.3 * 54.3 - 28.4^2) * 3.1 + 4 * pi / 4 * 6.1^2 * 6.05 = 12397.12[mm^3]`, times `2.66..=2.72 g/cm^3`: `30.0045g..=33.7202g`.
- `q<k>_to_sink` (one FET column, area 30mm^2 throughout). `conduct(pcb)` as in 15.5: `10 * 30e-6 / 1.76e-3 = 0.17045` to `15 * 30e-6 / 1.44e-3 = 0.31250 W/K`. Each pad face is `.face(r_contact: ..)` (5.3), term `A / r_contact`: `30e-6 / 0.2e-4 = 1.500` to `30e-6 / 0.1e-4 = 3.000 W/K`. `conduct(pad)` with `len = sink_gap.wc` and the pad row `gp` (k 5.0..=6.0): `5.0 * 30e-6 / 0.512576e-3 = 0.29264` to `6.0 * 30e-6 / 0.28080e-3 = 0.64103 W/K`. Series: `1 / (5.86667 + 0.66667 + 3.41717 + 0.66667) = 0.094187` to `1 / (3.20000 + 0.33333 + 1.56000 + 0.33333) = 0.184275 W/K`, printed `0.0941[W/K]..=0.1843[W/K]`. The pad with its two faces is the 15.5 filler term `1 / (t / (k * A) + 2 * r_contact / A)` over the new gap. One column at 30mm^2 in both node parts: `bound: .lower`; `computed_from = [cuprite:esc_a@r1.board_mech]`.
- Column (section 5.3). `fet_pad_<k>` is the first mate of the path with an overlap (stated), so it locates the column at the FET footprint; `pad_sink_<k>` is a later mate with a stated `overlap:`, which therefore bounds the part of the pad-to-core intersection that column crosses. The arithmetic behind its source: the pad sheet and the core both span x `18mm..=46mm` and y `13mm..=41mm` in `frame.base`; the FET poses sit at x 22mm, 32mm, 42mm and y 17mm, 37mm (the board poses plus the 2mm offset of hole `mh1` from `boss_ax_1`), 4mm from the nearest edges, so a 6mm x 5mm footprint leaves 1.0mm in x and 1.5mm in y at nominal. At the limits the board moves at most `0.213 + 0.1 + 0.0767 + 0.0967 = 0.486mm` in x (float, registration, projected boss zone, pattern rotation at the 10mm lever) and `0.213 + 0.1 + 0.0767 + 0.3383 = 0.728mm` in y (the 35mm lever of `q[2]` and `q[5]`), and an edge of the sheet or the core at most 0.4mm (its `pos` and its size, +/- 0.2mm each under the general tolerance): `1.0 - 0.486 - 0.4 = 0.114mm` and `1.5 - 0.728 - 0.4 = 0.372mm` remain. `pad.bottom` sits 0.20mm below `sink.base` at nominal (`pad.top` is placed on the board's far face at 6.0mm by `fet_pad_0`, the sheet is 0.6mm thick, the core top is at 5.6mm): the closure `pad_sink_<k>` prints `closure_interferes -0.20mm` (section 5.1); the compression is what `sink_gap` models.
- Why six paths. A heat path is one series chain (section 5.7, H-D41); the six FET columns are parallel chains that meet only in the sink, so each is its own entry and fluorite joins them. Their sum, the conductance from the six thermal pads at one temperature to `sink.base`, is `6 * 0.094187 = 0.5651` to `6 * 0.184275 = 1.1057 W/K`. Writing the six footprints as one 180mm^2 column is refused (Edits, below).
- Why the 15.1 pad grade. The via arrays bound what any pad can do: six columns of `conduct(pcb)` alone are `6 * 0.17045 = 1.0227` to `6 * 0.31250 = 1.8750 W/K`. With the 15.5 grade (`gap pad ds r2`, k 3.0..=3.5) `conduct(pad)` is `0.17558..=0.37393 W/K`, each path `0.077548..=0.152883 W/K` (printed `0.0775[W/K]..=0.1529[W/K]`) and the six-sum `0.4652..=0.9173 W/K`: at fluorite 8.2's 15 W of FET heat the tabs then sit `15 / 0.4652 = 32.24 K` above the heatsink node, against `15 / 0.5651 = 26.54 K` with the 15.1 grade. In the sealed, fan-less box of fluorite 8.2 (the negative listing) neither grade carries 15 W: 8.2 refutes the tab rows in both cases (116.5degC with this pad, 122.2degC with the 15.5 grade, against their 100degC row) and proves them at 9 W (fluorite 8.2, Edits). The better pad buys 5.7 K; the via arrays set the rest. In the file fluorite ships, 8.2b (the same system `esc_cooling` with a fan through the fins, the prover of the `part_temp pad` row below), this pad proves the tab rows at 97.4degC and the 15.5 grade refutes them at 103.1degC (fluorite 8.2b, Edits): with the fan on, the pad grade decides.
- `sink_to_wall` (the flange column over the 700mm^2 contact ring). `conduct(sink)`: `150 * 700e-6 / 2.1e-3 = 50.000` to `167 * 700e-6 / 1.9e-3 = 61.526 W/K`; `sink_floor`: `3000 * 700e-6 = 2.100` to `6000 * 700e-6 = 4.200 W/K`; series `2.01536` to `3.93161 W/K`, printed `2.0153[W/K]..=3.9317[W/K]`. The ring is the flange underside outside the window: at its low limits `49.7 * 31.7 - 28.8^2 = 746.05[mm^2]`, so 700mm^2 is a lower bound of the contact; the seat face (flange underside outside the core, `49.7 * 31.7 - 28.2^2 = 780.25[mm^2]`) bounds the contact area. The flange's `y_hi` reaches at most `10.7 + 32.3 = 43.0mm`, 0.9mm clear of boss 3 at its limits (`47 - 3.05 - 0.05 = 43.9mm`: `d` 6.1mm, position half-zone 0.05mm); v0 has no part-to-part `disjoint` (section 16.2), so this clearance is the author's arithmetic, and a 33mm flange (`y_hi` 44.0mm) interferes by 0.1mm. `computed_from = []`.
- `pcb_to_wall` (one column of 300mm^2). `pcb_so` filler with `t = so_gap.wc`: `1 / (0.512576e-3 / (3.0 * 300e-6) + 2 * 0.2e-4 / 300e-6) = 1.42275` to `1 / (0.285504e-3 / (3.5 * 300e-6) + 2 * 0.1e-4 / 300e-6) = 2.95355 W/K`; `conduct(standoff)`: `150 * 300e-6 / 5.65e-3 = 7.9646` to `167 * 300e-6 / 5.55e-3 = 9.0270 W/K`; `so_base`: `0.900` to `1.800 W/K`; series `0.51559` to `0.99511 W/K`, printed `0.5155[W/K]..=0.9952[W/K]`. The standoff faces are `pi / 4 * 20.8^2 = 339.79[mm^2]` at `d.lo`. The board conducts to the standoff from the region over it only; in-plane spreading through board copper is not modelled (section 16.2), and leaving the four bosses out of the path only removes parallel conductance, so the band stays a lower bound.
- Materials. `gp` is the pad's `Material@1` row (kind `Elastomer`, section 12.1: read by stacks and heat paths only), read once: two `.assumed` rows, two waivers. The standoff interface `pcb_so` is a separate pad of the 15.5 grade (`.filler`, k 3.0..=3.5, `gap pad ds r2`); its band above is that grade's. The pad is cut by the example process package's `die_cut` row (stock `.sheet`).

Edits (each a conformance case):
- `stack sink_gap = .. through [sink_floor, pcb_base_1] over boundary.temp_op;`: `H50702 isothermal_over_heat_path` ("`sink_gap` crosses `sink_floor`, which heat path `sink_to_wall` lists, under one band").
- Omit `conduct(pcb, ..)` from `q0_to_sink`: `H52012 heat_path_skips_board` (first mate `fet_pad_0` stands on `pcb.q[0].thermal_pad.opposite`).
- `conduct(pad, len: sink_gap.wc, area: 180[mm^2], source_area: 180[mm^2])` in `q0_to_sink` (the six footprints as one column): `H52011 conduct_footprint_exceeds_contact` (`source_area` 180mm^2 above the contact `area` 30mm^2 of `fet_pad_0`).
- Contact `area: 900[mm^2]` on `sink_floor`: `H52015 contact_area_exceeds_face` (`sink.seat` face 780.25mm^2).
- Write the contact of `pad_sink_0` in full with no `overlap:` (`contact: { area: 30[mm^2], pressure: .., interface: .face(..) } source ".."`; a spread cannot drop a field): `esc_sink.q0_to_sink` exports `bound: .upper` with the note `column_not_shown pad_sink_0`, its band unchanged (both faces are exact-fragment faces, so their intersection is computed, but `pad.bottom` does not lie wholly inside `sink.base` at the limits and the locating region of `fet_pad_0` was stated, not computed: cases (a) and (b) of section 5.3 fail and no `overlap:` is left for (c)); `q1_to_sink` .. `q5_to_sink` keep `bound: .lower`.

`esc_sink` is the enclosure fluorite 8.2 and lithos 13.9 read; `esc_box` (15.5) is the pedestal variant, used by no fluorite system.

### 15.6 Example (f): rotor dynamics (the subject cuprite composes)

```hematite
use shop.example.materials as mat assumed;
use shop.example.process as acme;
use std.tol.iso;

policy { waivers: 1 }

assembly arm {
    boundary { temp_op: -20degC..=85degC source "ICD r1", }
    frame base;
    material steel_rotor: Alloy from mat.steel_4140_qt_bar { condition: .qt, product_form: .bar, thickness: 0mm..=50mm,
        valid: { temp: -60degC..=200degC },
        density: 7.80[g/cm^3]..=7.86[g/cm^3] source "shop row 4140-qt r1 (assumed)" }
    part wheel: Solid {
        material: steel_rotor, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_lathe),
        datum hub_face: Plane in frame.base { pos: z = 0mm, normal: z }
        datum spin: Axis { perpendicular: hub_face, pos: x = 0mm, pos: y = 0mm, d: 40mm +/- 0.02mm }
        body: feldspar.cad.step("cad/rotor.step", units: .mm, shape_tol: 0.01mm) on skeleton;
    }
    carry wheel_mass: MassProps role value = derived feldspar.mech.mass_props(wheel.body, material: steel_rotor);
    dynamics rotor side plant {
        interface O = [theta, omega, torque];
        inertia: wheel_mass.inertia_zz;
        friction: viscous(b: 2.0e-6[N*m*s/rad]..=4.0e-6[N*m*s/rad]) source "bearing ds r3" + coulomb(tc: 0.5[mN*m]..=1.5[mN*m]) source "bearing ds r3";
        unmodelled rotor_eps {
            cogging: add_out on torque = band(+-0.02[N*m]) source("magnet vendor memo") retire: identify(spin_down),
            lash: dyn on theta = band(+-0.2deg) source("coupling ds") retire: bench(dyno_article)
        }
        valid: { omega: 0rpm..=6000rpm, temp: boundary.temp_op };
    }
}
```
Expected: `hematite:arm.rotor.dynamics#fit=0` published (`Dynamics@1`, `computed_from = [hematite:arm.wheel_mass@<hash>]`; `inertia` posture `model_derived` because the body has no `bounding` solid); the workspace declares `bench_scopes { dyno_article: article }`. Cuprite composes `compose rotor = hematite:arm.rotor.dynamics#fit=2` after two `identify(spin_down)` fits (`R26332 fit_unpinned` on an unpinned read; `R26333 plant_edit_same_fit` on a body edit at an existing fit). hematite restates no electrical number. Edit: `retire: bench(shaker_1)` on `lash` with `shaker_1: rig`: `R26327 widening_unretirable`. Waivers: 1 of 1.


(Continued in `HEMATITE_SPEC_part3.md`: 16 cut, 17 parity plan, 18 implementation notes, 19 decision register, appendices A-C.)
