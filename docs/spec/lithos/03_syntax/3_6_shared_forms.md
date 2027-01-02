Up: [3. One syntax](README.md) | Prev: [3.5 The type spine](3_5_type_spine.md) | Next: [3.7 Per-language idioms](3_7_per_language_idioms.md)

# 3.6 Shared forms

Status: current

## Imports

Since 1.0: [1. Programs, files and packages](../../quartzite/1.0/01_programs.md) goes before this text.

```
use std.control.{lqr, lyap};                          // module items; no wildcard (`*`) import
use lib.ti.tps7a0233pdbvr as ldo;                     // library part facet; `as` because the path is vendor-shaped
use shop.example.materials as mat assumed;            // `assumed`: a row read through `mat` has origin `.assumed`; each such row is one counted waiver
use cuprite:sensor_board@c.board_netlist as board;    // carry: <product>:<path>[@<rev>].<name> as <local>
use hematite:bracket.mech_intent as mech_env;         // a value carry authored by hand is imported the same way
use cuprite:sensor_board@c.part_temp as ta;           // an intent (the board's part_temp rows) is imported the same way
```

`use a.b.c;` and `use a.b.{x, Y};` bind the last segment or the listed names; there is no wildcard form (no `*`). `use <subject id> as <local>;` always takes `as`, since a subject id is not an identifier; a subject `use` without it is `R10201 syntax_unexpected` with the fix-it ` as <last segment>`. A path that names a data row (a facet, a package row) may take `as`; a source module never does; `lithos fmt` drops an `as` that repeats the last segment (`use std.tol.iso as iso;` -> `use std.tol.iso;`). **Assumed imports.** `use <package path> [as <alias>] assumed;` marks at the use site that the file rests on assumed package data (decision N14-L366). Origin is a field of the row, not of the package, so the rule is per binding and per file: when a declaration in the file reads, through the name the `use` binds, a leaf-supplying package row of origin `.assumed` (the read that lowers to an `assumed_row` waiver, [lithos 4.6](../04_regolith/4_6_obligation_spine.md)), the `use` MUST end in `assumed`, else `R26347 assumed_import_unmarked`, which names the rows read and has the fix-it ` assumed`; when no such row is read through the binding, the mark is `R26348 assumed_import_mark_unused`, so a marked import never overstates and an unmarked file reads no assumed row. `lithos fmt` neither adds nor drops the mark. The mark is legal only on a `use` of a package data path (rows, a facet); on a source module or a carry subject it is `R10201 syntax_unexpected`. `pub use` does not carry it: each reading file writes its own. The mark changes no count and no grade: every `.assumed` row read is still one waiver counted against `waivers:` (4.6), and the mark is what makes that count visible in the source. A carry subject is spelled per CANON K1: `<product>:<path>[@<rev>]` then `.<name>`; a read site of a `#fit` subject (a plant, a dynamics, a joint, a fluorite element or edge) pins its generation literally, `cuprite:esc_a.drive_a#fit=2`, and a read without the pin is `R26332 fit_unpinned` (CANON K7); no other `#key=` exists. A `use` that binds a name already bound in the file, by another `use` or a local item, is a refusal (`Q26703 import_shadowed` in quartzite; each product registers its own code for it), never a silent shadow. `pub use` re-exports an item with its original subject and hash, so a re-export is the same carry and not a copy. Modules are ordered topologically by their `use` edges, ties broken by path, so initialisation and elaboration order is a function of the sources alone. A `use` is an item (see `#[when]`, 3.2.2). A carry `use` over a route the edge table does not list is `R26001 no_edge` (CANON K4, [lithos 2.4](../02_boundaries/2_4_interface_catalogue.md)). Freshness is computed by `lithos check`; a stale import is `R26005 carry_stale` ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)).

## The carry: one item crosses a boundary

Anything that leaves one product for another is a **carry** (the family's transfer noun; not the arithmetic carry bit, and not the galena gutter `kind` value `carry`, a counter built on a carry chain). There is one declaration, one file format, one import form; a datum, a promise and a proof are one item distinguished by its `role` (the role table is [lithos 2.1](../02_boundaries/2_1_model_in_one_page.md)).

```
carry <name>: <Type> role <value | intent> [over <set>] [proved_by <ref>] ( = <expr>; | { key: value, } )
```

| Field | Where it comes from | Values |
|---|---|---|
| name, subject | the declaration; the subject is `<product>:<qualified.path>[@<rev>]` (CANON K1) | file per [2.4.1](../02_boundaries/2_4_interface_catalogue.md) (`<root>/<product>/<subject path>.<name>.lart`; `<root>` is `derived/` for committed carries, `.lithos/run/<member>/` for product-published ones) |
| type | a registered kind `Kind@n` (CANON K8; an unregistered kind is `R00803 kind_unregistered`) on the spine of 3.5 | `BoardNetlist`, `Conductances`, `MechIntent`, `Band<kPa>` |
| role | written | `value` (a computed or authored datum another product reads; it records `computed_from`, CANON K36, empty for an authored literal), `intent` (an authored statement others rely on: an `Obligation@1` row, which is always a `require` (a named export or a row kind such as `part_temp`, Obligations below), or an authored `Plant@1`; it reads no `use`d carry, `R26201 intent_reads_use`), `proof` (the outcome of proving another product's obligation, `Proof@1`; produced by the proving stage, never declared by hand, `R26204 proof_hand_written`) |
| unit, band, uncertainty | the type; sources stored as `affine` with bound and distribution, enclosures as `lo..=hi` | |
| `computed_from` | written and attested by the producer for every `value` carry: `[<carry id>@<hash>..]`, `[]` for an authored literal; an envelope field outside the schema body (CANON K36) | a value carry without it is `R26337 computed_from_missing` |
| origin, status | computed by the CLI: origin `derived \| authored \| measured \| adopted \| rebound`, status `ok \| failed \| model_invalid \| superseded` ([lithos 4](../04_regolith/README.md)) | never written in source |
| hashes | computed by `lithos`: `hash` (ledger identity), `request_hash` (freshness), `self_hash` (integrity); `body_hash` names only the K7 semantic hash recorded on `Plant@1`, `Fit@1` and `TestResult.models[]` (CANON K7, K8) | never written in source |
| posture | computed from provenance ([lithos 2.4](../02_boundaries/2_4_interface_catalogue.md)) | never written in source |
| direction | `carry` declares an export; `use <subject> as x;` declares an import | one import form for every role and every product pair |
| obligation | `proved_by <product>:<subject>` on a `require` the asking side writes; the side that proves writes `require .. proves <ref>;` or a row its stage proves (a fluorite `cool` or `hold` row, a commit owner's proof of a cuprite `hard_fault` or `dead_time` row) | closed only by a `proof` carry; `lithos check` refuses otherwise ([Obligations](#obligations-require-proves-assume-evidence)) |

```cuprite
carry board_netlist: BoardNetlist role value = board.elaborate();                 // computed_from per CANON K36; read by quartzite, galena, sim
require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;   // an exported claim: Obligation@1 cuprite:sensor_board.exclusive_imu
require part_temp u1: <= 85degC ref .pad source "u1 pad limit, authored";      // a row kind: Obligation@1 cuprite:sensor_board.part_temp.u1 (CANON K1, K61), proved by fluorite
```

The `part_temp` row of a board carries the part's dissipation per `power_mode` as `bounds.heat` and the board's `boundary.temp_amb` band as `bounds.ambient`, both inlined by cuprite (CANON K61); there is no separate heat-load carry. The row was spelled `temp_assumed u1: 85degC ..` before decision N14-L346; its id segment changes with it, once (`temp_assumed.u1` -> `part_temp.u1`), and so does every hash that reads the id.

```fluorite
use cuprite:sensor_board@c.part_temp as ta;           // same `use` for a value, an intent or a proof
// inside `boundary { .. }`:
//     states: [idle: { case: ta.sleep }, full: { case: ta.run }],   // each state names the board case it stands for (Case axes, below)
// inside `demand cool_board: Demand over boundary.states { .. }`:
//     cool: ta at die;                                    // proves cuprite:sensor_board.part_temp.u1 (proof thermal_intent, CANON K1, K61)
//     sink: boundary.temp_amb;                            // sink: the temperature that takes the heat, not a heatsink part
```

```hematite
carry mech_intent: MechIntent role value {           // authored, computed_from: []; what the mechanics asks of the board (CANON K44)
    outline: box(0mm..=60mm, 0mm..=40mm, 0mm..=12mm) in frame.base,
    height_zones: [zone { region: box(8mm..=60mm, 0mm..=40mm, 0mm..=12mm) in frame.base, max: 10mm, from: .mount_face }],
} source "ICD r2"                                   // one source after the brace covers every field (Provenance, below)
carry conductances: Conductances role value { die_to_plate: die_to_plate.conductance() }   // read by fluorite as k_mech.die_to_plate; the heat_path is in 3.7
require part_temp lug: -40degC..=85degC proved_by fluorite:chiller_loop at assumed source "thermal ICD r1";   // the same row kind: Obligation@1 hematite:bracket.part_temp.lug (CANON K45)
```

Rules: a `proof` carry is never written by hand; a `require .. proves ..` line, or a row its proving stage proves (a fluorite demand `cool` or `hold` row, a K6a commit owner proving a cuprite `dead_time` or `hard_fault` row), is its only source (`R26204 proof_hand_written` otherwise). A `hold` row proves one row per listed node, and the obligation set it names closes only when every node is covered (`F52005 hold_nodes_incomplete`). An `intent` carry may not read any `use`d carry (`R26201 intent_reads_use`); that, with `computed_from: []` on authored values, is what keeps every physical feedback loop a DAG (CANON K36). A `value` carry read by its own exporter is `R26203 exporter_reads_own_value`; a product compiler that imports a proof is `R26202 product_reads_proof`. Edges allowed between products are the edge table (CANON K4); a cycle among value carries is `R26205 carry_cycle`. Freshness and verification are computed on every `lithos check`, never stored. A compiler returns the carry as a record; the `lithos` CLI writes the file ([lithos 13](../13_compiler/README.md)).

## Derived values

```
const k = derived std.control.lqr(plant, Q: diag([10, 1]), R: 1);   // value read from derived/<product>/<path>.k.lart
```

A `derived` binding is a carry of role `value` whose producer is a `producer fn`; `derived` is required on every producer call, and on a total function it is an accepted no-op with an `inline-able` report. The subject is the binding's qualified name; there is no override and no source-level lock: `lithos derive`, `lock`, `unlock`, `update`, `sync`, `derive --relock <subject>`, `adopt`, `seal` and `rebind` are CLI verbs ([lithos 10](../10_tools/README.md)), and a source `lock:` key does not exist.

A **lock** pins a `derived` carry at its content hash in the workspace `lithos.lock` (CANON K21; unrelated to the `lock x { }` statement, a critical section), so every dependent goes stale when the pinned content changes. Origin (`derived`, `authored`, `measured`, `adopted`, `rebound`) is a separate header field ([lithos 4](../04_regolith/README.md)). Locking is a CLI and workspace operation (`lithos lock <subject>`, re-issued with `lithos derive --relock <subject>`), never a source keyword. Only a `value` carry can be locked, rebound or adopted (CANON K32).

## Obligations: require, proves, assume, evidence

Since 1.0: [18. What a build says: rows, waivers, the report, the release](../../quartzite/1.0/18_rows_and_release.md) and [18a. `require`: a sentence of your own](../../quartzite/1.0/18a_require.md) go before this text.

The kernel records are [lithos 4](../04_regolith/README.md) (obligation spine) and the ledger join is [lithos 2.4](../02_boundaries/2_4_interface_catalogue.md); this is their spelling.

| Form | Spelling | Meaning |
|---|---|---|
| Claim | `require name: expr [over set] [at wc \| at rss(k sigma) \| at q(p)] [at <grade>] [evidence e] [proved_by ref];` (the second `at` lowers the row's minimum grade for the admit rule, lithos 4.6: `at estimated`, `at assumed`; a posture word and a grade word never overlap) | resolves to one outcome with a grade (Outcomes and grades, below); the name is the report row; an absent `at` is `at wc` (3.4) |
| Evidence | `evidence ripple_trace` | names a test of the unit ([lithos 11.3](../11_testing/11_3_test_levels.md); the row then reads that test's `TestResult@2`) or a carry on a `require` by its binding; a name that is neither resolves `unproved: missing_evidence` ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)), never `R20201 name_unresolved` (a `derived` binding, as cuprite 7.19 `ripple_trace`; a call after `derived` names only a carry another verb writes under a named subject, as galena's `impl_result`, galena 6.9) (checked, recorded in `inputs`, printed); the clause sets no outcome and no grade. The carry is the row's closing step only where the row has no inline closing step, is not a hard-limit row (2.4.3) and its product has not ruled evidence out (hematite has, for every row: hematite 2.4); it then grades the row by its posture; elsewhere it is review material; never `proved` unless the producer returns a certificate the kernel rechecks ([lithos 4](../04_regolith/README.md)) |
| Assumption | `require name: P given Proto.rules;` | `P` is checked assuming the named rules; not a test's given: no test sets the rules up, each rule becomes an obligation on the party that drives the other face, proved there or `unproved: <rule>` |
| Export | `require name: expr proved_by quartzite:sensor_fw [at <grade>];` (clauses in any order, CST check 7) | another product proves the claim; `proved_by` names a product or block only, never a level (CANON K12); until a non-stale `proof` carry with `outcome: proved` exists the row is `R26301 export_unproved`, and a refuted or under-graded proof is `R26302 export_refuted_or_undergraded` |
| Proof | `require name: expr proves cuprite:sensor_board@c.exclusive_imu;` | matches the export; a `proves` reference may write `@<rev>`, and must when the workspace holds two revisions of the board (CANON K1); otherwise the two spellings name one row; the proving stage returns a `proof` carry; a `proves` naming no export is `R26303 proof_without_export`, and one whose proposition differs from the export's is `R26309 proof_proposition_mismatch` |
| Exported row of a kind | `require <row_kind> [<subject>]: <claim> [ref ..] [source ".."] [proved_by <subj>] [at <grade>];` | the Export form with a registered first word: one `Obligation@1` per row, id `<subject id>.<row_kind>[.<subject>]` (CANON K1); the row kinds, their subjects and claim shapes are the table below (decision N14-L346) |
| Statement waiver | `assume(slug, because: "..", expires: "2027-03-01");` | the statement form in every product: a waiver that stands alone, about the enclosing unit, is `assume(..);`, never the suffix word written as a statement (`assumed(thermally_isolated, ..);` is a retired spelling, 3.A; decision N14-L353); counted ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)) and expiring; `slug` is a registry slug (`domain_crossing`, `rss_kink`, `reference_loop`) or a fact word (`persisted`, `access: .w1c`, `sim_obligation: <address>`); a slug may take one named argument that names what it waives, before `because:` (`assume(board_flat, board: <alias>, because: "..", expires: "..")`, hematite; `assume(evidence_withdrawn, instrument: <id>, ..)`, lithos 4.6) |
| Clause waiver | `expr assumed(slug, because: "..", expires: "..")` | the suffix form in every product: the same waiver written after the one fact, entry or declaration it relaxes, and only there (same counting; quartzite's `noreturn assumed(..)` profile fact is not a waiver, quartzite 39.1); a net carries `assumed(net_unreachable, ..)`; a product may register one slug per waiver clause, and a clause waiver at that clause may omit the slug (`assumed(because: "..", expires: "..")`); `expires:` stays mandatory |
| Lint waiver | `#[allow(slug, because: "..", expires: "..")]` | per item; the slug names a waivable registered diagnostic |
| Runtime check | `assert expr;` | quartzite only as a runtime check, a panic site counted in `budget { panic_sites: n }`; galena's immediate `assert` and `cover` are checked properties, not runtime checks (an `assume` in an impl body is `G20402 assume_in_impl`) |
| Ceiling | `policy { .., waivers: 0, dep_waivers: 0, retire_waivers: 0 }` | zero by default; counts written waivers and the ladder waivers of CANON K10; `budget { }` never holds a waiver count |

**Exported rows and row kinds (decision N14-L346).** Every claim one product asks another to prove is a `require` with `proved_by`, or a `require` whose first word is a row kind. There is no other head: before this decision five of nine kinds had their own head (`temp_assumed`, `part_temp`, `drive_limit`, `dead_time`) or a headless comparison (`require duty_max <= ..`), and writing `require` before the wrong one was a syntax error. A row kind fixes what the general Export form leaves open: who may write the row, what its subject is, the shape of its claim, and which checks key on its presence (a board with a bridge and no `hard_fault` row is still `C53813 bridge_off_time_missing`). The claim is an ordinary predicate over std functions (`off(<actuator>)`, `beats(..)`, `i_phase(..)`, `shaft_power(..)`), or, where the kind fixes the quantity, a bound on it (`<= limit`, `a..=b`). The set is closed and registered in `std.rows@n` (`registry/row_kinds.tsv`); a row kind is not a grammar terminal, it is reserved as a `require` name in every product, and adding one is a kernel decision row.

| Row kind | Written by | Subject | Claim | Proved by |
|---|---|---|---|---|
| `hard_fault` | cuprite | none (a bridge name in v0.5) | `off(<actuator>) within <d>`; the actuator is any switched element the board declares, a bridge, a protection FET, a load switch, a triac stage (cuprite 7.5) | the commit owner (quartzite, galena) or a part facet row |
| `heartbeat` | cuprite | none | `beats(<net>, interval: <= d, hold_off: >= d)` | the product that drives the net (CANON K37) |
| `duty_max` | cuprite | a sense chain (the id is `cuprite:<board>.duty_max.<chain>`, cuprite 7.3a) | a bound on the commanded duty: `<= board.<chain>.duty_max_allowed` | the commit owner |
| `phase_limit` | cuprite | none | `i_phase(<bridge>) <= <i>` (cuprite 7.3, CU-B6) | the commit owner |
| `progress` | any (CANON K34) | a name | `on <observable> within <d> [when <e>]` | the product named |
| `drive_limit` | cuprite | a port | a band on the shaft power of the port: `0W..=160W` | the product named |
| `part_temp` | cuprite, hematite | a part | a bound on the part's temperature, `<= 85degC` or a band `-40degC..=85degC`, with `ref .pad \| .junction` where the part has both (CANON K45, K61) | fluorite |
| `dead_time` | cuprite | none (a bridge name where bridge-qualified) | the margin over the derived dead time (cuprite 7.5) | the commit owner |
| `one_shot` | cuprite | a `std.one_shot` instance | `interlocked(<inst>)` (cuprite 7.3, CU-B7) | the program that drives `arm` and `fire` (quartzite 19.4) |
| `loaded` | cuprite, derived from `boot <part> { loaded_by: host(..) }` (cuprite `boot`, decision N14-C112) | a part | the part is configured before its first use | the firmware of the host part |

```cuprite
require hard_fault: off(bridge_a) within 8ms source "gate driver datasheet r4" proved_by quartzite:esc.current;
require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:esc.current;
require drive_limit motor_a.port: 0W..=160W source "motor nameplate" at assumed;
require part_temp q1: <= 110degC ref .pad source "q1 datasheet r2";
```

`temp_assumed` (cuprite, a scalar) and `part_temp` (hematite, a band) were one idea under two words and are one kind; the word `assumed` keeps its waiver and grade jobs only. Fluorite's `speed_sync` is a key of a `demand` row, proved in place, and is not a row kind. Absence and refutation of a row are the kernel pair `R26301 export_unproved` and `R26302 export_refuted_or_undergraded`, printing the row id; the per-kind codes of CODES.md (`C53905 thermal_intent_unproved`, `H52402 part_temp_unproved` and the like) fold into the pair when the registry merge of plan decision 1 lands, and until then each is an alias that prints the same row id.

A posture is never waived. Quartzite's timing posture is a release premise, not a waiver: every v0 target declares `runtime { timing: measured }` with no `assumed(..)` suffix, and WCET enters as the A5 term of the release relation (quartzite 0.1; Relations and terms, below).

There is no `waive`, `in every`, `const assert` or `ensure`: `require` with `over` and `at` covers them. `forall` exists only in a test (the header `forall x: Domain` or a body block `forall x in d { }`); a claim quantifies with `over`.

**Escape index.** The written escapes of the family are: `assume(..)`, `assumed(..)` and `#[allow(..)]` (above); `unsafe` sites in quartzite (quartzite 27.4); `crossing module .. assumed(..)` for a vendor or custom synchronizer (galena 6.7) and `impl <cell>` or `impl vendor "<sv module>"` under `assumed(vendor_impl, ..)` for vendor IP (galena 6.4); `impl todo;` and a cuprite `todo;` stub body, graded `contract` and refused at release (`G70105 todo_at_release`, galena 6.4; cuprite 7.2); `lithos seal` and `lithos adopt` for hand-written or adopted carries ([lithos 10](../10_tools/README.md)); external evidence adapters at posture `attested(..)` ([lithos 4](../04_regolith/README.md)); a read of a package row of origin `.assumed` (slug `assumed_row`, [lithos 4.6](../04_regolith/4_6_obligation_spine.md)); and the ladder escapes of CANON K10 (an excepted term, a `retire` row, a `premise(..)` term). This list is an index, not a new rule: each entry is defined where cited, carries its own limits there, and every use appears in the ledger.

**Outcomes and grades.** Every claim row ends in exactly one of three outcomes: `refuted(<witness>)` (the counterexample: a trace, a path, a corner), `proved`, or `unproved: <what is missing>`; silence is never an outcome. A claim that is not refuted carries a grade from the one chain of [lithos 4](../04_regolith/README.md), lowest to highest: `unspecified` (a spec-bearing unit with no refinement), `sketch` (an interval dimension or a `Supply` with no part), `allocated` (a compiler-proposed tolerance or budget), `contract` (a `todo`-bodied unit seen through its declared ports), `assumed`, `estimated`, `measured`, `proved`. A posture such as `statistical(3sigma)`, `simulated(..)`, `model_derived` or `attested(tool, version)` (an external evidence adapter's report) is not a grade; a row with such a posture grades `estimated`. A release refuses `unspecified` (`R26306 unspecified_at_release`), `allocated` (`R26307 allocated_at_release`) and `sketch` (`R26308 sketch_at_release`) rows. Formal tools do not add a grade: a producer's formal result (k-induction, equivalence) is posture `model_derived` and grades `estimated`, bounded model checking is posture `simulated(bmc, depth: k)`, grade `estimated`, and `proved` requires a certificate the kernel rechecks, shown as a row marker (`proved(bound)` when the certificate is a conservative bound). `derived` is an origin header field, never a grade. The grade is spelled `estimated`; `est`, `meas` and `op` on a view column are provenance tags, not grades, and an `est` cell is not an `estimated` row.

## Relations and terms (CANON K34)

The relation, `progress`, `unmodelled` term and retire productions are CANON K34, reproduced here as the shared grammar (they are not restated elsewhere; products restrict them by table: quartzite v0 admits only the `variant` relation and `progress_claim`, with no `side` clause, CANON K18; cuprite, galena and hematite use `side plant`):

```
relation_decl  := subject "refines" subject [ "within" "(" eps_ref ")" ] ";"
                | subject "encloses" subject [ "within" "(" eps_ref ")" ] ";"
                | "variant" ident "within" "(" eps_ref ")" ";"          // quartzite v0 rung (K18)
progress_claim := "progress" ident ":" "on" observable "within" duration [ "when" expr ] ";"
unit_header    := unit_kw ident product_header* [ side_clause ] "{"
side_clause    := "side" ( "controller" | "plant" )
unmodelled_decl:= "unmodelled" ident "{" term ( "," term )* "}"
term           := ident ":" term_kind "on" observable "=" band_expr
                  "source" "(" source_ref ")" "retire" ":" retire_level
                  [ "corrects" "#fit=" digits "because" string ]
                | ident "=" term_path                    // cite a term owned elsewhere (K3)
term_kind      := "delay" | "add_out" | "gain" | "param" | "dyn"
band_expr      := "band" "(" quantity "..=" quantity ")" | "band" "(" field_path ")"
                | "band" "(" "+-" quantity_or_ratio ")" | "band" "(" "expr" "(" expr ")" ")"
                | "derived" | "exact"
source_ref     := str | field_path | "proof" "(" proof_ref ")"
proof_ref      := ident | proof_id
proof_id       := field_path
retire_level   := "proof" | "sim" | "twin" | "bench" "(" ident ")" | "identify" "(" ident ")" | "premise" "(" premise_reason ")" | "closed" "(" "derived" ")"
premise_reason := "destructive" | "one_shot" | "unsafe_to_excite" | "unobservable"
eps_ref        := ident | "derived"
```

`expr` in `band(expr(..))` and `when` is the quantity expression grammar of 3.2 and 3.4 (no new operators). An `unmodelled` body is a record body: `lithos fmt` writes the trailing comma on a multi-line body (3.3 L5), and the K34 production is read as `term ("," term)* [","]` (decision N14-L224). `band(+-q)` writes the K34 terminal `+-` (two characters) and is the one place it appears; everywhere else a tolerance is `+/-`. What each arm means, and when it closes, is CANON: K9 (bands and the single `exact` rule), K10 (retire rules, `premise(<reason>)`, ceilings), K11 (`eps_ref`), K12 (retire levels versus `proved_by`; result levels `sim | twin | bench`), K34 (`omits`, `covers`, `term_hash`, `R26320 relation_direction`), K35 (`hil_debt`). A relation's `within(<eps>)` naming a set with no term behind it is `R26324 eps_unaccounted`.

The release premises of a product are written beside its release variant (quartzite 27.2):

```
variant release within(rel_eps);
requires: tests [bench(panic_path, uart, adc), twin(imu_hang_recovers)];
requires: ladder [i_bound: residuals_closed_except [a1b]] envelope { max_hil_debt: 0.2, min_serials: 3 };
```

`requires: tests [..]` names the tests a release must close, each under its level word; an unmet entry is `T50202 level_not_satisfied`. `requires: ladder [..]` names the claims whose residuals must close except the listed terms, and `envelope { }` the release ceilings (CANON K10, K17, K35).

## Provenance: source and because

- `because: ".."` is always a named argument and always non-empty. On a waiver it comes with `expires:`; on a declared absence (`none(because: "..")`) and on `#[deprecated(because: "..", replace_with: name)]` it stands alone and is not counted.
- `source <locator>` is a clause on an authored datum. A locator is a string, a locator call or a field path: `241MPa basis .b_basis source mmpds("3.6.2.0(b)")`, `source datasheet("bno055", rev: 1.9, page: 31)`, `source "site survey 2026-05"`. The parenthesized form `source(<locator>)` is the same clause; it is the form of a K34 term (`source(proof(a6_manifest))`, `source("cuprite 7.5 t_dead_eff")`) and is accepted wherever `source` is; `lithos fmt` rewrites it to `source <locator>` except inside a CANON K34 term (3.8 CH3-D2). A field a schema marks as requiring provenance is an error without it (`R25903 row_without_source` for a package row; each product names its own code for a source field).
- **Placement (decision N14-L347).** `source` has two placements and no third: after one field (`accuracy: 1% source "gauge datasheet"`), and after the closing `}` of a record or typed-noun body, where it covers every field of that body, nested records included, that has no `source` of its own (`pg1: Meter { kind: .pressure_gauge, accuracy: 1%, dp: 0kPa..=0.1kPa, passage: { length: 0.1m, area: 5.5e-4[m^2] } } source "gauge datasheet"`). The nearest one wins: a field's own, else its record's, else the enclosing record's. A field whose schema requires provenance and that no `source` covers is refused as before. The trailing record entry `source "..",` is retired (3.A): it said the same thing as the after-brace form, and two spellings of one cover rule is one too many; `lithos fmt` moves it after the `}`. The after-brace form is legal in every product and on every body, including a chain node (`-> x: Kind { .. } source ".." -> ..`).
- **Spread (decision N14-L347).** `{ ..x, k: v }` in a record or typed-noun body copies every entry of `x` that the body does not name; `x` is a record, or a typed noun of the same kind, in scope (`-> ret: Pipe { ..supply, rise: -2m }`). The result is exactly the body written out in full: each copied field keeps its value and the `source` that covered it in `x`; a name, a chain position and a `#fit` generation are never copied; hashes and messages see the expanded body; and each copy is its own source of variation, as two written-out twins are (the tolerance of `ret.length` is independent of `supply.length` unless a `correlated { }` line groups them, 3.4). A spread whose source is of another kind is `R25908 spread_kind_differs`, and a spread that reaches its own body, directly or through other spreads, is `R25907 spread_cycle` (both new; numbers proposed).
- `expires:` is the one expiry word, a string date `"YYYY-MM-DD"` or, where a kernel-hosted language's rule names it, the form `on mode_exit` (quartzite 25.1); it is required on `#[allow(..)]`, `assume(..)` and `assumed(..)` (a policy line that lowers a level included, 4.11) but the quartzite A1b fact `noreturn assumed(because: ..)`, which takes none (one written there is `R10201 syntax_unexpected`; quartzite 39.1); a waiver past its date is `R25904 waiver_expired`.
- A typical value cannot be written into anything a proof reads. A datasheet row without min/max imports at grade `estimated` and enters a proof only through the K9 typ-only term (CANON K9, K31); the word `typ` is not a value. hematite admits `typ` as a material-row basis word only to refuse its use in a check (`H50301 allowable_without_basis`).

## Case axes

A design is checked over cases, and a case is one point on each of its axes. An **axis** is a named, finite set of points. Three kinds exist, and they are read the same way (decision N14-L349):

| Axis | Declared by | Points |
|---|---|---|
| a declared axis | a cuprite board line `axis <name>: [<point>, ..] [on <connector>];`, or with a gang body in place of the `;`, `axis <name>: [<point>, ..] { <part>.<state>: [<value per point>, ..], .. }` (cuprite 7.4, 7.3a `axis_decl`) | the listed points; the braces gang part states to the axis, so 13 jumpers that state one cell count are 2 points and not 2^13; `on <connector>` makes the points the things that may be mated there |
| a derived axis | the board, with no `axis` line: `power_mode`, `mating`, `silicon_rev`, `supply_event`, the tolerance corner, and one axis per part state that no `axis` line gangs | as cuprite 7.4 lists them |
| a boundary axis | a `boundary` block: `boundary.states`, `boundary.events`, `boundary.life` | the listed states and events; the life interval |

A board exports its axes in `board_netlist.axes` (and its power modes in `power_modes`, as before), so every reader names the same points. Independent axes multiply; the product of declared and part-state axes is capped by the policy key `cases.max`, and a board over the cap is refused with a message naming the largest factors (cuprite 7.4). Who moves along an axis is a fact of the part state behind it, `set_by: .user | .pin | .program | .mate | .build`, written in the facet.

Three words reach an axis, and each has one job:

| Word | Job | Spelling |
|---|---|---|
| `over <axis>` | quantify: the claim, field or demand holds at every point | `require v_stack: stack.v <= u1.ratings.vc_max over cells;`, `over power_mode`, `over board.card`, `over boundary.states`; on a galena interface field, `over board.card.ram` restricts the field to one point |
| `case <axis>.<point>` | bind: this state of mine stands for that point of yours | a clause on a quartzite `mode`, once per axis (`mode drive case pm.drive case trig_mux.ext { }`); the key `case:` in a state record of another product (fluorite `states: [idle: { case: ta.sleep }, shut: { case: ta.run, holds_for: 8s }]`; a list when the state fixes several axes, `case: [ta.run, board.cells.s16]`) |
| `when <axis>.<point>` | select: this entry exists only at that point | `part r9: .. when build.left;`, a facet `paths` row `when: { sel: low }` |

The axis in `case` and `over` is reached through an import: `board.cells` through `use cuprite:<board>.board_netlist as board;`, `pm.drive` through the `power_modes` carry, `ta.run` through an imported obligation set whose rows carry bounds per `power_mode`. A reader that maps some of its states and leaves a point of a bound axis unmapped, or a state with no point, is `R26101 case_space_unmapped`. For an axis `set_by: .program` the binding is also the proof duty: the `case` clause on a `mode` is what the firmware must make true while the mode is active, and until quartzite proves it a board row that reads the axis is `unproved` (cuprite 7.4, v0 cut). An axis `set_by: .user`, `.mate` or `.build` is read, not driven: the program checks it at startup the way `startup.identity: check` reads straps.

`case` replaces three older spellings of the same binding: quartzite `mode drive power pm.drive` (now `case pm.drive`), the fluorite demand clause `cool: ta cases { run: full, sleep: idle }` (now the `case:` key on each state), and the per-product axis forms that were queued (a `throws` axis, a not-fitted axis, a board-revision axis); each is a 3.A row. Nothing they could say is lost: a state that maps two obligation sets differently writes the list form of `case:`.

## Clauses, records and fact slots

A fact about a declared thing is written in one of three places, and the kind of fact decides which (decision N14-L350).

1. **A kernel clause**, after the head line of any declaration in any product. The general set is closed: `source`, `proved_by`, `proves`, `evidence`, `given`, `at`, `over`, `within`, `when`, `case`, `from`, `on`, `role`, `refines` and the suffix `assumed(..)`; `because:` and `expires:` are named arguments, never clauses. The words of a kernel form belong to that form only (`where`, `rank by`, `explain` in a query; `runs`, `expects`, `skip` on a test; the K34 term words). Adding a general clause word is a kernel decision row.
2. **A record entry or a named argument**, for configuration: anything with a key and a value, several attributes, or a default. If the words of a clause chain are one-to-one with the fields of the record the declaration lowers to, the declaration is written as that record: a galena `fabric` clock (`sys: { from: board.osc, pll: 100MHz, buffer: .global }`), an `Interface` field (above), a `mem`, a cuprite `cal`, the quartzite `runtime` block. A record gets what a clause chain cannot: the spread (`runtime { ..board.runtime, panic: .halt }`), defaults, and `lithos fmt` order in place of a word order to memorize. An enum value in a record is written `.name`.
3. **A fact slot**, on a tabular row only: `register`, `field`, a regmap entry, `region`, `addrspace`, a profile `part` or `bus` line. These rows are dense tables read against a datasheet, and as records they would triple in length; so after the type (and the optional `= reset`) they keep a run of positional fact words, `register OPR_MODE @ 0x3D: OprMode rw requires(settle(600ms, after: .write)) bank 0;`. The words are not grammar: they are rows of `std.facts@n`.

A product keeps a clause word of its own only for a one-operand relation that reads as part of the head line it sits on and has no default: when and how often (`every 1s`, `budget 3ms`, `deadline d`, `latency n`), which domain or which proto (`on sys`, `speaks P.txn`), what an arrow does when full (`on_full drop(..)`). Such words stay registered per product in `registry/keywords.tsv`. A product row that proposes a new clause word states why a record key fails. This rule does not say that a product has no clause words: the registry holds 92 kernel and 25 to 255 product words in a clause position today, and the claim "the grammar's clause words are the closed kernel set only" is false for the tree as it stands; what is closed is the general set of item 1, and what stops growing is the product sets.

**`std.facts@n` (decision N14-L354).** One table declares every fact word; `n` is the std version the workspace pins, so the set a file may use is fixed by the lock and a new part fact is a table row, not a grammar edit.

| Column | Content |
|---|---|
| `word` | the fact word (`rw`, `bank`, `burst`, `latched`, `retained`, `requires`) |
| `args` | `0` (a bare word), `1` (one term follows: `bank 0`), or `call` (a parenthesized list, each argument with a name and a type on the spine of 3.5: `requires(cond: Settle)`, `clear_on(event: .read \| .write)`) |
| `admits` | the declaration kinds whose fact slot takes the word: `register`, `field`, `regmap_entry`, `region`, `addrspace`, `part`, `bus` |
| `group` | an exclusive group or `-`: one word of a group per row (`access`: `ro rw wo w1c`); a group may be required for a kind (`access` on `register` and `regmap_entry`) |
| `repeat` | `once` or `many` |
| `meaning`, `section`, `tier` | as in `registry/keywords.tsv` |

The table is loaded before the parse, as the unit table is, so the parser still resolves no names: a fact word outside the table is `R10212 word_misspelt` or `R10201 syntax_unexpected` at stage 1 by the near-miss test over the table, and a fact in a slot whose kind does not admit it, a repeated `once` fact and two words of one group are `R10201 syntax_unexpected` naming the table row (grammar CST check 14). Outside a fact slot a fact word is an ordinary name. In v0 only `std` supplies the table; a package cannot add a fact word.

**The shared register row (decision N14-L351).** A register is written in one order by both products that write one, since a galena `regmap` is the map quartzite drives:

```text
[register] name [@ off]: Type access [= reset] <facts>;
```

```qzp
register CHIP_ID @ 0x00: u8 ro = 0xA0 bank 0;
register SYS_TRIGGER @ 0x3F: SysTrigger wo bank 0;
```

```galena
regmap soc {
    status: Status ro;
    data @ 0x10: u8 wo = 0x00;
}
```

The name comes first, the offset is glued to the name with `@` and may be absent in an address-free map, the type follows the colon, the access word is the first fact and is required, the reset value is `= v`, and the remaining facts (`bank`, `burst`, `requires(..)`, `commit at <event>`) follow in table order. The head word `register` is written in a quartzite part profile and omitted inside a `regmap`, whose body holds nothing else. The older orders (quartzite `register N @ off: T reset v ro`, galena `n: ro T @ off = v`) are 3.A rows; `lithos fmt` rewrites both.

## Authored carries and intents

The words `contract`, `external` and the old `envelope` kind are not keywords. What another product reads as an authored fact is a `value` carry with `computed_from: []`: galena's `interface` (`Interface@1`, CANON K8), hematite's `mech_intent` (`MechIntent@1`, CANON K44), cuprite's `board_mech` (`BoardMech@1`). What another product must prove is an `intent`: an `Obligation@1` row (Obligations, above). The board's ambient band (`boundary { temp_amb: .. }`) is not a carry: cuprite inlines it into each `part_temp` row as `bounds.ambient` (CANON K61). What a connector promises is not a carry either: it is a `port` of a proto kind (`port j_pwr: Power.dc.in { v_oc: 24Vdc +/- 10%, i: 0A..=3A };`), whose electrical layer the proto declares once.

`Interface` port fields are `name: in | out | inout Type { io_standard: .<standard>, [drive: I,] [role: .clock | .reset | .data | .heartbeat] } [over board.<axis>[.<point>]]` (`led0: out bool { io_standard: .lvcmos33, drive: 8mA },`): the attributes are a record, since they are the fields of `Interface@1` (Clauses, records and fact slots, below; the clause chain `io_standard lvcmos33 drive 8mA` is retired, galena 6.10); the IO standard is a demand cuprite checks against the bank, never a pin; `role: .heartbeat` marks the CANON K37 beat input; `over` states the board cases in which the field exists (Case axes, below).

## Protocols

A `proto` is the one interface noun of the family. It has up to three layers; each is authored only in its owner's language, and a proto may carry any subset of them.

| Layer | Owner | Contents |
|---|---|---|
| `electrical` | cuprite | the complete field set, by face: `levels` (logic levels, signal ports), `v_oc` (`Band<V>`, a source's open-circuit voltage, or on a `.in` face the accepted source range), `v_in` (`Band<V>`, on a `.in` face the accepted terminal voltage under load; omitted, it is `v_oc`), `v` (the derived terminal voltage under load, read only), `capacity` (`Band<Q>`, a cell source's charge), `z_src`, `z_in` (each a `Band<Z>`), `ref` (reference ground), `kind` (`signal`, `power`, `pair`, `rf`), `addr` (a bus address bound to straps), `i` (`Band<A>`, the authored steady current: a source's rating, a load's allowance), `i_draw` (the derived current band a `.in` port carries per power mode, read only), `i_pulse` (`Band<A>` for a duration, a source's pulse rating), `inrush` (`Band<A>` over a time window, a load's switch-on draw), `surge` (a record `{ level, duration, z_src [, waveform, coupling] }` with `source`) and `esd` (`{ contact, air }` with `source`, or `none(because: "..")`; a bare level is `unproved: missing_fact`), `transient` (the transient declaration or `none(because: ..)`), `f` (`Band<Hz>`, mains or signal frequency), `scheme` and `config` (AC distribution scheme and winding configuration), `seq` (phase sequence), `thd` and `pf` (harmonic content, power factor), `pins { name: n | [n, ..] }` (the port's pin map onto the connector; a role on one position or several, cuprite 7.2, decision N14-L261) (cuprite 7.6, 7.8) |
| `cycle` | galena | `faces` (two directed record faces), `rules` (single-domain temporal properties), `transactions` (named cycle sequences), `wave` literals (galena 6.5) |
| `driver` | quartzite | `speaks` relation, `recovery`, `errata over silicon_rev`, the generated strict fake |

```galena
proto Apb3 {
    cycle {
        faces { req: out { psel: bool, penable: bool, pwrite: bool, paddr: u12, pwdata: u32 },
                rsp: in  { pready: bool, prdata: u32, pslverr: bool } }
        rules {
            always penable implies psel;
            always past(penable and not pready, 1) implies stable(req);
        }
        transactions { write(a: u12, d: u32), read(a: u12) -> u32 }
        wave write = "psel    _/~~\\_ ; penable __/~\\_ ; pwrite  _/~~\\_ ; paddr<-a x=...x ; pwdata<-d x=...x ; pready __/~\\_";
    }
}
```

A `port` on a board, harness, system, module or task is a proto instance with a face; the `std.ports` kinds (`Power.dc.in`, `Power.dc.out`, `Ac3ph.in`, `Ac3ph.out`, `I2c.controller`, `I2c.target`, `Spi.controller`, `Spi.target`, `Uart.dte`, `Uart.dce`, `Can.node`, `Usb.device`, `Usb.host`, `Usb.C.sink`, `Stream<T>`, `Signal<T>`) are shipped protos, their roles listed in cuprite 7.6 (decision N14-L260); a `.cup` file may also declare a project `proto` whose `electrical` layer is one record (cuprite 7.3a `proto_decl`); `.in`/`.out`, `.controller`/`.target`, `.dte`/`.dce` and `.device`/`.host` are the two faces of one kind (the face follows the type: `Signal<T>.out`, written `Signal.out` when `T` is the default `void`), a mate joins complementary faces, and a kind with one face (`Can.node`) mates with itself. A layer written outside its owner's language is `R10319 proto_layer_foreign`. A proto crosses a clock domain only as a unit (`G30103 protocol_split_crossing`). Galena exports the cycle layer of each exported proto as the `bus_proto` carry; quartzite `speaks` it; cuprite reads the electrical layer from the same declaration. No product restates another product's layer.

## Waves

A `wave` is a lexer token class (3.2), so galena, quartzite and cuprite read one text. Each lane is a signal name and one character per cycle; all lanes have the same length, else `R10320 wave_lanes_ragged`. A wave names signals of one clock domain (`G30104 wave_two_domains`). A data lane written `sig<-arg` (`paddr<-a`) binds the lane to the transaction argument `arg`, so the applied wave `Apb3.write(0x400, 1).wave` fills `paddr` and `pwdata`, and the `pwrite` lane sets the direction. `drive` needs an applied wave when the wave has argument-bound lanes: the bare `Apb3.write.wave` there is `T20103 wave_args_unbound`; in `expect` the bare wave is legal and the argument-bound lanes are don't-care. On a driven lane the character `x` puts the type's zero on the wire, and in `drive` a lane the wave does not name holds its type's zero (galena 6.9); in `expect` an unnamed lane is not checked. A wave is a value: a test drives or expects it (`drive bus.req: Apb3.write(0x400, 1).wave;`), and quartzite checks a captured bus trace with `require init_ok: bus.wave matches Bno055.init.wave;`.

## Refinement

`refines` is one shared form: a spec-bearing unit (a galena `model`, a fluorite `demand`, a proto's `transactions`) and the unit that implements it. Each use writes one ledger row `(spec, impl, relation, evidence, grade)` (`Refines@2`, CANON K8); a spec-bearing unit nothing refines grades `unspecified` (the spec is present; nothing implements it), which a release refuses (`R26306 unspecified_at_release`).

| Language | Spelling | Relation | Refutation |
|---|---|---|---|
| galena | `impl refines model map { running = phase == .run, }` | stuttering trace inclusion on the mapped observables; the impl may stutter only when no model action is enabled (an enabled action not taken is a counterexample, galena 6.4) | `G70101 refines_counterexample` with a trace |
| fluorite | `flownet primary: Hydraulic(..) refines cool_board { .. }` | box inclusion at `wc`: every demand row holds over its case space | `F52001 demand_counterexample` with the corner |
| quartzite | `driver imu speaks Bno055.txn { }` | driver traces are included in the proto's `transactions` | `Q51201 txn_outside_proto` / `Q51202 proto_rule_violated` with the trace (bounded: posture `simulated(bmc, depth: k)`, grade `estimated`) |
| cuprite, galena, hematite, fluorite plants | `drive_a encloses drive_a_avg within(avg_eps);`, `impl refines model within(derived);` (CANON K1, K34) | enclosure or refinement up to the named `unmodelled` set | `R26323 encloses_counterexample`; `R26320 relation_direction` on a side mismatch |
| quartzite | `variant release within(rel_eps);` | the release image refines the host build up to the named terms (CANON K18) | `Q44302 release_eps_breach` |

`demand` is a fluorite noun, not a family noun; the family form is `refines` and its ledger row. The relation, and with it any stutter condition, is per language: only galena's relation admits stutter steps, and only when no model action is enabled (the galena row above).

## Mates and datums

The connector-to-connector edge is declared once, in a cuprite `system`, with the `<->` sigil: `mate h1.p2 <-> main.j_pwr;` (pin correspondence derived from the connector family's mate table). Cuprite exports `system_mech.mates.<m>`, carrying the two part identities and the hashes of the facet rows used, never copied numbers. Hematite binds it and adds the mechanical projection:

```hematite
part bracket: Solid { material: al, tolerancing: .asme_y14_5_2018 tables iso, general_tolerance: .iso2768_m, process: any_of(acme.cnc_3axis),
    datum a: Plane in frame.base;
    datum b: Plane { perpendicular: a }
    datum h1: Axis { perpendicular: a, dist(b): +12mm +/- 0.05mm }
    body: feldspar.cad.step("cad/bracket.step", units: .mm, shape_tol: 0.01mm) on skeleton;
}
assembly enclosure {
    mate base_br: Fastened { a: base.top, b: bracket.a, fasteners: fast.iso4762.m3x8, paths: [stack, load, heat],
                             contact: { area: 80[mm^2], roughness: Ra(1.6um), pressure: 1MPa..=3MPa source "clamp calc r1",
                                        interface: .dry(h_contact: 3000[W/(m^2*K)]..=6000[W/(m^2*K)]) } source "shop contact test r1" }
    mate motor_in = sys.mates.m4 as Connector { paths: [stack] }
}
```

Identity is authored (`datum`), geometry is evidence (`body`, a STEP or CSG body bound to the datums, CANON K40). A hematite `Connector` mate that binds a mate the system does not export is `H52006 mate_not_in_system`; a system mate hematite never binds grades `unproved: mechanical` in cuprite. A query that crosses a mate whose `paths:` does not list its projection is `H52001 mate_paths_missing` (hematite 5).

## Queries

```
select <name> = <set> where <pred> [rank by <expr>] [from <carry>] [explain];   // declaration, binds <name>
(select <x> in <set> where <pred> [rank by <expr>])                            // expression, binds <x> in <pred>
```

A query is the one selection form: over parts, facet rows, contexts, ports or any other named set a language exposes (quartzite: `contexts registers pins ports arrows modes shared protos`; hematite: parts, mates, datums; cuprite: library and supplier rows). `explain` prints, per candidate, which predicate term admitted or excluded it; `rank by` orders the survivors; `from` pins the source carry (`from vendor.lcsc@2026-10-01`), and an unpinned source is not legal in a proof. `any_of(a, b, ..)` is a value meaning "any member of the set", read as the intersection of what every member guarantees (`process: any_of(cnc_3axis, sheet_laser_brake);`). A query used in a `require` is a claim like any other: `require isolated: (select a in arrows where a.from == console and a.to == motor).empty();`.

```hematite
select bolts = parts where kind == fastener and engagement < 1.5 * d explain;
```

```cuprite
part u1 = select regulators where v_out.nominal == 3.3Vdc rank by cost from vendor.lcsc@2026-10-01;
```

`part n = select ..;` is the declaration form whose binding is a `part` rather than a fresh name: the chosen row becomes the part's facet (cuprite 7.12). A `.nominal` in a selection predicate selects; it proves nothing (3.4, No nominal in a proof).

## Life and drift

A case axis `over boundary.life` and the value form `drift(a ..= b over boundary.life)` spell ageing, wear and fouling the same way in every language (`fouling: drift(0[m^2*K/W] ..= 2e-4[m^2*K/W] over boundary.life)`; hematite `wear: drift(..)`). Capability and material rows carry `origin`, `source` and an `expires:` date unless the origin is `.handbook`; their schema is regolith's ([lithos 4](../04_regolith/README.md); CANON K39, K66); an expired row is `R25902 capability_expired`.

## Views and the CLI surface

A `.view` file is a sidecar beside each source file: a derived gutter regenerated by `lithos view`, never edited. It is not a carry: it has no lock line, is never a subject, and its hash is recomputed from a regeneration; one line per value, `<path> | <value> | <est, impl, meas or op> | <row id>`; a sidecar that differs from its regeneration is `M00103 view_hand_edited` with the fix-it `lithos view` (decisions Q335, U-D61). It is one compiler output with per-language columns (galena `ff lut levels fan slack kind`, quartzite `R J C D stack flash`, fluorite `dp v re regime phase share`). Each cell carries a provenance tag `est`, `impl`, `meas` or `op` (`impl`: a galena place-and-route value from a locked `impl_result`; `op`: a value taken at a named operating point or state such as `at full`, not over the band); an `impl` cell cites its `impl_result` and a `meas` cell cites the hash of the carry that measured it (a bench `TestResult@2` in the ledger store keyed by the release image hash), and either falls back to `est` when that hash no longer matches (galena `G80102 impl_result_stale` for `impl`). A view reads and never feeds a proof.

| Verb | Tier | Meaning |
|---|---|---|
| `lithos view` | v0 | regenerate every `.view` |
| `lithos view inspect` | v0.5 | print which instrument (a fluorite `Meter`, a hematite `Instrument`: a calibrated part) or bench step observes each claim or demand row |
| `lithos why <row>` | v0 | print the derivation, sources and sensitivities behind a claim row or view cell (`why <obs> at <cycle>` in galena, `why slow <domain>`, `why dp(a -> b)` in fluorite) |
| `lithos identify <subject> --from <bench_result>.. [--params a,b]`, `lithos identify --capability <shop> <process> --from <bench_result>..`, `lithos identify --estimator <target kit> --from <impl_result>..` | v0 | fit model coefficients to measured carries inside the row's valid box; narrows estimates inside the old band (CANON K5 E1), never a measured bound or a valid box; the param fit's result is a `Fit@1` value carry written by the `feldspar-stats` producer, never by `lithos seal` (CANON K8, K17); a fit outside the box is `R26326 fit_escapes_envelope` and a validation set that overlaps the fit set is `T50601 validation_overlaps_fit` ([lithos 11](../11_testing/README.md)); `--capability <shop> <process>` emits only a capability-row proposal carry (never a write into a package); `--estimator <target kit>` refits a galena target kit's depth-to-slack estimator ([lithos 10](../10_tools/README.md)) |
| `lithos diff <rev_a> <rev_b>` | v0 | compare claim rows, grades and view cells between two revisions |
| `lithos diff --with <case \| bench_result>` | analysis (toolchain 0.3) | compare against a named case or a measured `bench_result` serial |
| `lithos vary <source> <range>` | analysis (toolchain 0.3) | re-evaluate dependent rows with one source moved, without editing it |

`why` takes a row, a view cell or an observable; `why <obs> at <point>` asks for one point of the subject's case space: a time in galena (`why p.out_a at 14cycles`), a case or state in fluorite (`why plate.die.t.hi at full`). Per-compiler show verbs (`qz show hw`, `qz show watchdog`, `qz show modes`) are projections of the same records `lithos view` renders, never a second source ([lithos 10](../10_tools/README.md)).

Up: [3. One syntax](README.md) | Prev: [3.5 The type spine](3_5_type_spine.md) | Next: [3.7 Per-language idioms](3_7_per_language_idioms.md)
