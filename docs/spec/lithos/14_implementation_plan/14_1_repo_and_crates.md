# 14.1 Repository and crates

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14 README](README.md) | Next: [14.2 Dependency DAG and layers](14_2_dependency_dag_and_layers.md)

## 14.1.1 Implementation language and workspace rules

- Rust, one root Cargo workspace, edition 2024, MSRV pinned in `rust-toolchain.toml` (U-D6). Arbitrary precision through a pure-Rust bigint; no GMP, no C or C++ compiled into any MIT crate. `#![forbid(unsafe_code)]` is a workspace lint; an exception is a decision row naming the crate and the reason.
- Python, run as `python3 -I` from `tools/`, is allowed for repository tooling only (card checker, code lint, conformance lint, parity oracles, index generators); no shipped verb runs Python.
- Naming (U-D7): kernel crates `regolith-<module>` (Rust path `regolith_<module>`; the specifications write `regolith::units`); product binaries by their short name; product-internal crates `<product>-<module>` (IP-1); producer packs `feldspar-<pack>` (IP-2). Public types CamelCase, functions and fields snake_case, kind schema names CamelCase with a version (`SenseChain@1`, `DriverConfig@1`, `LoweringManifest@1`).
- The one gated host is x86_64-linux; aarch64-macos is supported and is not a gate (U-D51, amended by decision N14-M237). Every CI determinism and bit-identity gate runs on the gated host. x86_64-windows is a v0 host for build, flash and `sim` (decision N14-L397): the workspace builds there, no determinism or bit-identity gate runs there.

## 14.1.2 Monorepo layout (U-D35)

```
lithos/
  Cargo.toml                 root workspace: members = ["crates/<area>/*" per area]; never test-only/**
  rust-toolchain.toml        MSRV and components
  deny.toml                  cargo-deny: licence allow-list, advisories, banned crates (14.7)
  LICENSE                    MIT (text in 14.7)
  LICENSE-DOCS               CC BY 4.0 notice for text and cards (text in 14.7)
  crates/<area>/<crate>/     one directory per crate, grouped by the area of its 14.2.2 record:
                             regolith/ (regolith-*), lithos/ (lithos-protocol, lithos-io, magnetite, lithos-cli,
                             lithos-conformance), <product>/ (the product binary and <product>-* crates, 14.1.4),
                             sim/ (lithos-sim, lithos-sim-*), feldspar/ (feldspar-*, 14.1.5)
    regolith/regolith-units/data/     units.toml, fragments/<letter>.toml   (generated from docs/spec/lithos/registry/units.tsv)
    regolith/regolith-syntax/data/    keywords/core.toml, keywords/<letter>.toml   (generated from docs/spec/lithos/registry/keywords.tsv)
    regolith/regolith-diag/registry/  <letter>.toml   (generated from docs/spec/CODES.md)
    regolith/regolith-carry/data/     kinds.toml   (the kinds registry of 2.4, tables A and B)
    regolith/regolith-elem/data/      profile_v1.toml (4.7; the one copy of the v1 constants)
  packages/                  std data packages, shipped inside the toolchain install (14.1.6)
  conformance/               conformance cases, parity corpora, profile corpus, hash vectors, the vertical slice (14.1.7)
  examples/                  bldc_esc (the vertical slice), tour (the chapter 1 tour, 0.2), blinky
  docs/spec/                 this text, the one normative copy; changed only through a decision row (DECISIONS.md)
  docs/spec/lithos/registry/ CANON, RENUMBER, the seeds units.tsv and keywords.tsv, the generated code_owner.tsv
  design/                    authored grimble models (.grmb: use cases, requirements, V-model, code model; 14.7.6, N14-L311)
  tools/                     python3 -I scripts: layer_lint.py, ic_lint.py, write_lint.py, trace_lint.py, cards.py,
                             codes_lint.py, codes_index.py, code_owner.py, conformance_lint.py, case_stub.py,
                             registry_gen.py, registry_fill.py, gen_decimal.py, arch_to_grmb.py, parity oracles
  changelog.d/               one fragment per change
  test-only/
    lithos-sim-simavr/       GPL-3.0-or-later; own Cargo.toml and Cargo.lock; never a member of the root workspace
  .github/workflows/         ci.yml (gates 1-7), nightly.yml (gates 8-10), release.yml, ci-avr.yml (gate 11) (14.6.5)
```

A generated data file is committed, and gate 1 fails when its generator's output differs from it byte for byte. The repository also holds process files that are not part of the toolchain (`frob.toml`, `grimble.toml`, `archive/`, `board_study/`, `COMMS/`); nothing in `crates/` reads them (decision N14-L215).

One repository and one root workspace: quartzite depends on the workspace regolith crates at the workspace version, and a toolchain release is one workspace release tag ([quartzite s36](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md)).

## 14.1.3 Kernel and workspace crates

Layers are derived in [14.2](14_2_dependency_dag_and_layers.md); the IC column names the interface contract of [14.4](14_4_interface_contracts.md); the task column the owning task of [14.3](14_3_work_breakdown.md). Tier is the first toolchain release that ships the crate.

| Crate | Responsibility | IC | Task | Ships |
|---|---|---|---|---|
| `regolith-num` | exact magnitudes `p/q * pi^k`, dyadic rationals, closed intervals with no `==`, outward rounding, the arithmetic-mode enum (`Trap`, `Wrap`, `Sat`), shortest-decimal round trip | IC-NUM | T01 | 0.1 |
| `regolith-diag` | the code registry (`registry/<letter>.toml`, merged by `build.rs`; a duplicate code or slug fails the build), the shared vocabulary types `Span`, `Symbol`, `ProductLetter`, the one text printer, the JSON stream object, the edition RENUMBER table | IC-DIAG | T07 | 0.1 |
| `regolith-rng` | Philox4x32-10 keyed `(seed, run, stream_id)`, `stream_id = sha256(stable name)` | IC-RNG | T34a | 0.1 |
| `lithos-protocol` | JSON schemas and serde types for the record stream, the producer request and response, the cosim wire frames; every object carries `"v"` | IC-RECORDS, IC-PRODUCER, IC-COSIM | T16a (records), T16b (producer, cosim) | 0.1 |
| `regolith-units` | dimension vectors (7 SI exponents, angle, extensible bases), the unit table `data/units.toml` and the product fragments `data/fragments/<letter>.toml` (CANON K22, `seeded_from` provenance line), prefixes, log views, affine temperature, the kind lattice and kind-op table | IC-UNITS | T02 | 0.1 |
| `regolith-hash` | SHA-256, `len_prefixed`, the canonical-JSON projection (JCS with numbers as exact decimal strings), the K8 hash, the published test vectors | IC-HASH | T04 | 0.1 |
| `regolith-time` | `Instant`, `Ticks` with serial-number ordering, clock kinds, `ClockTree`, events, windows, waveform records | IC-TIME | T31a | 0.1 |
| `regolith-uncertain` | `Band<Q>` affine forms over sources with identity (box, disc, fresh), propagation, kinks, accessors `.nominal .wc .sens .stat .q`, distributions, drift, the K5 E1 narrowing predicate, the K35 coefficient (`Band::coefficient`) | IC-BAND | T03 | 0.1 |
| `regolith-syntax` | the one lexer, lossless CST, AST lowering, the merged word table (data rows, `build.rs`), front-end registration of grammars, word classes, retired-spelling rewrites, `fmt`, the K7 semantic-hash normaliser, the K34 term grammar | IC-LEX, IC-CST, IC-AST, IC-FRONTEND | T08, T09 | 0.1 |
| `regolith-records` | record schemas: part-identity header, material, medium, boundary, capability row, instrument row, `plant_terms` facet section; schema validation | IC-RECORDS-SCHEMA | T33 | 0.1 |
| `regolith-store` | content-addressed blob store `.lithos/store`, blob refs `{sha256, bytes, uri}`, `gc_plan` with the CANON K21 pin rule; opens no file for writing | IC-STORE | T06 | 0.1 |
| `regolith-proto` | `proto` and `wave` records with owner-checked layers | IC-PROTO | T33 | 0.1 |
| `regolith-elem` | the numeric-profile v1 members a band or a variate calls: the elementary enclosure ladder (`recip`, `sqrt`, `exp`, `ln`, `sin`, `cos`, the `pi` enclosure), `affine_slope_bits` and the affine-form constants, the quantile functions over a units-free distribution shape, the v1 constants table `data/profile_v1.toml`, the profile version value `PROFILE` | IC-PROFILE (elementary part) | T11e | 0.1 |
| `regolith-profile` | the numeric-profile v1 members over matrices and tables: Van Loan expm, the interval solve, monotone bisection, table interpolation, `fp_env` validation; re-exports the `regolith-elem` members so a consumer above L4 names one crate | IC-PROFILE | T11a | 0.1 |
| `regolith-sym` | expression trees in canonical form, exact differentiation, substitution, guarded rewrites, Euler-Lagrange, Hamilton, Legendre, first-order reduction, linearisation with the trusted residual bound, `root_of`, fuel | IC-SYM | T12 | 0.1 |
| `regolith-structured` | `Mat<T>`, `Poly<T>`, unit-carrying vectors and matrices, the structure lattice, Lie groups `rot2 rot3 pose sphere`, the frames forest | IC-STRUCT | T31b | 0.1 |
| `regolith-carry` | the `.lart` file (header, sections, canonical print), the kinds registry `data/kinds.toml`, the lock type `Lock` (parse, print, `lock_hash`), the acceptance matrix, integrity and freshness | IC-CARRY | T05 | 0.1 |
| `regolith-lti` | `Tf<S>`, `Tf<Z>`, `Ss` with band entries, discretisation, Routh-Hurwitz, Jury, Kharitonov and edge-theorem certificates, the closed-loop certificate, the `Certificate` type, the transform definitions, the interval DFT, `discrete_plant` (the K4 galena view) | IC-LTI | T13 | 0.1 |
| `regolith-network` | kind-typed MNA, exact `net.tf(a, b)`, PWL regions under a cap (the one home of PWL regions), DC solve, trapezoidal stepping for producers | IC-NET | T14 | 0.1 |
| `regolith-checkers` | interval solve, Riccati residual, outward Cholesky, fit recheck (K5 E1), the `Checker` trait and `Verification`; Krawczyk and root isolation at v0.5 | IC-CHECK | T11b | 0.1 |
| `regolith-solve` | deterministic `F64` cores shared by the simulator and the producer packs: matrix exponential, dense solve, fixed-step integrators (classical Runge-Kutta), a Newton skeleton, the exact-discretization stepper; pure Rust, fixed operation order, no fused multiply-add, no platform `libm`; nothing here reaches a proof (lithos 4.2; decision N14-L363) | IC-SOLVE | with T24 (no task of its own yet) | 0.1 |
| `regolith-tir` | name resolution, the typed IR over the type spine, `use` resolution and freshness, noise-symbol creation | IC-TIR | T10 | 0.1 |
| `regolith-sched` | SRP ceilings, response-time analysis bounded by the deadline, data age, the stack bound | IC-SCHED | T32 | 0.1 |
| `regolith-query` | the total `select` engine, `any_of`, `explain` | IC-QUERY | T32 | 0.1 |
| `regolith-scenario` | the shared `test` grammar core, test levels (`sim`, `twin`, `bench` for results), the fault registry, the verdict enum, the `T` codes shared with lithos-sim and bench | IC-SCENARIO | T34b | 0.1 |
| `regolith-obligation` | claims, outcomes, the grade chain, terms and retire levels, waivers and ceilings, the ledger join, K32 staleness, K33 re-derivation, K36 cycle check, K35 debt, K5 G1 transfer grade, the ladder print | IC-LEDGER | T15 | 0.1 |
| `regolith-lsp` | diagnostics, go-to-definition, hover with spine type and unit, fix-its over `syntax`, `tir` and `diag`; embedded by each product binary as `<prod> lsp` (IP-9) | IC-LSP | T39 | 0.3 |
| `lithos-io` | the single writer of every file: `derived/`, `.view`, `lithos.lock` (the file protocol: advisory lock, temp-and-rename, merge driver; the lock type is `regolith_carry::Lock`), release records, store blobs, build artifacts, the run cache | IC-IO | T17 | 0.1 |
| `magnetite` | manifest grammar `lithos.toml`, package resolution by path and hash, `[toolchain]`, `[adapters]`, keys; a read-only resolver for products (IP-5); returns lock entries as data, never writes (IP-11) | IC-MAGNETITE | T18 | 0.1 |
| `lithos-cli` | the `lithos` binary: core verbs, `test --level sim` and `identify` (0.1), evidence verbs (0.2), the workspace join, release record, key management | -- | T19 | 0.1 |
| `lithos-conformance` | the case runner: runs `lithos <verb> --format json` in each case workspace by the Runner rule of 11.11; not installed with the toolchain | -- | T30 | 0.1 |

IP-11, N14-L213: `magnetite` depends on `regolith-hash`, `regolith-diag` and `regolith-carry` only (`regolith-carry` for the lock type `Lock`; it pulls no writer); it reads bytes the caller passes, returns lock entries as data, and the caller writes them through `lithos-io`. Rationale: products read packages through `magnetite` (IP-5), so `magnetite` must not pull the writer into a product's dependency set.

## 14.1.4 Product crates (IP-1)

Every product crate depends on regolith crates, `lithos-protocol`, `lithos-io` and the read-only `magnetite` resolver; never on another product's crates, a producer, `lithos-sim` or `lithos-cli` ([14.2](14_2_dependency_dag_and_layers.md)).

| Product | Binary crate | Internal crates (in build order) | Spec | Tasks |
|---|---|---|---|---|
| quartzite | `qz` (`check`, `build`, `test`, `flash`, `lsp` at 0.3) | `quartzite-front` (keyword table and `impl FrontEnd`, part and board profile compiler `.qzp`, stage 0-2 bindings), `quartzite-mid` (stages 3-6: context graph, QMIR, HAIR, LIR; the one producer of `LIR@1`), `quartzite-lir` (the `LIR@1` contract: unit type, text form, verifier, reference interpreter; depends on `regolith-diag` only, so a backend, the linker tests and stage 9 never link stages 3-6; decision N14-L405), `quartzite-obj` (the `Obj@1` and annotation records and their canonical JSON), `quartzite-mc` (instruction tables: encode, decode, cycles), `quartzite-native` (stage 7, `LIR@1 -> Obj@1`), `quartzite-link` (stage 8: layout, image writers, annotation), `quartzite-rt` (startup and helpers, MIT-0), `quartzite-flash`, and `quartzite-emit` (what stays of it: stage 9 binary verifier, `LoweringManifest@1`, `Register@1`, `RegisterSet@1`, the test-only `cc` backend, a differential oracle and no `sim` engine), the dev-only `quartzite-emu` (the LI5 emulator: a dev-dependency of tests, never shipped, `publish = false`; decisions N14-Q234, N14-L521), and `quartzite-world` (planned, decision N14-L527; no crate exists until its first ticket: the on-chip peripheral models of the `qz` process behind `InterpWorld`, depending on `quartzite-lir` and the regolith crates only, no cuprite crate; it reads `RegisterSet@1` (a carry type of the regolith crates, not the facet compiler of `quartzite-front`) and the `board_netlist` carry, a dev-dependency of the `qz` tests before it is anything else); split by decisions N14-L399 and N14-L405 | [quartzite](../../quartzite/README.md), stage table [s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md) | T21, T22, T23 |
| galena | `gln` (`check`, `build`, `test`) | `galena-front` (keyword table, stages 0-2 bindings), `galena-ir` (galena IR, its normative semantics, domains, crossings, register maps, protocols, properties), `galena-emit` (SV view, constraints, `rtl_netlist`, the Yosys / nextpnr / ecppack first-party flow driver) | [galena](../../galena/README.md) | T26, T44 |
| cuprite | `cup` (`check`, `export`) | `cuprite-front` (keyword table, stage 0-2 bindings, facet parsing), `cuprite-board` (board model, netlist, rails, power modes, ERC rows, case space, interface protocols), `cuprite-obligations` (sense chains, `SenseChain@1`, `DutyMaxAllowed@1`, `Obligation@1` rows, dead-time rows, K37 rows, the plant composer, `Plant@1`), `cuprite-interchange` (KiCad export and compare, manufacturing hand-off, views) | [cuprite](../../cuprite/README.md) | T20, T45 |
| hematite | `hem` (`check`) | `hematite-syntax`, `hematite-skeleton`, `hematite-tol`, `hematite-mates`, `hematite-checks`, `hematite-process`, `hematite-carries`, `hematite-views` (contents and order: [hematite 18](../../hematite/HEMATITE_SPEC_part3.md)) | [hematite](../../hematite/HEMATITE_SPEC.md) | T27 |
| fluorite | `flu` (`check`) | `fluorite-kinds`, `fluorite-syntax`, `fluorite-model`, `fluorite-media`, `fluorite-thermal`, `fluorite-hydraulic`, `fluorite-surge`, `fluorite-demand`, `fluorite-carries`, `fluorite-views` (contents and order: [fluorite 11.1](../../fluorite/FLUORITE_SPEC_part3.md)) | [fluorite](../../fluorite/FLUORITE_SPEC.md) | T28 |

The affine engine is the crate `regolith-uncertain` in every specification (one engine, one crate name; hematite 18 and lithos 4.10 spell it so).

## 14.1.5 Simulator and producer packs

| Crate | Contents | Task | Ships |
|---|---|---|---|
| `lithos-sim` | event kernel, cosim master, shrinker, `host` backend, `TestResult@2`, `Trace@1`, `counterexample`, `coverage` records | T24 | 0.1 |
| `lithos-sim-verilator` | Verilator process adapter: a test-only parity oracle (decision GA-55) | T25 | 0.2 |
| `lithos-sim-renode` | Renode process adapter (`renode` backend) | T25 | 0.2 |
| `test-only/lithos-sim-simavr` | AVR instruction-level backend over simavr, GPL-3.0-or-later, speaks the cosim wire over stdio | T41 | CI only, never released |

Producer packs (IP-2). Each pack is one binary implementing the producer protocol (IC-PRODUCER); each producer id is answered by exactly one pack. Producer ids are the spellings the specifications use in `derived <producer id>(..)`.

| Pack crate | Producer ids | Consumers | Tier (toolchain) | Licence note | Task |
|---|---|---|---|---|---|
| `feldspar-stats` | `feldspar.stats.fit` (`Fit@1` with serials, spent, covered box, for `lithos identify`) | every product's `identify` | v0 (0.1) | MIT | T29 |
| `feldspar-net` | `feldspar.network.dc_op`, `feldspar.network.ac_result` (cuprite), `feldspar.network.op_point` (fluorite `NetworkOp@1`), `sim.transient` (cuprite SPICE `trace`) | cuprite, fluorite | v0 (`dc_op`, `ac_result` 0.1; `op_point` 0.2); `sim.transient` v0.5 | MIT | T29, T36 |
| `feldspar-cad` | `feldspar.cad.step` (`Body@1`: STEP read, face table with probe points, surface ids) | hematite | v0 (0.2) | MIT; may not link or ship OCCT (LGPL-2.1; 14.7.1, owner decision N14-L383); its geometry kernel is open | T35 |
| `feldspar-mech` | `feldspar.mech.mass_props` (`MassProps@1`), `feldspar.mech.eom` (`Dynamics@1` from an assembly, graded `model_derived`) | hematite | v0 (0.2) | MIT; neither OCCT (LGPL-2.1) nor Manifold (Apache-2.0 only) may be linked (14.7.1, owner decision N14-L383); its geometry kernel is open | T35 |
| `feldspar-fea` | `feldspar.fea.linear_static` (`FeaResult@1`, graded), `feldspar.fea_lite` (v0.5) | hematite | v0 (0.2) | MIT; CalculiX and Code_Aster run as separate processes, never linked | T35 |
| `feldspar-tol` | `feldspar.tol.monte_carlo` (`TolResult@1`) | hematite | v0.5 (0.3) | MIT | T35 |
| `feldspar-alloc` | `feldspar.alloc.choose`, `feldspar.alloc.tolerances` (`Allocation@1`) | hematite | v0.5 (0.3) | MIT | T35 |
| `feldspar-media` | `feldspar.media.envelope` (`PropertyEnvelope@1`) | fluorite | v0 (0.2) | MIT binary linking CoolProp (MIT); never linked by a compiler | T36 |
| `feldspar-trace` | `feldspar.hydraulic.trace` (method of characteristics), `feldspar.thermal.trace` (RC) | fluorite | v0 (0.2) | MIT | T36 |
| `feldspar-lti` | the producers of quartzite 34: eigenvalue and Riccati solves, `gains.*`, `lyapunov`, `roots`, `filter_coeffs` | quartzite s34 | v0.5 (0.3) | MIT | T38 |
| `feldspar-linalg` | condition numbers and bounded pseudo-inverse (`cond(A) <= k`) | quartzite s09 | v0.5 (0.3) | MIT | T38 |
| `feldspar-sym` | `feldspar.sym.solve`, heuristic simplification and integration, `generated_source` | quartzite, hematite | v1 (later) | MIT | T38 |
| `feldspar-cfd` | `feldspar.cfd.wrap` | fluorite | later | MIT wrapper; solver as a process | T36 |

The pack name `feldspar-fe` used in older text is retired: its FEA, geometry and mass-property jobs are `feldspar-fea`, `feldspar-cad` and `feldspar-mech`, at the tiers of the hematite cut ([hematite 16.1](../../hematite/HEMATITE_SPEC_part3.md)). A cuprite loss producer is a v1 item of the cuprite cut ([cuprite 7.21](../../cuprite/7_21_v0_cut_and_tiers.md)) and has no pack before then.

## 14.1.6 Std data packages

Packages are directories with a manifest, rows pinned by hash, each imported row carrying `source` (no compiler ships a number; no NEC, IEC or IPC table text ships, decision Q6). They ship inside the toolchain install and are covered by `[toolchain].build` (decision Q188). Owner task T37 unless named.

| Package | Contents | Consumers | Ships |
|---|---|---|---|
| `std.materials` | `Material@1` schema (regolith-owned, CANON K39) and illustrative `.assumed` rows | hematite, fluorite | 0.1 schema, 0.2 rows |
| `std.tol.iso`, `std.fasteners` | ISO 286 and ISO 2768 rows, fastener rows, each with the licensed-copy note | hematite | 0.2 |
| `std.bearings` | bearing facets | hematite | 0.3 (v0.5) |
| `std.media`, `std.pumps`, `std.fittings`, `std.meters`, `std.valves`, `std.jedec`, `std.faults.fluorite`, `std.sites` | fluorite data rows (fluorite 11.1 item 11) | fluorite | 0.2 |
| `std.instruments` | instrument rows (CANON K5) | every bench flow | 0.2 |
| `std.tables` | supply-event tables (`std.tables.dc24`) and other public tables | cuprite | 0.1 |
| `std.process` | capability rows | hematite | 0.2 |
| `std.policy.*` | opt-in policy packs (`std.policy.derating`) | cuprite | 0.1 |
| `std.control` | the CANON K28 spec (`PidCfg`, `PidState`, `clamp`, `back_calc`, `rate_limit`, `limiter`, `SatFace`) as regolith-checked sources; quartzite ships the impl in its std | quartzite | 0.1 (spec + qz impl) |
| `std.mech` | CANON K48 moment and mechanical std module | hematite, quartzite | 0.2 |

## 14.1.7 Conformance tree (IP-4)

```
conformance/
  README.md                          case format, how to add a code, parity suites
  quartzite/<code>_<slug>/           one case per quartzite code (cards: ../../quartzite/cards/CARDS.md)
  galena/<code>_<slug>/              one case per galena code
  cuprite/<code>_<slug>/             one case per cuprite code
  hematite/<code>_<slug>/            one case per hematite code
  fluorite/<code>_<slug>/            one case per fluorite code
  lithos/<code>_<slug>/              one case per R, T, M and P code (kernel, tests, workspace, producers)
  lithos/hash/vector_01.json         the K8 hash test vector (S-Q281)
  lithos/hash/semantic_<n>.json      the K7 semantic-hash vectors (T09)
  lithos/lock/                       lock parse and print corpus; lock/merge/ the merge-driver corpus (T05, T17)
  shared/<name>/                     multi-product workspace cases (11.11)
  lithos/slice_bldc/out_<n>[a|b]/    one run of an expected output of the vertical slice (14.5.6)
  <product>/_fixtures/<name>/        shared fixtures several cases of one product name (11.11); never a case
  parity/<suite>/                    parity corpora; parity/engines.toml pins every oracle version
  profile/                           the numeric-profile golden corpus (bit-identity gate); decimal_10k.txt; checkers/
```

A case directory holds `refuse/` (a minimal workspace `lithos check` must refuse with exactly the expected diagnostic), `accept/` (the same workspace with the one fix; no diagnostic of that code), `expect.toml` and `card.md`. The `expect.toml` fields are fixed ([lithos 11.11](../11_testing/11_11_conformance_suite.md) owns the schema); the annotated copy below is the quartzite card stanza of `Q25508 nonfinite_into_state`, shown as text because every case has exactly one stanza and the card holds it:

```text
# case: conformance/quartzite/Q25508_nonfinite_into_state/
schema = 1
code = "Q25508"
slug = "nonfinite_into_state"
emitter = "quartzite"            # product, or "kernel(ledger_join)", or a K6a role
stage = 2                         # the code's stage digit (CANON K30)
[[refuse]]
at = "src/main.qz:4:26"           # file:line:col of the primary span, relative to refuse/
message_contains = ["q_ref", "to(f32, .check)"]
witness = {}                      # structured witness fields the code defines
[accept]
allow = []                        # codes tolerated in accept/
```

A code emitted by a role (the K6a commit owner, a reader) has one case per product that can fill the role (CANON K3). A cross-product code (the K3 absence codes, `R26205 carry_cycle`, `R26310 proof_stale`, `R26204 proof_hand_written`) has a two-product workspace under `refuse/` and `accept/`, or one product's workspace with a `proofs` fixture (lithos 11.11). The registry build fails when a registered code has no case (`tools/conformance_lint.py`). The test chapter ([11 Testing](../11_testing/README.md)) owns the runner semantics and the parity suites; this section fixes the paths.
