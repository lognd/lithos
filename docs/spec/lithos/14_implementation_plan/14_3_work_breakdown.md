# 14.3 Work breakdown

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.2 Dependency DAG and layers](14_2_dependency_dag_and_layers.md) | Next: [14.4 Interface contracts](14_4_interface_contracts.md)

## 14.3.1 How to read a task

Every task names: the owner crate(s); what it consumes and produces (interface contracts, [14.4](14_4_interface_contracts.md)); the spec sections to read, as links inside this handoff; the done-criteria, stated as the task's unit exit (below), parity suites that must be green and vertical-slice outputs ([14.5](14_5_first_vertical_slice.md)) that must print; the tier (first toolchain release, [14.6](14_6_release_plan_and_versioning.md)); and which shapes must be frozen before it starts.

A done line names codes through the owner table ([14.3.6](#1436-code-ownership)): "the T02 codes" is the list `tools/conformance_lint.py --task T02` prints, and a family pattern (`R263xx` = every registered code of stage 2, family 63) is shorthand for the part of that list in the family. "Role cases" are the cases of a code the task's product emits when it fills a role (CANON K3: the K6a commit owner, a reader).

**Shape-freeze discipline.** A task that consumes an IC may start before the producing task finishes, against a stub crate holding the frozen `pub` signatures with `todo!()` bodies and one doc test per signature. `todo!()` is allowed only in a stub crate, never in a shipped crate. A shape freeze is one reviewed PR; a later change is an IC bump ([14.4.2](14_4_interface_contracts.md#1442-freezing-and-bumping-a-contract)).

**Two exits per task (N14-L214).**

- Unit exit. This is the task's done-criterion. `cargo test -p <crate>` is green on both gated hosts, and for every code the task owns the owner crate has two tests, named `<code>_<slug>__refuse` and `<code>_<slug>__accept` in lower case (`r25313_unit_unknown__refuse`). The refuse test gives the crate's own entry point the smallest input the code's registry row describes and asserts that the returned `Diagnostic` (or the error that converts to it, 4.10) has that code and, when the case is `full`, the stanza's `witness` values under `render_json`. The accept test applies the one fix and asserts no diagnostic of that code. A crate above `regolith-syntax` builds its input by parsing a source that uses kernel words only, or by constructing the AST; the choice is the task's. `tools/conformance_lint.py --task Tnn --unit` reads `cargo test -p <crate> -- --list` and fails on a missing name. The shape-freeze PR carries these tests, failing: red comes before green.
- Integration exit. The `full` conformance cases of the same codes pass through the runner (11.11, Runner rule). It is not a done-criterion of any task below `lithos-cli`. It is owned by T19 and enforced by gate 4; the walking skeleton of 14.3.5 makes it runnable from checkpoint 0, and from then on a kernel task reports which of its `full` cases pass, without being held by the rest.
- Corpus. A kernel code's case is a `stub` until T30 writes its `refuse/` and `accept/` in a 0.1 product language (`.cup` or `.qz`); a kernel code with no `full` case in a 0.1 language at the 0.1 release is listed in the conformance report as `uncased` (11.11).

**Task ids.** T01-T30 are the thirty parallel tasks of the umbrella plan (U-D36); T31-T45 own every crate and artifact the thirty did not name (IP-3).

Link roots used below: lithos chapters [2](../02_boundaries/README.md), [3](../03_syntax/README.md), [4](../04_regolith/README.md), [10](../10_tools/README.md), [11](../11_testing/README.md), [13](../13_compiler/README.md); [CANON](../registry/CANON.md); [quartzite](../../quartzite/README.md); [galena](../../galena/README.md); [cuprite](../../cuprite/README.md); [hematite](../../hematite/HEMATITE_SPEC.md); [fluorite](../../fluorite/FLUORITE_SPEC.md).

## 14.3.2 Summary table

| Task | Owner crate(s) | Produces | Consumes | Tier | Starts after |
|---|---|---|---|---|---|
| T01 | `regolith-num` | IC-NUM | -- | 0.1 | -- |
| T02 | `regolith-units`, `regolith-units/data/units.toml` | IC-UNITS | IC-NUM, IC-DIAG | 0.1 | T01, T07 |
| T03 | `regolith-uncertain` | IC-BAND | IC-NUM, IC-UNITS, IC-HASH, IC-PROFILE (elementary part); dev: IC-RNG | 0.1 | T02, T04, T11e |
| T04 | `regolith-hash` | IC-HASH, hash test vectors | IC-NUM | 0.1 | T01 |
| T05 | `regolith-carry`, `regolith-carry/data/kinds.toml` | IC-CARRY | IC-HASH, IC-STORE, IC-DIAG | 0.1 | T04, T06 |
| T06 | `regolith-store` | IC-STORE | IC-HASH | 0.1 | T04 |
| T07 | `regolith-diag` | IC-DIAG | -- | 0.1 | -- |
| T08 | `regolith-syntax` (lexer, CST, `fmt`) | IC-LEX, IC-CST | IC-NUM, IC-UNITS, IC-HASH, IC-DIAG | 0.1 | T02, T04, T07 |
| T09 | `regolith-syntax` (AST, word classes, semantic hash, registration) | IC-AST, IC-FRONTEND | IC-CST, IC-HASH | 0.1 | T08 |
| T10 | `regolith-tir` | IC-TIR | IC-AST, IC-UNITS, IC-BAND, IC-CARRY, IC-RECORDS-SCHEMA, IC-STRUCT, IC-TIME | 0.1 | T09, T05, T33, T31 (its freeze PR is the IC-TIR block of 4.10 made complete; T20-T28 and T39 start after it, not before) |
| T11e | `regolith-elem` | IC-PROFILE (elementary part) | IC-NUM | 0.1 | T01 |
| T11a | `regolith-profile` | IC-PROFILE | IC-NUM, IC-BAND, IC-STRUCT, IC-HASH, IC-PROFILE (elementary part) | 0.1 | T03, T31b, T11e |
| T11b | `regolith-checkers` | IC-CHECK | IC-PROFILE, IC-LTI, IC-CARRY, IC-BAND | 0.1 | T11a, T13, T05 |
| T12 | `regolith-sym` | IC-SYM | IC-NUM, IC-UNITS, IC-BAND, IC-STRUCT | 0.1 | T03, T31b |
| T13 | `regolith-lti` | IC-LTI | IC-SYM, IC-PROFILE, IC-STRUCT, IC-BAND | 0.1 | T11a, T12 |
| T14 | `regolith-network` | IC-NET | IC-PROFILE, IC-BAND, IC-LTI, IC-STRUCT | 0.1 | T13 |
| T15 | `regolith-obligation` | IC-LEDGER | IC-CARRY, IC-BAND, IC-DIAG, IC-AST, IC-TIR, IC-CHECK, IC-RECORDS, IC-RECORDS-SCHEMA | 0.1 | T05, T10, T11b, T16a |
| T16a | `lithos-protocol` (records) | IC-RECORDS | -- | 0.1 | -- |
| T16b | `lithos-protocol` (producer, cosim) | IC-PRODUCER, IC-COSIM | -- | 0.1 | T16a |
| T17 | `lithos-io` | IC-IO | IC-CARRY, IC-STORE, IC-HASH | 0.1 | T05 |
| T18 (T18a manifest read, T18b) | `magnetite` | IC-MAGNETITE | IC-HASH, IC-DIAG, IC-CARRY | 0.1 | T05 (T18a, manifest read only: T07) |
| T19a | `lithos-cli` (skeleton: `check` spawn, relay, exit class) | the stub `lithos` binary | IC-RECORDS, IC-DIAG, IC-MAGNETITE (manifest read) | 0.1 core, 0.2 evidence verbs | T16a, T18a |
| T19b | `lithos-cli` | the `lithos` binary | IC-LEDGER, IC-RECORDS, IC-IO, IC-MAGNETITE, IC-PRODUCER, IC-CST (`fmt`) | 0.1 core, 0.2 evidence verbs | T15, T17 |
| T20a | `cup`, `cuprite-front` (front stub) | `cup check --format records` (lex, parse) | IC-LEX, IC-CST, IC-RECORDS | 0.1 | T08, T16a |
| T20b | `cup`, `cuprite-front`, `cuprite-board`, `cuprite-obligations` | `cup check` | IC-TIR, IC-NET, IC-LEDGER, IC-RECORDS, IC-FRONTEND | 0.1 | T10 |
| T21 | `qz`, `quartzite-front` | `qz` stages 0-2 | IC-TIR, IC-FRONTEND, IC-CARRY | 0.1 | T10 |
| T22 | `quartzite-mid` | `qz` stages 3-6 | T21, IC-LTI, IC-NET, IC-SCHED, IC-QUERY, IC-LEDGER | 0.1 | T21 |
| T23 | `quartzite-lir`, `-obj`, `-mc`, `-native`, `-link`, `-rt`, `-flash`, `-emit` | `qz build`, sim image | T22, IC-IO | 0.1 | T22 (stages S1 and S2 up to the skeleton and Blinky images need only T07: they read hand-written `LIR@1`) |
| T24 | `lithos-sim` | `lithos-sim`, host backend, cosim master | IC-SCENARIO, IC-RNG, IC-RECORDS, IC-COSIM, IC-LTI, IC-NET, IC-CARRY, IC-BAND, IC-TIME | 0.1 | T34b, T14, T16b |
| T25 | `lithos-sim-verilator`, `lithos-sim-renode` | backends | T24 shape, IC-COSIM | 0.2 verilator, 0.2 renode | T24 |
| T26 | `gln`, `galena-front`, `galena-ir` | `gln check` | IC-TIR, IC-LEDGER, IC-LTI, IC-FRONTEND | 0.2 | T10 |
| T27 | `hem`, `hematite-*` | `hem check` | IC-TIR, IC-SYM, IC-STRUCT, IC-BAND, IC-LEDGER, IC-MAGNETITE | 0.2 | T10 |
| T28 | `flu`, `fluorite-*` | `flu check` | IC-TIR, IC-NET, IC-CHECK, IC-LEDGER, IC-MAGNETITE | 0.2 | T10 |
| T29 | `feldspar-stats`, `feldspar-net` (`dc_op`, `ac_result`) | producers | IC-PRODUCER, IC-PROFILE | 0.1 | -- |
| T30 | `lithos-conformance`, `conformance/`, `tools/` | corpus, runner, generators | IC-DIAG, every IC | 0.1 | -- (cases are authored from the specs before code exists) |
| T31a | `regolith-time` | IC-TIME | IC-NUM, IC-UNITS, IC-BAND | 0.1 | T03 |
| T31b | `regolith-structured` | IC-STRUCT | IC-NUM, IC-UNITS, IC-BAND | 0.1 | T03 |
| T32 | `regolith-sched`, `regolith-query` | IC-SCHED, IC-QUERY | IC-TIME, IC-BAND, IC-RECORDS-SCHEMA, IC-CARRY | 0.1 | T31a, T33, T05 |
| T33 | `regolith-records`, `regolith-proto` | IC-RECORDS-SCHEMA, IC-PROTO | IC-UNITS, IC-BAND, IC-TIME | 0.1 | T03, T31a |
| T34a | `regolith-rng` | IC-RNG | IC-NUM, IC-HASH, IC-PROFILE (elementary part) | 0.1 | T04, T11e |
| T34b | `regolith-scenario` | IC-SCENARIO | IC-TIME, IC-BAND, IC-CST, IC-RNG | 0.1 | T31a, T08, T34a |
| T35 | `feldspar-cad`, `feldspar-mech`, `feldspar-fea`, `feldspar-tol`, `feldspar-alloc` | hematite producers | IC-PRODUCER, IC-PROFILE | 0.2 (tol, alloc 0.3) | -- |
| T36 | `feldspar-media`, `feldspar-trace`, `feldspar.network.op_point` in `feldspar-net`, `feldspar-cfd` | fluorite producers | IC-PRODUCER, IC-PROFILE, IC-NET | 0.2 (cfd later) | T16b, T14 |
| T37 | `packages/std.*` | std data packages | IC-RECORDS-SCHEMA, IC-MAGNETITE | 0.1 (std.control, std.tables, std.policy.*), 0.2 rest | -- |
| T38 | `feldspar-lti`, `feldspar-linalg`, `feldspar-sym` | quartzite producers | IC-PRODUCER, IC-CHECK, IC-SYM | 0.3 (sym later) | T11b, T12 |
| T39 | `regolith-lsp` | IC-LSP, `<prod> lsp` | IC-CST, IC-TIR, IC-DIAG, IC-FRONTEND | 0.3 | T10 |
| T40 | `design/*.grmb` (authored, N14-L311), `tools/trace_lint.py`, `tools/layer_lint.py`, `tools/ic_lint.py`, `tools/write_lint.py` | architecture graph, the repository lints | every IC | 0.1 | -- |
| T41 | `test-only/lithos-sim-simavr` | AVR backend (CI only) | IC-COSIM | 0.1 (ci-avr) | T24 |
| T42 | `.github/workflows/`, `deny.toml`, release scripts | the CI gates and release job | every task's tests | 0.1 | -- |
| T43 | `examples/` (`bldc_esc`, `tour`, `blinky`), `conformance/lithos/slice_bldc/` | the slice and tour workspaces and their expected outputs | every product spec | 0.1 slice, 0.2 tour | -- |
| T44 | `galena-emit` | `gln build`, SV view, flow | T26, IC-IO | 0.2 | T26 |
| T45 | `cuprite-interchange` | `cup export`, views, interchange | T20, IC-IO | 0.1 | T20 |

A task with `--` in the last column needs no frozen shape; every other task starts when the shapes it names are frozen (14.4.2), not when those tasks are done (decision N14-L219).

## 14.3.3 Tasks

### T01 number model (`regolith-num`)
- Consumes: none. Produces: IC-NUM. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (number model, conversion rules); [quartzite s07](../../quartzite/02_numerics_and_measurement/s07_quantities_and_units.md) and [s11](../../quartzite/02_numerics_and_measurement/s11_compile_time_intervals_tolerances_and_the_engine.md) as consumers.
- Done when: `from_decimal` and `to_shortest_decimal` round-trip in both directions as IC-NUM states on the committed corpus `conformance/profile/decimal_10k.txt` (generated by `tools/gen_decimal.py --seed 1`); `checked_add` refuses unequal pi powers; `round_outward(x, p)` contains `x` (property test); parity suite `parity/num_units` (Python `fractions.Fraction` oracle) at 100 percent equality; `Interval` exposes no `==` (a compile-fail doc test); the rounding entries of `conformance/profile/` are bit-identical on both hosts.

### T02 units and kinds (`regolith-units`)
- Consumes: IC-NUM. Produces: IC-UNITS and `regolith-units/data/units.toml` with its `seeded_from` provenance line. Tier 0.1. Starts after: the column of 14.3.2 (table seeded from the provenance source).
- Read: [4 regolith](../04_regolith/README.md) (units, kinds, the kind lattice); [CANON K22](../registry/CANON.md); [3 Syntax](../03_syntax/README.md) (quantity literals); [quartzite s07](../../quartzite/02_numerics_and_measurement/s07_quantities_and_units.md); [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md) item 1 (kinds a product registers).
- Done when: unit exit for the T02 codes (the units and kinds part of `R252xx` and `R253xx`), among them `R25201 dimensionless_literal`, `R25301 kind_mismatch`, `R25313 unit_unknown`, `R25314 angle_unit_mismatch`; parity `parity/num_units` (`pint` oracle) at 100 percent; kind composition by table only (a missing kind-op row is a refusal, unit-tested).

### T03 bands (`regolith-uncertain`)
- Consumes: IC-NUM, IC-UNITS. Produces: IC-BAND. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (bands, affine engine, statistical view); [CANON K5, K9, K35](../registry/CANON.md); [quartzite s10](../../quartzite/02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/00_intro.md), [s11](../../quartzite/02_numerics_and_measurement/s11_compile_time_intervals_tolerances_and_the_engine.md); [hematite 4](../../hematite/HEMATITE_SPEC.md) (tolerancing as uncertainty).
- Done when: unit exit for the T03 codes (`R254xx`, `R26330 narrow_not_enclosed`, `R26326 fit_escapes_envelope`; `R25409 stat_without_distribution` among them); the containment property holds at 100 percent (every corpus expression evaluated at every vertex of its source box and every point of a pinned 4096-point Philox sample of its interior (seed in the case file) lies in `.wc`); `.stat(3sigma)` coverage within +-0.05 percent on 1e6 Monte Carlo samples; the K5 E1 predicate and the K35 coefficient have unit tests against the hand values of [hematite 15.2](../../hematite/HEMATITE_SPEC_part2.md).

### T04 hashing and canonical JSON (`regolith-hash`)
- Consumes: IC-NUM. Produces: IC-HASH. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [CANON K7, K8](../registry/CANON.md); [4 regolith](../04_regolith/README.md) (carries and hashes); [2.4 Interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (the four hash names).
- Done when: `conformance/lithos/hash/vector_01.json` reproduces byte-for-byte on both hosts; canonical projection property tests (key order, string numbers, removed fields) pass; the canonicaliser does not panic on 1e6 inputs from the pinned seed; the NIST SHA-256 known answers pass.

### T05 carry file and kinds registry (`regolith-carry`)
- Consumes: IC-HASH, IC-STORE. Produces: IC-CARRY, `regolith-carry/data/kinds.toml`. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [2.4 Interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (registry table A = CANON K8 kinds, table B = base kinds); [CANON K1, K8, K21, K36](../registry/CANON.md); [4 regolith](../04_regolith/README.md) (the `.lart` file).
- Done when: unit exit for the T05 codes (`R008xx`; `R00803 kind_unregistered`, `R00810 signature_invalid` among them); `parse(print(c)) == c` and `print(parse(print(c))) == print(c)` for every corpus carry and every carry `parse` accepts out of 1e6 fuzz inputs from the pinned seed; the same two properties for `Lock` over `conformance/lithos/lock/`, and `M00108 lock_conflict_markers` at unit exit; an inline body over 64 KiB is refused; `kinds.toml` holds one row for every kind of registry tables A and B of 2.4 and for every kind the hematite and fluorite specifications emit ([hematite 11.3](../../hematite/HEMATITE_SPEC.md), [fluorite 6.4](../../fluorite/FLUORITE_SPEC_part2.md)).

### T06 blob store (`regolith-store`)
- Consumes: IC-HASH. Produces: IC-STORE. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [CANON K21](../registry/CANON.md); [4 regolith](../04_regolith/README.md); [10 Tools](../10_tools/README.md) (store, `gc`).
- Done when: unit exit for `M00106 store_ref_missing` and `M00118 store_hash_mismatch`; `gc_plan` never lists a member of `pinned` (property test); `tools/write_lint.py` passes on the crate.

### T07 diagnostic registry and printer (`regolith-diag`)
- Consumes: none. Produces: IC-DIAG. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (diagnostic registry); [13 Compiler](../13_compiler/README.md) (text and JSON formats); [CANON K3, K13, K30](../registry/CANON.md); [quartzite s32](../../quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md), [galena 6.13](../../galena/6_13_diagnostics.md), [cuprite 7.18](../../cuprite/7_18_diagnostics.md), [hematite 14](../../hematite/HEMATITE_SPEC_part2.md), [fluorite 7](../../fluorite/FLUORITE_SPEC_part2.md) (the product code tables the registry TOML files are generated from).
- Done when: the registry TOML of every product letter merges with zero duplicate codes or slugs; the JSON object matches its schema golden; the printer cannot emit a bare code (property test); no registry row has an empty message template or fix-it (`tools/registry_fill.py` applied, lithos 4.11); `tools/codes_lint.py` passes over `docs/spec/`; the JSON golden carries `emitter` and `witness`.

### T08 lexer, lossless CST, `fmt` (`regolith-syntax`)
- Consumes: IC-UNITS. Produces: IC-LEX, IC-CST. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [3 Syntax](../03_syntax/README.md); [CANON K15, K34](../registry/CANON.md); [quartzite s02](../../quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/00_intro.md).
- Done when: unit exit for the T08 codes (`R101xx`, `R102xx`; `R10201 syntax_unexpected` among them); `print(parse(lex(b))) == b` on every source file under `examples/` and `conformance/` and on 1e6 fuzz inputs from the pinned seed; `fmt(parse(lex(fmt(parse(lex(b)))))) == fmt(parse(lex(b)))` on the same files with the merged word table; `merge_words` returns `Err` on a colliding pair without a homonym row.

### T09 AST, word classes, semantic hash, front-end registration (`regolith-syntax`)
- Consumes: IC-CST. Produces: IC-AST, IC-FRONTEND. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [3 Syntax](../03_syntax/README.md); [13 Compiler](../13_compiler/README.md) (stage 1, front-end registration); [CANON K7, K15, K34](../registry/CANON.md); [2.4 Interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (hash names).
- Done when: unit exit for the T09 codes (`R103xx`) (`R10317 bracket_as_interval` among them, every retired spelling reported with its fix-it); the semantic-hash vectors `conformance/lithos/hash/semantic_*.json` (normaliser rules of K7, `board.` elision, fully qualified ids) reproduce on both hosts; `register` returns `Err` for a front end whose head word has no grammar or two.

### T10 typed IR (`regolith-tir`)
- Consumes: IC-AST, IC-UNITS, IC-BAND, IC-CARRY, IC-RECORDS-SCHEMA. Produces: IC-TIR. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (type spine); [2.4 Interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (`use` resolution checks); [CANON K7, K23](../registry/CANON.md); [quartzite s03](../../quartzite/01_core_language/s03_basic_types_void_noreturn_integers/00_intro.md) as the fullest consumer.
- Done when: the freeze PR makes the IC-TIR block of 4.10 complete and the `cuprite-front` and `quartzite-front` stubs compile against it; unit exit for the T10 codes (`R20xxx`, the spine part of `R25xxx`, `R260xx`, `R261xx`; `R20201 name_unresolved` among them; (`R26005 carry_stale` batched: one message names every stale import); typing is forward-only (property test: no later form retypes an earlier node).

### T11 numeric profile and checkers (`regolith-elem` T11e, `regolith-profile` T11a, `regolith-checkers` T11b)
- Consumes: IC-NUM, IC-BAND, IC-CARRY. Produces: IC-PROFILE (T11e its elementary part), IC-CHECK. Tier 0.1 (root isolation 0.3). Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (numeric profile, checkers); [CANON K5, K19](../registry/CANON.md); [quartzite s34](../../quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md); [fluorite 4.7](../../fluorite/FLUORITE_SPEC.md) and [CANON K72](../registry/CANON.md) (profile constants fluorite uses).
- Done when: T11e: [`elementary_vector_01.json`](../04_regolith/vectors/elementary_vector_01.json) and the quantile entries of `conformance/profile/` reproduce bit-identically on both hosts; every enclosure is outward (property test over the corpus at the pinned seed); no member calls a platform `libm`; `regolith-uncertain` and `regolith-rng` hold no private copy of an elementary member (`tools/ic_lint.py` fails on a second definition). T11a: `conformance/profile/` output is bit-identical on both hosts (gate 5); unit exit for `T50805 lowering_field_missing`; no member calls a platform `libm` (a symbol lint on the built crate). T11b: each checker returns `Verified`, `Unverified` and `Refuted` on its three corpus inputs under `conformance/profile/checkers/`; the interval solve meets its pinned iteration count on the corpus (`R26334 proof_recheck_failed` is T15's: `rederive` prints it).

### T12 symbolic toolbox (`regolith-sym`)
- Consumes: IC-NUM, IC-UNITS, IC-BAND. Produces: IC-SYM. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (`sym`); [quartzite s40](../../quartzite/07_systems_and_kernel/s40_derived_linearization/00_intro.md); [hematite 9, 11.6](../../hematite/HEMATITE_SPEC.md) (`Dynamics@1`).
- Done when: parity `parity/sym` (SymPy oracle; pendulum, cart-pole, two-link arm, PMSM dq model) at 100 percent (`same_tree` after canonicalisation, or interval containment of the oracle Jacobian at 1000 points); unit exit for `R26339 dynamics_algebraic_loop` and `R26340 sym_fuel_exceeded`; the residual containment property holds on 1000 seeded points per corpus system.

### T13 LTI and transforms (`regolith-lti`)
- Consumes: IC-SYM, IC-PROFILE, IC-STRUCT. Produces: IC-LTI. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (`lti`, transform definitions); [quartzite s34](../../quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md); [CANON K4](../registry/CANON.md) (the `discrete_plant` view); [galena 6.5](../../galena/6_5_protocols_waves_properties.md) as the view's reader.
- Done when: parity `parity/lti` (python-control and scipy.signal) at 100 percent containment and nominal within 1e-9 relative; unit exit for `R25305 tf_domain_mismatch` and `R25307 sample_period_mismatch`.

### T14 networks (`regolith-network`)
- Consumes: IC-PROFILE, IC-BAND. Produces: IC-NET. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (`network`); [cuprite 7.13](../../cuprite/7_13_spice_as_producer.md); [fluorite 2.4](../../fluorite/FLUORITE_SPEC.md) (thermal nets on `network<Thermal>`); [quartzite s36](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md) (36.3).
- Done when: parity `parity/network` (ngspice AC sweep and `.op`) at 100 percent containment; `add_element` with a node of another kind returns `Err` (unit test; the stage-2 code that prints it is in the T10 list).

### T15 obligations and the ledger join (`regolith-obligation`)
- Consumes: IC-CARRY, IC-BAND, IC-DIAG, IC-AST, IC-TIR, IC-CHECK. Produces: IC-LEDGER. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (obligation spine, grades, ledger); [2 Boundaries](../02_boundaries/README.md), [2.6 Cross-product flows](../02_boundaries/2_6_cross_product_flows.md); [CANON K1, K3, K5, K8-K12, K17, K20, K32-K37](../registry/CANON.md).
- Done when: unit exit for the T15 codes (`R262xx`, `R263xx` except those 14.3.6 gives to T03, T12, T19 and T23; `R26205 carry_cycle`, `R26334 proof_recheck_failed`, `R26338 dynamics_hand_unlinked`, `R26301 export_unproved`, `R26302 export_refuted_or_undergraded`, `R26308 sketch_at_release`, `R26310 proof_stale`, `R26324 eps_unaccounted`, `R26331 fit_serials_short`, `R26332 fit_unpinned`, `R26337 computed_from_missing` among them); `join` over a records fixture (NDJSON `claim_row` and `proof` records under `crates/regolith/regolith-obligation/tests/fixtures/`) emits each 0.1 absence code with emitter `kernel(ledger_join)` (`C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`); `H52402 part_temp_unproved` and `F50608 speed_sync_unproved` the same way at 0.2; `grade` returns the grade and cause the slice pins for every out_1 row, and `join` over the slice's record fixtures yields the ledger rows of outputs 3 and 4 (the printed outputs are T19b's).

### T16 wire schemas (`lithos-protocol`: T16a records, T16b producer and cosim)
- Consumes: none. Produces: IC-RECORDS, IC-PRODUCER, IC-COSIM. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [13 Compiler](../13_compiler/README.md) (records protocol); [10 Tools](../10_tools/README.md) (producer protocol); [11 Testing](../11_testing/README.md) (cosim wire).
- Done when: T16a: every golden under `crates/lithos/lithos-protocol/tests/golden/` (one or more per record kind) round-trips through serde and validates against `records.schema.json`; the decoder does not panic on 1e6 inputs from the pinned seed; T16b: the same for each producer message and cosim frame; every object carries `"v": 1`.

### T17 single writer (`lithos-io`)
- Consumes: IC-CARRY, IC-STORE. Produces: IC-IO (writer API, lock format, merge driver). Tier 0.1. Starts after: the column of 14.3.2.
- Read: [10 Tools](../10_tools/README.md) (lock file, write protocol, release record, `.view` sidecar); [CANON K21](../registry/CANON.md).
- Done when: unit exit for `M00103 view_hand_edited`, `M00109 lock_busy`, `M00121 not_a_clone`; `tools/write_lint.py` passes on the workspace; the concurrent-writer scenario tests (two writers, advisory lock, temp-and-rename) pass on both hosts; the merge driver resolves every entry of `conformance/lithos/lock/merge/`.

### T18 manifest and packages (`magnetite`)
- Consumes: IC-HASH, IC-DIAG. Produces: IC-MAGNETITE. Tier 0.1. Starts after: the column of 14.3.2 (the manifest grammar is final for edition 0.1).
- Read: [10 Tools](../10_tools/README.md) (manifest `lithos.toml`, packages, keys, `[adapters]`); [CANON K20](../registry/CANON.md).
- Done when: unit exit for the T18 codes (`M00101 lock_mismatch`, `M00113 newer_release_needed` among them); an unknown manifest key prints the nearest names; package hashes resolve offline.

### T19 the `lithos` command (`lithos-cli`)
- Consumes: IC-LEDGER, IC-RECORDS, IC-IO, IC-MAGNETITE, IC-PRODUCER. Produces: the `lithos` binary. Tier 0.1 (core verbs, `test --level sim`, `identify`), 0.2 (evidence verbs). Starts after: the column of 14.3.2.
- Read: [10 Tools](../10_tools/README.md) (verbs by tier, exit classes, release record, CI recipe); [13 Compiler](../13_compiler/README.md) (records protocol); [2 Boundaries](../02_boundaries/README.md); [1.6 Bringing a project in](../01_overview/1_6_bringing_a_project_in.md).
- Done when: T19a: the runner passes one `full` kernel case end to end (`conformance/lithos/R10201_syntax_unexpected/`, in `.cup`) through `lithos check --format json` and exits by the code's class (checkpoint 0). T19b: integration exit: every `full` case of a 0.1 code passes through the runner (gate 4); `lithos gc` fills `pinned` from every spent set and retire row; `R26204 proof_hand_written` at unit exit; the scheduling loop settles slice 1, and out_1 with and without a `.lithos/` directory from an earlier run gives identical records (10.1 Scheduling, decision N14-L23) and `R26206 schedule_unsettled` has a passing case; the run cache holds every proof and published carry and git shows no change under `derived/` after a plain `check`; unit exit for the T19 codes (`M001xx`, `T503xx`, `P002xx` as 14.3.6 assigns them) (`M00115 carry_would_change`, `M00120 engine_missing`, `T50303 bench_ledger_stale_index`, `P00207 adapter_escape` among them); the exit-class scenario tests (classes 0-5 and their order) pass; slice outputs 1-8 print end to end.

### T20 cuprite compiler (`cup`, `cuprite-front`, `cuprite-board`, `cuprite-obligations`)
- Consumes: IC-TIR, IC-NET, IC-LEDGER, IC-RECORDS, IC-FRONTEND. Produces: `cup check`, the carries of [cuprite 7.17](../../cuprite/7_17_carries.md). Tier 0.1. Starts after: the column of 14.3.2.
- Read: [cuprite 7.1](../../cuprite/7_1_thesis.md) to [7.15](../../cuprite/7_15_bring_up_plan.md), [7.17](../../cuprite/7_17_carries.md), [7.18](../../cuprite/7_18_diagnostics.md), [7.19](../../cuprite/7_19_complete_example.md), [7.21](../../cuprite/7_21_v0_cut_and_tiers.md), [7.22](../../cuprite/7_22_decision_index.md), [cards](../../cuprite/cards/CARDS.md); [CANON K2, K3, K4, K6, K14, K31, K37, K61](../registry/CANON.md).
- Done when: every `conformance/cuprite/` case except those owned by T45 passes (the `C1xxxx` tier cases, `C10001 construct_outside_tier` among them; the `C5xxxx` ERC, sense-chain, dead-time, heartbeat, thermal-row and obligation-row cases); the expected-check table of [cuprite 7.19](../../cuprite/7_19_complete_example.md) for `esc_a` reproduces; slice outputs 1, 2 and 6 print their board lines.

### T21 quartzite front (`qz`, `quartzite-front`)
- Consumes: IC-TIR, IC-FRONTEND, IC-CARRY. Produces: `qz` stages 0-2. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [quartzite 00_front](../../quartzite/00_front/README.md) (rules, tiers), [01 core language](../../quartzite/01_core_language/README.md) (s01-s06), [02 numerics](../../quartzite/02_numerics_and_measurement/README.md) (s07-s14), [03 functions and profiles](../../quartzite/03_functions_and_profiles/README.md) (s15-s18), [s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md), [s32](../../quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md) stages 0-2, [s36](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md), [s41](../../quartzite/07_systems_and_kernel/s41_kernel_capability_and_the_memory_model/00_intro.md) (v0 reservations); [CANON K18](../registry/CANON.md).
- Done when: every `conformance/quartzite/` case of stages 0, 1 and 2 passes (`Q0xxxx`, `Q1xxxx`, `Q2xxxx`; `Q00001 tier_profile_feature_not_in_tier` among them); the [s01 complete program](../../quartzite/01_core_language/s01_a_complete_program/00_intro.md) types with its stated numbers.

### T22 quartzite middle (`quartzite-mid`)
- Consumes: T21, IC-LTI, IC-NET, IC-SCHED, IC-QUERY, IC-LEDGER. Produces: stages 3-6, `Proof@1` records. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [s05](../../quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) (PWM and ADC claims), [s12](../../quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/00_intro.md), [s13](../../quartzite/02_numerics_and_measurement/s13_time/00_13_time.md), [04 execution model](../../quartzite/04_execution_model/README.md) (s19-s26), [s30](../../quartzite/05_build_policy_and_semantics/s30_semantic_model.md), [s34](../../quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md), [s35](../../quartzite/07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md), [s39](../../quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/00_39_guarantees_and_assumptions.md), [s40](../../quartzite/07_systems_and_kernel/s40_derived_linearization/00_intro.md); [CANON K2, K6, K9, K10, K16, K25, K29, K37](../registry/CANON.md).
- Done when: every `conformance/quartzite/` case of stages 3-6 passes; the quartzite role cases pass (quartzite as K6a commit owner or prover: `C53701 current_sampled_early`, `C53702 regen_latency`, `C53703 dead_time_short`, `C53807 panic_path_slow`, `C53809 heartbeat_contract_unmet`, `F50607 speed_sync_refuted`, `T20202 commit_point_missing`); slice outputs 1 and 2 print their proof lines.

### T23 quartzite back end and build (`quartzite-lir`, `-obj`, `-mc`, `-native`, `-link`, `-rt`, `-flash`, `-emit`)
- Consumes: T22, IC-IO, IC-LIR, IC-OBJ (decision N14-L399; steps T0 to T4 of the toolchain design note, section 5, tests before code). Built in the stage order S1 to S4 of decision N14-Q228 (S1 `LIR@1` verifier and integer interpreter, S2 `native(thumb)` ARMv7E-M integer code with link, startup and stage 9, S3 soft float, the float operations and ARMv6-M, S4 `native(avr)`; amended by N14-Q233). The contract crates `quartzite-lir` and `quartzite-obj` (N14-L405) depend on no stage of T22, so S1 and the skeleton image of S2 (quartzite 29.5.7) are built and tested from hand-written `LIR@1` before T22 produces a unit; a target whose stage has not exited is `Q00001 tier_profile_feature_not_in_tier`. Produces: `qz build`, image, `build_report`, sim image, `LoweringManifest@1`, `Register@1`, `RegisterSet@1`. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [s24](../../quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md), [s27](../../quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md), [s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md) (stages 7-9), [s39](../../quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/00_39_guarantees_and_assumptions.md); [10 Tools](../10_tools/README.md) (CI recipe); [CANON K19, K20](../registry/CANON.md).
- Done when: every `conformance/quartzite/` case of stages 8 and 9 passes; the `R26311 release_image_mismatch` case passes; the toolchain corpus of quartzite 29.5.7 under `conformance/quartzite/_toolchain/` (`LIR@1` text, one refused unit per rule LV1 to LV15, interpreter traces, the `mc` vectors of MC1 and MC2, link cases, the `e2e` cases with the skeleton first) exists and fails before the code it tests is written, then passes; the double-run gate holds on `LIR@1` text, `Obj@1` records and images; parity `parity/quartzite` (the 11.12 quartzite GCC / Clang and rustc / Zig rows) at 100 percent.

### T24 simulator (`lithos-sim`)
- Consumes: IC-SCENARIO, IC-RNG, IC-RECORDS, IC-COSIM. Produces: `lithos-sim`, the `host` backend, the cosim master, `TestResult@2`, `Trace@1`. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [11 Testing](../11_testing/README.md); [quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) and [s36.8](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/02_36_8_boundary_the_simulator_and_scenarios.md); [CANON K12, K16, K19, K26](../registry/CANON.md).
- Done when: unit exit for the T24 codes (the sim-level `T5xxxx`; the grammar codes are T34b's) (`T50202 level_not_satisfied`, `T50404 residual_open_at_level`, `T50405 fidelity_requirement_unmet` among them); one seed run twice on one host gives a byte-identical `TestResult@2` and `Trace@1`, on each gated host, and the same verdict on both (an engine run is reproducible per platform, 13.10); slice output 5 prints.

### T25 external simulator adapters (`lithos-sim-verilator`, `lithos-sim-renode`)
- Consumes: the T24 shape, IC-COSIM, the `[engines]` pins. Produces: the `verilator` (0.2), `renode` (0.2) and `target(<mcu>)` (0.2; the PIL runner over the debug-probe driver, lithos 10.3) backends. Starts after: the column of 14.3.2.
- Read: [11 Testing](../11_testing/README.md) (backends, harness boundary); [10 Tools](../10_tools/README.md) (`[engines]`); [CANON K20](../registry/CANON.md).
- Done when: the 11.12 quartzite Renode row passes; the Verilator parity corpus (a test-only oracle, decision GA-55) agrees with the `galena` evaluator.

### T26 galena compiler front and IR (`gln`, `galena-front`, `galena-ir`)
- Consumes: IC-TIR, IC-LEDGER, IC-LTI, IC-FRONTEND. Produces: `gln check`, `Interface@1`, `regmap`, `io_timing`, `clock_demands`, proofs. Tier 0.2. Starts after: the column of 14.3.2.
- Read: [galena 6.1](../../galena/6_1_thesis.md) to [6.8](../../galena/6_8_register_map.md), [6.10](../../galena/6_10_imports_and_exports.md) to [6.16](../../galena/6_16_decision_index.md), [cards](../../galena/cards/CARDS.md); [CANON K2, K4, K6, K25, K27, K37](../registry/CANON.md).
- Done when: every `conformance/galena/` case except those owned by T44 passes; the galena role cases pass (galena as K6a commit owner: `C53701 current_sampled_early`, `C53703 dead_time_short`, `C53807 panic_path_slow`, and `G70301 safe_off_unproved`, `T20202 commit_point_missing`); [galena 6.11](../../galena/6_11_complete_program.md) checks with its stated results.

### T27 hematite compiler (`hem`, `hematite-*`)
- Consumes: IC-TIR, IC-SYM, IC-STRUCT, IC-BAND, IC-LEDGER, IC-MAGNETITE. Produces: `hem check`, `Conductances@1`, `MechIntent@1`, `Dynamics@1`, `Joint@1`, `part_temp` rows, views. Tier 0.2. Starts after: the column of 14.3.2.
- Read: [hematite 0-12](../../hematite/HEMATITE_SPEC.md), [13-15](../../hematite/HEMATITE_SPEC_part2.md), [16-19 and appendices](../../hematite/HEMATITE_SPEC_part3.md), [cards](../../hematite/cards/CARDS.md); [CANON K38-K48](../registry/CANON.md).
- Done when: every `conformance/hematite/` case passes, except producer-acceptance cases owned jointly with T35; the expected reports of [hematite 15.1-15.6](../../hematite/HEMATITE_SPEC_part2.md) reproduce; the producer-free rows of the [hematite 17](../../hematite/HEMATITE_SPEC_part3.md) parity plan pass (ISO 286, stacks, fits at temperature, lug, buckling, fatigue, heat-path conductance, `hil_debt`).

### T28 fluorite compiler (`flu`, `fluorite-*`)
- Consumes: IC-TIR, IC-NET, IC-CHECK, IC-LEDGER, IC-MAGNETITE. Produces: `flu check`, `Proof@1 thermal_intent`, `ThermalResult@1`, `SurgeCases@1`, `PressureEnvelope@1`, `Instruments@1`, `Dynamics@1`, views. Tier 0.2 (thermal-only tier first). Starts after: the column of 14.3.2.
- Read: [fluorite 0-4](../../fluorite/FLUORITE_SPEC.md), [5-8](../../fluorite/FLUORITE_SPEC_part2.md), [9-13 and appendices](../../fluorite/FLUORITE_SPEC_part3.md), [cards](../../fluorite/cards/CARDS.md); [CANON K60-K72](../registry/CANON.md).
- Done when: every `conformance/fluorite/` case passes, except producer cases owned jointly with T36; the reports of [fluorite 8.1-8.5](../../fluorite/FLUORITE_SPEC_part2.md) reproduce; the producer-free rows of the [fluorite 10](../../fluorite/FLUORITE_SPEC_part3.md) parity plan pass (hand calculations, Joukowsky, epsilon-NTU, interval linear solve).

### T29 statistics and network producers (`feldspar-stats`, `feldspar-net`)
- Consumes: IC-PRODUCER, IC-PROFILE. Produces: `feldspar.stats.fit`, `feldspar.network.dc_op`, `feldspar.network.ac_result`. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [10 Tools](../10_tools/README.md) (producer protocol, feldspar, identification); [CANON K5, K17](../registry/CANON.md); [cuprite 7.13](../../cuprite/7_13_spice_as_producer.md).
- Done when: every producer passes the double-run gate (byte-identical bodies); `Fit@1` carries pass the K5 E1 recheck; slice output 6 prints; the `P00101 producer_input_unsupported` case passes.

### T30 conformance corpus, runner and generators (`lithos-conformance`, `conformance/`, `tools/`)
- Consumes: IC-DIAG, every IC. Produces: the corpus, the runner, `tools/conformance_lint.py`, `tools/codes_lint.py`, `tools/codes_index.py`, `tools/cards.py`. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [14.1.7](14_1_repo_and_crates.md#1417-conformance-tree-ip-4); [11 Testing](../11_testing/README.md); every product `cards/CARDS.md`.
- Done when: `tools/conformance_lint.py` reports a case directory for every registered code, `full` for every code a card stanza or a slice output names and a generated stub (`tools/case_stub.py`) otherwise; T30a: the runner reproduces the Runner rule of 11.11 for `kind = "diagnostic"` on a self-test corpus run against a fake `lithos` (a wrong `at`, a missing witness field, an extra `error` and a wrong exit class each fail; a `stub` reports `uncased`); `tools/code_owner.py` regenerates `code_owner.tsv` and leaves no code without an owner. T30b: every kernel code a 0.1 slice output or card names has a `full` case in `.cup` or `.qz`; `tools/codes_index.py` regenerates the code index byte-identically to [CODES.md](../../CODES.md).

### T31 time and structured values (`regolith-time` T31a, `regolith-structured` T31b)
- Consumes: IC-NUM, IC-UNITS, IC-BAND. Produces: IC-TIME, IC-STRUCT. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (time, structured values, frames); [quartzite s13](../../quartzite/02_numerics_and_measurement/s13_time/00_13_time.md), [s14](../../quartzite/02_numerics_and_measurement/s14_vectors_matrices_and_groups.md); [hematite 3.1](../../hematite/HEMATITE_SPEC.md) (frames and poses).
- Done when: T31a: serial-number ordering of `Ticks` passes its wrap property test; unit exit for `R25216 epoch_mismatch`. T31b: the frame forest refuses a cycle; `Mat` refuses a row or column unit mismatch; unit exit for `R25308 frame_mismatch`.

### T32 scheduling and queries (`regolith-sched`, `regolith-query`)
- Consumes: IC-TIME, IC-BAND, IC-RECORDS-SCHEMA. Produces: IC-SCHED, IC-QUERY. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md); [quartzite s21](../../quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md), [s24](../../quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md), [s35](../../quartzite/07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md); [CANON K37](../registry/CANON.md) (`hb_jitter` reads `response_time`).
- Done when: the RTA, ceiling and data-age numbers of the [s01 complete program](../../quartzite/01_core_language/s01_a_complete_program/00_intro.md) reproduce; RTA is bounded by the deadline on the corpus (no unbounded iteration); `select` is total (fuzz: no panic, no non-termination).

### T33 record schemas and protocol records (`regolith-records`, `regolith-proto`)
- Consumes: IC-UNITS, IC-TIME. Produces: IC-RECORDS-SCHEMA, IC-PROTO. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [4 regolith](../04_regolith/README.md) (records); [CANON K5, K10, K31, K39](../registry/CANON.md); [cuprite 7.6](../../cuprite/7_6_interface_protos.md); [hematite 12](../../hematite/HEMATITE_SPEC.md) (`Material@1`); [fluorite 2.5, 2.6](../../fluorite/FLUORITE_SPEC.md) (boundary record, media).
- Done when: unit exit for the T33 codes (`R25901 temperature_not_covered` to `R25903 row_without_source`, `R10319 proto_layer_foreign`, `R10320 wave_lanes_ragged`; `R25901 temperature_not_covered`, `R25903 row_without_source` among them); every schema named by a product spec validates its examples.

### T34 scenarios and RNG (`regolith-rng` T34a, `regolith-scenario` T34b)
- Consumes: IC-TIME, IC-BAND, IC-AST. Produces: IC-SCENARIO, IC-RNG. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [11 Testing](../11_testing/README.md) (test form, levels, scenario vocabulary, fault registry); [CANON K12, K16](../registry/CANON.md).
- Done when: T34a: Philox4x32-10 matches the published Random123 known-answer vectors; stream ids are stable under reordering of unrelated streams (property test). T34b: unit exit for the T34 codes (the `T1xxxx` and `T2xxxx` grammar codes, `R26611 evidence_below_proved` to `R26615 expect_unbounded`).

### T35 hematite producers (`feldspar-cad`, `feldspar-mech`, `feldspar-fea`, `feldspar-tol`, `feldspar-alloc`)
- Consumes: IC-PRODUCER, IC-PROFILE. Produces: `Body@1`, `MassProps@1`, `Dynamics@1` (`feldspar.mech.eom`), `FeaResult@1`; at 0.3 `TolResult@1`, `Allocation@1`. Tier 0.2 (tol, alloc 0.3). Starts after: the column of 14.3.2.
- Read: [hematite 3.4, 7.10, 8, 11](../../hematite/HEMATITE_SPEC.md), [hematite 17, 18](../../hematite/HEMATITE_SPEC_part3.md); [CANON K40, K41](../registry/CANON.md); [10 Tools](../10_tools/README.md) (producer protocol).
- Done when: the `Body@1` binding parity (30 parts x 3 exporters x 4 edits; bound sets identical; every moved datum `H50801 datum_unbound`) passes; the `H51001 fea_unbalanced` and `H51002 fea_convergence_missing` cases pass; every producer passes the double-run gate for one engine version.

### T36 fluorite producers (`feldspar-media`, `feldspar-trace`, `feldspar.network.op_point`, `feldspar-cfd`)
- Consumes: IC-PRODUCER, IC-PROFILE, IC-NET. Produces: `PropertyEnvelope@1`, `NetworkOp@1`, `Trace@1` transients. Tier 0.2 (cfd later). Starts after: the column of 14.3.2.
- Read: [fluorite 2.6, 3.8, 4.6](../../fluorite/FLUORITE_SPEC.md), [fluorite 10, 11](../../fluorite/FLUORITE_SPEC_part3.md); [CANON K66, K67](../registry/CANON.md).
- Done when: parity `parity/fluorite` CoolProp inclusion at 100 percent of grid corners and seeded points, pandapipes inclusion at `wc`; the case `F50605 trace_discretisation_unconverged` passes; double-run gate.

### T37 std data packages (`packages/std.*`)
- Consumes: IC-RECORDS-SCHEMA, IC-MAGNETITE. Produces: the packages of [14.1.6](14_1_repo_and_crates.md#1416-std-data-packages). Tier 0.1 (`std.control`, `std.tables`, `std.policy.*`, `std.materials` schema), 0.2 (the rest). Starts after: the column of 14.3.2.
- Read: [14.1.6](14_1_repo_and_crates.md#1416-std-data-packages); [CANON K28, K39, K48](../registry/CANON.md); [hematite 12](../../hematite/HEMATITE_SPEC.md); [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md) item 11.
- Done when: every row carries `source` (the `R25903 row_without_source` case passes and no shipped row triggers it); package hashes pin in `lithos.lock`.

### T38 quartzite producers (`feldspar-lti`, `feldspar-linalg`, `feldspar-sym`)
- Consumes: IC-PRODUCER, IC-CHECK, IC-SYM. Produces: eigenvalue, Riccati, gain, Lyapunov, root and filter producers (0.3); condition-number producer (0.3); heuristic symbolic producer (later). Starts after: the column of 14.3.2.
- Read: [quartzite s34](../../quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/00_intro.md), [s09](../../quartzite/02_numerics_and_measurement/s09_floats.md), [s36 cards](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/01_36_6_cards.md).
- Done when: every result is rechecked by a `regolith-checkers` certificate on the corpus; the `R26601 unchecked_in_const` case passes when `feldspar-sym` ships.

### T39 language server (`regolith-lsp`)
- Consumes: IC-CST, IC-TIR, IC-DIAG. Produces: IC-LSP and `<prod> lsp`. Tier 0.3. Starts after: the column of 14.3.2.
- Read: [13 Compiler](../13_compiler/README.md) (editor surface, caching).
- Done when: diagnostics published over the LSP are identical to the `--format json` stream on every conformance case; caches are output-invisible (deleting them changes no published byte).

### T40 architecture graph (`design/`, `tools/arch_to_grmb.py`, `tools/trace_lint.py`, `tools/layer_lint.py`)
- Consumes: every IC. Produces: the authored `design/*.grmb` models (decision N14-L311). Tier 0.1. Starts after: the column of 14.3.2.
- Read: [14.7.6](14_7_licensing_and_docs.md#1476-frob-and-grimble); [14.2](14_2_dependency_dag_and_layers.md).
- Done when: every crate, flow and IC block has an `arch:<name>` anchor; `tools/trace_lint.py` prints the (rule, IC block, conformance case) triple for every IC block with no gap; `tools/layer_lint.py` reads the `crate-graph` fence of 14.2.2 by its stated format, enforces rules R-a, R-b, R-d, R-e, prints the `crate-layers` fence (`--print`) and compares a design model's crate nodes and edges with the fence (`--model`); `tools/ic_lint.py` and `tools/write_lint.py` (R-c) each have a self-test with one passing and one failing fixture and pass on the repository.

### T41 AVR test harness (`test-only/lithos-sim-simavr`, GPL-3.0-or-later)
- Consumes: IC-COSIM. Produces: the `ci-avr` backend. Never a release artifact. Starts after: the column of 14.3.2.
- Read: [11 Testing](../11_testing/README.md) (harness boundary); [quartzite 00_front](../../quartzite/00_front/README.md) (the v0 AVR subset); [s36.8](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/02_36_8_boundary_the_simulator_and_scenarios.md); [14.7.3](14_7_licensing_and_docs.md#1473-gpl-isolation-mechanics).
- Done when: `ci-avr` runs the v0 AVR corpus green; the root-lock grep gate and `cargo deny` stay green with the adapter present in the tree.

### T42 CI and release engineering (`.github/workflows/`, `deny.toml`, release scripts)
- Consumes: every task's tests. Produces: gates 1-11 on both hosts, the release job, the archive list. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [14.6.5](14_6_release_plan_and_versioning.md#1465-ci-gates); [10 Tools](../10_tools/README.md) (CI recipe, archive list).
- Done when: every gate of 14.6.5 is wired and blocks as stated; a release dry run of the slice produces the full archive per selector.

### T43 example workspaces and the slice expectations (`examples/`, `conformance/lithos/slice_bldc/`)
- Consumes: every product spec. Produces: `examples/bldc_esc` (with its adopted fixture carry and bench stubs), `examples/blinky`, `examples/tour`, and the `conformance/lithos/slice_bldc/` cases of out_1 to out_7 (14.5.6). Tier 0.1 (slice), 0.2 (tour). Starts after: the column of 14.3.2.
- Read: [14.5](14_5_first_vertical_slice.md); [cuprite 7.19](../../cuprite/7_19_complete_example.md); [galena 6.11](../../galena/6_11_complete_program.md); [hematite 15.5, 15.6](../../hematite/HEMATITE_SPEC_part2.md); [fluorite 8.2](../../fluorite/FLUORITE_SPEC_part2.md); [1.3 Tour](../01_overview/1_3_tour.md).
- Done when: the eight slice expectations exist and are reviewed against the specs before any compiler runs; at 0.1 they pass; at 0.2 the tour expectations pass.

### T44 galena back end (`galena-emit`)
- Consumes: T26, IC-IO. Produces: `gln build`, the SV view, constraints, `rtl_netlist`, `impl_result`, the bitstream blob. Tier 0.2. Starts after: the column of 14.3.2.
- Read: [galena 6.9](../../galena/6_9_build_report_and_ledger.md), [6.10](../../galena/6_10_imports_and_exports.md), [6.11](../../galena/6_11_complete_program.md), [6.15](../../galena/6_15_v0_cut_and_tiers.md); [10 Tools](../10_tools/README.md) (release recipe, `H_bit`).
- Done when: the galena emit and flow cases pass; emitted SV compiles clean under Verilator `-Wall` and iverilog `-g2012` (a lint on emitted SV is a lithos defect); SV emission passes the double-run gate; the 6.11 program builds through the pinned Yosys, nextpnr and ecppack.

### T45 cuprite interchange (`cuprite-interchange`)
- Consumes: T20, IC-IO. Produces: `cup export kicad` (netlist `(version "E")`, the UUID link and the kept-reference map of cuprite 7.20), `cup check --compare kicad:<path>`, the first-party read-only `.kicad_pcb` reader and the layout comparison (cuprite 7.20: `C53603 layout_netlist_mismatch`, `C53604 mech_layout_mismatch`, `C53605 layout_format_unsupported`) with the KiCad parity corpus for every covered file version (8.0, 9.0, 10.0), views, the manufacturing hand-off records. Tier 0.1. Starts after: the column of 14.3.2.
- Read: [cuprite 7.16](../../cuprite/7_16_views.md), [7.20](../../cuprite/7_20_interchange.md), [7.20a](../../cuprite/7_20a_manufacturing_handoff.md), [7.22](../../cuprite/7_22_decision_index.md).
- Done when: parity `parity/cuprite` passes at 100 percent on every KiCad series of the cuprite 7.20 version table (8.0, 9.0, 10.0); the coverage table (`conformance/parity/cuprite/kicad_coverage.tsv`, cuprite 7.20) maps each KiCad 10.0 ERC and DRC violation class to a cuprite code, to KiCad's own DRC (cuprite 7.20a) or to a stated non-goal; the interchange and view cases pass.

## 14.3.4 Coverage matrix: every spec section family has an owner

A family is owned by the task that implements it; "read" tasks consume it. Informative sections (rationale, tours) are owned by T43 (worked examples) or by the documentation set (T30).

| Spec family | Owner task(s) |
|---|---|
| lithos 1 Overview ([1.1](../01_overview/1_1_family.md)-[1.6](../01_overview/1_6_bringing_a_project_in.md)) | informative; tiers enforced by T42 (release scope), tour by T43, 1.6 by T19 |
| lithos 2 Boundaries: [2.2 ownership](../02_boundaries/2_2_ownership_table.md), [2.4 interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (kinds registry, edge table) | T05 (registry), T15 (edges, join), T19 |
| lithos 2: [2.6 flows](../02_boundaries/2_6_cross_product_flows.md), [2.7 forbidden patterns](../02_boundaries/2_7_forbidden_patterns.md) | T15 (join refusals), T40 (layer lint for forbidden links) |
| lithos 3 Syntax ([README](../03_syntax/README.md)) | T08, T09 |
| lithos 4 regolith ([README](../04_regolith/README.md)): numbers, units, bands, spine, sym, lti, network, profile, checkers, carries, store, obligations, diagnostics, records, time, sched, query, scenario, rng | T01-T07, T10-T15, T31-T34 |
| lithos 10 Tools ([README](../10_tools/README.md)): CLI, manifest, lock, release record, exit classes, CI recipe, producers, simulator | T16-T19, T24, T25, T29, T42 |
| lithos 11 Testing ([README](../11_testing/README.md)): levels, scenarios, bench, conformance, parity, gates | T24, T30, T34, T42 |
| lithos 13 Compiler ([README](../13_compiler/README.md)): stages, records protocol, determinism, caching, diagnostics, editor | T09, T10, T16, T07, T39; product stages T20-T23, T26-T28, T44 |
| lithos 14 Implementation plan | T40 (architecture graph), T42 (gates) |
| CANON K1 subjects, K7 read checks, K8 registry and hashing | T05, T09, T04 |
| CANON K2 window, K6 commit owner and dead time, K37 panic path | T20 (rows), T22 and T26 (provers) |
| CANON K3 code ownership, K13 prefixes, K30 numbering | T07, T15, T30 |
| CANON K4 edge table, K36 cycle check, K32 staleness, K33 re-derivation | T15 |
| CANON K5 kernel homes, K9-K12 terms and retire, K17 serials, K35 debt | T03, T15, T29 |
| CANON K14 worked rate and part | T43 |
| CANON K15 interval spelling, K34 term grammar | T08, T09, T15 |
| CANON K16 PIL posture, K19 b2b and floats, K26 FPGA-HIL (v0.5) | T24, T22, T23 |
| CANON K18 quartzite v0 rungs, K29 loop bounds | T21, T22 |
| CANON K20 engine hash, K21 store | T19, T25, T06, T17 |
| CANON K22 unit table, K23 snapshot port rule, K24 decision record, K31 facet import | T02, T10, T30, T20 |
| CANON K25 commit coherence, K27 galena numerics | T22, T26 |
| CANON K28 std.control, K48 std.mech | T37 (spec), T23 (impl) |
| CANON K38-K47 hematite rows | T27, T35 |
| CANON K60-K72 fluorite rows | T28, T36 |
| quartzite [00_front](../../quartzite/00_front/README.md), s01-s18 | T21 (s05 claims, s12 sensors, s13 time: T22) |
| quartzite s19-s26, s30, s34, s35, s39, s40, s41 | T22 (s24, s39: with T23) |
| quartzite s27, s29 stages 7-9 | T23 |
| quartzite s28, s36.8 | T24 |
| quartzite [s31](../../quartzite/05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md), [s33](../../quartzite/05_build_policy_and_semantics/s33_decision_index.md) (scope cuts, decision index), s36, s37, s38, appendices | informative; s31 scope cuts enforced by the tier gates of T21 |
| quartzite s32 codes, cards | T07 (registry), T30 (cases) |
| galena 6.1-6.8, 6.10, 6.12-6.16 | T26 |
| galena 6.9, 6.11 build path, 6.15 flow rows | T44 |
| cuprite 7.1-7.15, 7.17-7.19, 7.21, 7.22 | T20 |
| cuprite 7.16, 7.20, 7.20a | T45 |
| hematite 0-16 | T27; 3.4, 7.10, 8.4 producer halves: T35 |
| hematite 17 parity, 18 implementation notes | T27, T35 |
| fluorite 0-9 | T28; 2.6 media, 3.8 surge traces, 4.6 producer sources: T36 |
| fluorite 10 parity, 11 implementation notes | T28, T36 |
| every product `cards/` | T30 (case corpus), the product task (passing) |

## 14.3.5 Critical path (U-D37)

```
T07 diag -> T16a records -> T30a runner -> T08 lex/CST -> skeleton (T18a, T20a, T19a): one case green end to end (checkpoint 0)
T01 num -> T02 units -> T03 uncertain -> T08 lex/CST -> T09 AST -> T10 TIR -> T20 cup (netlist, sense chains, Obligation@1 rows, DutyMaxAllowed@1)
T01 num -> T11e elem -> T03 uncertain, T34a rng
                                \-> T04 hash -> T05 carry -> T15 ledger join -> T19 lithos check -> slice outputs 1-8
T21 -> T22 -> T23 qz (settle_window, dead_time and panic_path proofs, Register@1 exports)   joins at T19
T29 feldspar-stats + T24 lithos-sim host                                                    join at T19 for identify (out 6) and sim (out 5)
```

The longest chain is num, units, uncertain, syntax, TIR, cup, ledger join, CLI: about eight sequential shape freezes. T10's freeze PR completes the IC-TIR block, and T20-T28 start against that stub. A solo implementer needs 31 tasks before slice 1 prints, because the chain's tasks consume the contracts of sixteen others (the Starts after column of 14.3.2). The order (decision N14-L219): T40 and T42 (scaffold, the lints, gates 1 and 3), T07, T16a, T30a, T01, T04, T02, T08, then T18a, T20a and T19a together (the walking skeleton); T11e, T34a, T03, T06, T05, T31a, T31b, T33, T09, T10, T11a, T12, T13, T14, T11b, T32, T34b, T15, T17, T18b, T37 (the 0.1 packages), T20b, T21, T22, T23, T16b, T24, T29, T19b, T45, with T30b and T43 written alongside from the first day; T25, T41 and the rest of T42 follow slice 1 (risk IR-13, 14.8). Three checkpoints come before slice 1: checkpoint 0, after the skeleton, one kernel case passes through the runner on both hosts; checkpoint A, after T20b, `cup check` prints the published rows of `esc_a` with every obligation open; checkpoint B, after T23 and T19, out_1 to out_4 print on one host. No calendar is promised. The planning figure is 37 to 56 engineer-months to checkpoint B for one experienced compiler engineer (the 31 task ids of the order above, a split task counted once, plus 6 counted double, T03, T10, T20, T21, T22 and T23, at one to one and a half months a unit; T30 and T43, written alongside, are extra); it is an estimate, to be replaced by measured task times after T05: the lead records the actual time of T01-T05 in this section and rescales the rest by the ratio. If the rescaled figure exceeds the staffing, scope is cut in this order: `regolith-sym` down to what `regolith-lti` calls (the slice already adopts a fixture rotor), T45, and the `full` cases of codes no slice output raises (they stay stubs, 11.11).

Every step of this order passes the stage gates of [14.3.7](#1437-stage-gates-and-the-ordered-plan) in sequence (spec closed, conformance tests, design models verified, then code); the order says which task goes next, the gates say when its code may land. Crates built before their gates are brought back through them by the retrofit of [14.3.8](#1438-checkpoint-0-retrofit-of-the-crates-already-built) before checkpoint 0.

## 14.3.6 Code ownership

`docs/spec/lithos/registry/code_owner.tsv` (columns `code`, `slug`, `task`, `crate`) is generated by `tools/code_owner.py` from [CODES.md](../../CODES.md), the defaults below and the overrides below; gate 1 fails when it is stale or a code has no owner. `tools/conformance_lint.py --task Tnn` prints a task's rows.

| Codes | Task (crate) |
|---|---|
| `R008xx` | T05 (`regolith-carry`) |
| `R101xx`, `R102xx` | T08 (`regolith-syntax`) |
| `R103xx` | T09 (`regolith-syntax`) |
| `R20xxx`; `R25xxx` not listed below; `R260xx`, `R261xx` | T10 (`regolith-tir`) |
| `R252xx`, `R253xx` | T02 (`regolith-units`) |
| `R254xx` | T03 (`regolith-uncertain`) |
| `R259xx` | T33 (`regolith-records`) |
| `R262xx`, `R263xx`, `R266xx` | T15 (`regolith-obligation`) |
| `T1xxxx`, `T2xxxx` | T34b (`regolith-scenario`) |
| `T5xxxx` | T24 (`lithos-sim`) |
| `M001xx`, `P002xx`, `T503xx` | T19 (`lithos-cli`) |
| `P001xx` | T29 (the producer packs) |
| `Q0xxxx`-`Q2xxxx`; `Q3xxxx`-`Q6xxxx`; `Q7xxxx`-`Q9xxxx` | T21; T22; T23 |
| `Gxxxxx` | T26; the emit and flow codes T44 |
| `Cxxxxx` | T20; the interchange and view codes T45 |
| `Hxxxxx`; `Fxxxxx` | T27; T28 |

Overrides (a row here wins over a default):

| Code | Task | Why |
|---|---|---|
| `R25216 epoch_mismatch` | T31a | raised by `regolith_time::before` |
| `R25305 tf_domain_mismatch`, `R25307 sample_period_mismatch` | T13 | raised by `regolith-lti` |
| `R25308 frame_mismatch` | T31b | raised by `FrameForest::path` |
| `R25904 waiver_expired` to `R25906 waiver_binding_changed` | T15 | waivers are `regolith-obligation` |
| `R26330 narrow_not_enclosed`, `R26326 fit_escapes_envelope` | T03 | the predicate is `narrows_ok` |
| `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded` | T12 | raised by `regolith-sym` |
| `R26611 evidence_below_proved` to `R26615 expect_unbounded` | T34b | raised by `parse_test` |
| `R26204 proof_hand_written`, `R26206 schedule_unsettled` | T19 | the tree scan and the scheduling loop are the CLI's |
| `R26311 release_image_mismatch` | T23 | the release build |
| `R26345 erasure_violated` | T30 | printed by the runner |
| `R26601 unchecked_in_const` | T38 | |
| `R10319 proto_layer_foreign`, `R10320 wave_lanes_ragged` | T33 | `regolith-proto` |
| `T50805 lowering_field_missing` | T11a | `validate_fp_env` |
| `M00103 view_hand_edited`, `M00109 lock_busy`, `M00121 not_a_clone` | T17 | `lithos-io` |
| `M00108 lock_conflict_markers` | T05 | `Lock::parse` |
| `M00106 store_ref_missing`, `M00118 store_hash_mismatch` | T06 | `regolith-store` |
| `M00101 lock_mismatch`, `M00113 newer_release_needed`, and every manifest, package and key code of 10.2 | T18 | `magnetite` |

## 14.3.7 Stage gates and the ordered plan

A task moves through four gates per interface contract, in this order; a gate is passed when its evidence is bound to the task's ticket. Parallel work runs across tasks whose inputs have passed the gates, never across the gates of one contract: a task may start against a frozen stub (14.3.1), never against an unclosed spec section.

| Gate | Name | Passed when |
|---|---|---|
| G0 | spec closed | The sections on the task's Read line and its IC block (4.10, or 14.4 for a wire or workspace contract) carry no `proposed` decision row and no item left open by an applied row; the last two consecutive review rounds of those sections found no S0 or S1 defect; `tools/gates.py docs/spec` is clean. Evidence: the row ids and the two review files. |
| G1 | conformance tests | Every code the task owns (`code_owner.tsv`) has a case directory, `full` or a generated stub; each case was regenerated after the last decision row touching its code (the row id in its provenance line); the vectors, parity corpora and seeded corpora the done line names exist; `tools/conformance_lint.py --task Tnn` is clean. |
| G2 | design models verified | The task's requirement, IC block and cases form a complete triple under `tools/trace_lint.py`; the design model's node for each owner crate and its edges equal the crate's record in the `crate-graph` fence of [14.2.2](14_2_dependency_dag_and_layers.md#1422-direct-dependencies-the-edges) (`tools/layer_lint.py --model`); the model check reports no error on those nodes (undeclared call edge, cycle, layer claim, capability, contract drift); the shape-freeze PR of [14.4.2](14_4_interface_contracts.md#1442-freezing-and-bumping-a-contract) has landed with its unit-exit tests failing (red). |
| G3 | code | Red to green to refactor: the unit exit of 14.3.1 on both gated hosts; every other done-line criterion evidenced (parity, property, fuzz, bit identity), not only the unit tests; gate 1 lints clean (`layer_lint`, `write_lint`, `ic_lint`, clippy, deny); a coverage report recorded on the ticket. From checkpoint 0 on, the task also reports which of its `full` cases pass the runner. |

The plan, in order. A step starts when the step before it has exited, except where the Parallel column names tasks that run beside it; inside a step, tasks run in parallel. Gates G0-G3 apply to every task of a step, and a step's exit is its last task's G3 (or the checkpoint it names).

| Step | Tasks | Enters when | Exits when | Parallel |
|---|---|---|---|---|
| 1 | T40 lints (`layer_lint.py` over the `crate-graph` fence, `ic_lint.py`, `write_lint.py`, `trace_lint.py`, `code_owner.py`, `case_stub.py`, `conformance_lint.py --unit`); T42 CI and coverage job | now; no gate (tooling) | each lint has a passing and a failing self-test fixture and runs on the repository; its findings on built crates are recorded as retrofit items (14.3.8) | T30b, T43 corpus work |
| 2 | spec closure (G0) of the checkpoint 0 inputs and the built crates: chapter 3 and the grammar, 4.1-4.4, 4.7, 4.8, 4.10 blocks IC-NUM, IC-UNITS, IC-HASH, IC-PROFILE (elementary part), IC-BAND, IC-STORE, IC-RNG, IC-TIME, IC-CARRY, IC-LEX, IC-CST, IC-DIAG; 13 records protocol; 10.2 manifest | step 1 lints exist | G0 for every block named | T30b, T43 |
| 3 | the retrofit of 14.3.8, in its layer order | G0 of the crate's block (step 2) | every built crate at G3, or held with a recorded reason | -- |
| 4 | walking skeleton: T18a, T20a, T19a | T07, T16a, T30a, T08 at G3 | checkpoint 0 on both hosts | -- |
| 5 | T11e (if not finished in step 3), T34a, T03, T06, T05, T31a, T31b, T33, T09, T10 (freeze PR completes IC-TIR) | checkpoint 0 | T10 at G2 (frozen stub); the rest at G3 | T30b, T43 |
| 6 | T11a, T12 (cut to what `regolith-lti` calls, if the 14.3.5 rescale demands), T13, T14, T11b, T32, T34b, T15, T17, T18b, T37 | their Starts after column at G2 | each at G3 | T20b against the T10 stub |
| 7 | T20b | T10 at G2 | checkpoint A | T21 |
| 8 | T21, T22, T23, T16b, T24, T29, T19b | T10 at G2; T15, T17 at G3 for T19b | checkpoint B, then slice outputs 1-8 (slice 1) | T45 |
| 9 | T25, T41, the rest of T42; then the 0.2 tasks (T26, T44, T27, T35, T28, T36) | slice 1 | per 14.6 | -- |

## 14.3.8 Checkpoint 0 retrofit of the crates already built

Thirteen crates were written before the lints, the shape freezes and the walking skeleton existed, and `regolith-sym` waits on a branch. Each is held: it compiles and its tests run, but its contract is unfrozen and no consumer task starts against it until the crate passes G2. The retrofit takes each through G0-G3 in layer order (a fix in a low crate can bump a consumer); a crate whose G0 is blocked stays held, with the blocking item named on its ticket. The state column is the repository at the date of this section's decision row.

| Order | Crate (task) | Layer | State | Retrofit work |
|---|---|---|---|---|
| 1 | `regolith-diag` (T07) | L0 | built, tests | freeze PR against IC-DIAG; the JSON golden checked against a frozen schema (`emitter`, `witness`); coverage report |
| 1 | `regolith-num` (T01) | L0 | built, tests | freeze PR against IC-NUM as amended by N14-L190 to N14-L193; `tools/gen_decimal.py` and `conformance/profile/decimal_10k.txt`; `parity/num_units` with the `fractions.Fraction` oracle; rounding entries bit-identical on both hosts |
| 1 | `lithos-protocol` (T16a) | L0 | built, tests | one golden per record kind under `tests/golden/` validated against `records.schema.json`; the 1e6 decoder fuzz |
| 2 | `regolith-units` (T02) | L1 | built, tests | G0 blocked until the compound kind name and the angle convention close (4.3, N14-L262); then the kind names, the T02 unit-exit test names and `parity/num_units` with the `pint` oracle |
| 2 | `regolith-hash` (T04) | L1 | built, tests first | freeze PR; vectors reproduced on both hosts; the K8 list-part framing confirmed by G0 of CANON K8 |
| 2 | `regolith-elem` (T11e) | L1 | not built | new crate: the elementary enclosures now private in `regolith-uncertain` and the constants, quantiles and outward helpers now in `regolith-profile` move here, as profile members (correctly rounded adjacent dyadic pairs, 4.7), not as private copies; G0 needs the 4.7 exact-case and large-argument rules closed |
| 2 | `lithos-conformance` (T30a) | L1 | built, red then green | none beyond the G2 model check; it is the checkpoint 0 runner |
| 3 | `regolith-uncertain` (T03) | L2 | built, runtime dimension added after green | replace the private elementary members with `regolith-elem`; G0 blocked until IC-BAND closes on authored-interval identity, disc coefficients, the `ElemFn` member list and even powers (4.4, 4.10); then the containment property, the 1e6 Monte Carlo `.stat` check, the hematite 15.2 hand values and the T03 unit-exit names |
| 3 | `regolith-syntax` (T08; T09 part) | L2 | built, T09 work ahead of checkpoint 0 | the `regolith-num` edge is now listed (14.2.2); T08 to G3 (lossless 1e6 fuzz, `merge_words` from `build.rs`, unit-exit names); the T09 part stays held until T09 reaches G2 in step 5 |
| 3 | `regolith-store` (T06) | L2 | built, code and tests in one commit | shape checked against IC-STORE as amended by N14-L262; `M00106 store_ref_missing` and `M00118 store_hash_mismatch` unit-exit tests written red first against the stub, then green; `write_lint.py` clean |
| 3 | `regolith-rng` (T34a) | L2 | built, code and tests in one commit | edges to `regolith-num` and `regolith-elem` (`draw_u` returns `Exact`, N14-L262; quantile midpoints from `regolith-elem`); the Random123 known answers; the `stream_id` framing of 4.9 |
| 4 | `regolith-time` (T31a) | L3 | built, reshaped by N14-L262 | shape checked against IC-TIME (`Band<Hz>` clocks, `before(width)`, events, windows); the wrap property; `R25216 epoch_mismatch` unit exit |
| 4 | `regolith-carry` (T05) | L3 | built, tests first | `kinds.toml` completed once the kind names close (row 2); the 1e6 parse and print fuzz; the lock corpus; G0 needs the 4.8 `engine_hash` placement and the `Lock` `[refdes]` section closed |
| 5 | `regolith-profile` (T11a) | L4 | built against a missing IC-STRUCT | held until T31b freezes IC-STRUCT (step 5): its private `Mat` gives way to `regolith-structured`, the members moved to `regolith-elem` are re-exported; G0 needs the 4.7 expm remainder, interval solve and quantile methods pinned; then gate 5 and the `libm` symbol lint |
| -- | `regolith-sym` (T12) | L4 | on an unlanded branch | not landed before T31b is frozen and the 14.3.5 cut decides its scope |

The stub crates (every other crate of 14.2.2 that exists under `crates/`) are scaffolds, not freeze stubs: each becomes a freeze stub only through its task's G2.
