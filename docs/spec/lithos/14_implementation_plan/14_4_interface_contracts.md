# 14.4 Interface contracts

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.3 Work breakdown](14_3_work_breakdown.md) | Next: [14.5 First vertical slice](14_5_first_vertical_slice.md)

## 14.4.1 What an interface contract is

An interface contract (IC) is the frozen public shape of one crate or one wire format: its purpose, its Rust signatures, its invariants, the rules it implements, the conformance cases that exercise it, and the task that owns it. The blocks are binding on names, field sets and invariants; exact Rust types (borrowing, generics, error enums, lifetimes) are the owning task's choice (IP-10). Semantics are defined by the chapter cited in each block; where a block and its chapter disagree on meaning, the chapter and [CANON](../registry/CANON.md) win. A kernel contract (IC-NUM to IC-LEDGER, IC-TIME to IC-LSP) has its only Rust block in [4.10 Module inventory](../04_regolith/4_10_module_inventory.md); 14.4.3 holds one index row for it and prints no kernel signature (N14-L210). A `pub` name printed in two blocks of this handoff is a defect: `tools/ic_lint.py` (gate 1) fails on a Rust fence under a kernel contract in this file and on a name defined twice. The workspace and wire blocks (IC-RECORDS, IC-PRODUCER, IC-COSIM, IC-IO, IC-MAGNETITE, IC-LIR, IC-OBJ) have their only block here; their semantics are [10 Tools](../10_tools/README.md), [11 Testing](../11_testing/README.md) and [13 Compiler](../13_compiler/README.md).

| IC | Crate | Owner task | Main consumers |
|---|---|---|---|
| IC-NUM | `regolith-num` | T01 | every regolith crate, producers |
| IC-UNITS | `regolith-units` | T02 | syntax, uncertain, tir, products |
| IC-BAND | `regolith-uncertain` | T03 | tir, obligation, profile, every product |
| IC-HASH | `regolith-hash` | T04 | carry, store, lithos-io, magnetite |
| IC-CARRY | `regolith-carry` | T05 | tir, obligation, lithos-io, checkers, products |
| IC-STORE | `regolith-store` | T06 | carry, lithos-io, lithos-cli |
| IC-DIAG | `regolith-diag` | T07 | everything that reports |
| IC-LEX, IC-CST | `regolith-syntax` | T08 | AST, `fmt`, lsp |
| IC-AST, IC-FRONTEND | `regolith-syntax` | T09 | tir, obligation, products |
| IC-TIR | `regolith-tir` | T10 | products, lsp, obligation |
| IC-PROFILE, IC-CHECK | `regolith-elem` (elementary part), `regolith-profile`, `regolith-checkers` | T11e, T11a, T11b | uncertain and rng (elementary part); lti, network, obligation, products, producers |
| IC-SYM | `regolith-sym` | T12 | lti, hematite, fluorite, cuprite plant composer, quartzite `linearize` |
| IC-LTI | `regolith-lti` | T13 | quartzite, galena (`discrete_plant`), cuprite |
| IC-NET | `regolith-network` | T14 | cuprite, fluorite, quartzite, `feldspar-net` |
| IC-LEDGER | `regolith-obligation` | T15 | lithos-cli (join), every product (claim IR) |
| IC-RECORDS, IC-PRODUCER, IC-COSIM | `lithos-protocol` | T16 | lithos-cli, products, producers, lithos-sim, simavr adapter |
| IC-IO | `lithos-io` | T17 | lithos-cli, product `build` verbs |
| IC-MAGNETITE | `magnetite` | T18 | lithos-cli, products (read-only) |
| IC-LIR | `quartzite-lir` (`LIR@1`: text, verifier, interpreter) | T23 (stage S1) | `quartzite-mid` (the producer), the `native` and `cc` backends, `quartzite-rt`, the tests of every stage below |
| IC-OBJ | `quartzite-obj` (`Obj@1`, the image annotation), `quartzite-mc`, `quartzite-native`, `quartzite-link`, `quartzite-rt`, `quartzite-emit` (stage 9), `qz` (`build_units`) | T23 (stage S2) | the linker, stage 9, the driver |
| IC-QZ | `quartzite-front` (stages 0 to 2), `quartzite-mid` (stages 3 to 6), `qz` (`build_program`) | T21, T22 | the driver, the from-source cases of the toolchain corpus |
| IC-TIME, IC-STRUCT | `regolith-time`, `regolith-structured` | T31a, T31b | sched, scenario, quartzite, hematite |
| IC-SCHED, IC-QUERY | `regolith-sched`, `regolith-query` | T32 | quartzite, cuprite |
| IC-RECORDS-SCHEMA, IC-PROTO | `regolith-records`, `regolith-proto` | T33 | tir, products |
| IC-SCENARIO, IC-RNG | `regolith-scenario`, `regolith-rng` | T34b, T34a | lithos-sim, products' `test` items, producers |
| IC-LSP | `regolith-lsp` | T39 | product binaries (0.3) |

## 14.4.2 Freezing and bumping a contract

1. **Freeze.** The owning task lands a PR in the stub crate with every `pub` signature of its block, `todo!()` bodies, one doc test per signature that states the invariant, and the unit-exit tests of the task's codes, failing ([14.3.1](14_3_work_breakdown.md#1431-how-to-read-a-task)). Reviewers check the shape against those tests and the conformance cases that will exercise it ([14.3](14_3_work_breakdown.md)) before approving.
2. **Consume.** Dependent tasks build against the stub. A stub is never a shipped crate; a shipped crate never contains `todo!()`.
3. **Bump.** A change to a frozen name, field set or invariant is an IC bump: one PR that edits the block (markdown first: 4.10 for a kernel contract, this section for a wire or workspace contract), the stub, and every consumer, with a line in the edition's change report ([14.6.4](14_6_release_plan_and_versioning.md#1464-diagnostic-code-policy-and-change-reports)). The architecture graph ([14.7.6](14_7_licensing_and_docs.md#1476-frob-and-grimble)) records the bump.
4. **Trace.** `tools/trace_lint.py` prints the triple (rule or section, IC block, case) for every row of the 14.4.3 index and every block of this section, and fails on one with an empty Cases cell. A case is a conformance case, a parity suite, a corpus file or a named property test.

## 14.4.3 Contracts

### Kernel contracts (index)

The Rust block, the invariants and the code list of each row are in 4.10 under the linked heading.

| IC | Block | Crate | Task | Cases |
|---|---|---|---|---|
| IC-NUM | [4.10](../04_regolith/4_10_module_inventory.md#ic-num-regolith-num) | `regolith-num` | T01 | `conformance/profile/decimal_10k.txt`; `parity/num_units`; the rounding entries of `conformance/profile/` |
| IC-UNITS | [4.10](../04_regolith/4_10_module_inventory.md#ic-units-regolith-units) | `regolith-units` | T02 | the T02 codes (14.3.6), `R25313 unit_unknown` and `R25314 angle_exponent_mismatch` among them; `parity/num_units` |
| IC-BAND | [4.10](../04_regolith/4_10_module_inventory.md#ic-band-regolith-uncertain) | `regolith-uncertain` | T03 | the T03 codes, `R25409 stat_without_distribution` and `R26330 narrow_not_enclosed` among them; the containment property; `parity/uncertain` |
| IC-HASH | [4.10](../04_regolith/4_10_module_inventory.md#ic-hash-regolith-hash) | `regolith-hash` | T04 | `conformance/lithos/hash/vector_01.json` |
| IC-CARRY | [4.10](../04_regolith/4_10_module_inventory.md#ic-carry-regolith-carry) | `regolith-carry` | T05 | the T05 codes (`R008xx`); parse and print fuzz; the lock corpus `conformance/lithos/lock/` |
| IC-STORE | [4.10](../04_regolith/4_10_module_inventory.md#ic-store-regolith-store) | `regolith-store` | T06 | `M00106 store_ref_missing`, `M00118 store_hash_mismatch` |
| IC-DIAG | [4.10](../04_regolith/4_10_module_inventory.md#ic-diag-regolith-diag) | `regolith-diag` | T07 | the registry completeness lint; the JSON golden; the no-bare-code property |
| IC-LEX, IC-CST | [4.10](../04_regolith/4_10_module_inventory.md#ic-lex-ic-cst-ic-ast-regolith-syntax) | `regolith-syntax` | T08 | the T08 codes (`R101xx`, `R102xx`); the lossless property |
| IC-AST, IC-FRONTEND | same block | `regolith-syntax` | T09 | the T09 codes (`R103xx`); `conformance/lithos/hash/semantic_*.json`; the keyword-collision test |
| IC-TIR | [4.10](../04_regolith/4_10_module_inventory.md#ic-tir-regolith-tir) | `regolith-tir` | T10 | the T10 codes (`R20xxx`, spine `R25xxx`, `R260xx`, `R261xx`); the forward-only property |
| IC-PROFILE | [4.10](../04_regolith/4_10_module_inventory.md#ic-profile-regolith-profile) | `regolith-elem` (elementary enclosures, quantiles, constants, `PROFILE`), `regolith-profile` (the rest) | T11e, T11a | `conformance/profile/`; `T50805 lowering_field_missing` |
| IC-CHECK | [4.10](../04_regolith/4_10_module_inventory.md#ic-check-regolith-checkers) | `regolith-checkers` | T11b | the checker corpus under `conformance/profile/checkers/` (a verified, an unverified and a refuted input per function) |
| IC-SYM | [4.10](../04_regolith/4_10_module_inventory.md#ic-sym-regolith-sym) | `regolith-sym` | T12 | `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded`; `parity/sym` |
| IC-LTI | [4.10](../04_regolith/4_10_module_inventory.md#ic-lti-regolith-lti) | `regolith-lti` | T13 | `R25305 tf_domain_mismatch`, `R25307 sample_period_mismatch`; `parity/lti` |
| IC-NET | [4.10](../04_regolith/4_10_module_inventory.md#ic-net-regolith-network) | `regolith-network` | T14 | the node-kind refusal test; `parity/network` |
| <a id="ic-ledger-regolith-obligation-t15"></a>IC-LEDGER | [4.10](../04_regolith/4_10_module_inventory.md#ic-ledger-regolith-obligation) | `regolith-obligation` | T15 | the T15 codes (`R262xx`, `R263xx`); the 0.1 absence codes from a records fixture; slice outputs 3 and 4 |
| IC-TIME | [4.10](../04_regolith/4_10_module_inventory.md#ic-time-ic-struct-ic-sched-ic-query-ic-proto) | `regolith-time` | T31a | `R25216 epoch_mismatch`; the wrap property |
| IC-STRUCT | same block | `regolith-structured` | T31b | `R25308 frame_mismatch`; the frame-cycle refusal test; the row and column unit mismatch test |
| IC-SOLVE | [4.10](../04_regolith/4_10_module_inventory.md#ic-solve-regolith-solve) (decisions N14-L363, N14-L406) | `regolith-solve` | with T24 | the bit-pattern goldens `conformance/profile/solve/` (owed with the crate); two-run identity |
| IC-SCHED, IC-QUERY | same block | `regolith-sched`, `regolith-query` | T32 | the s01 RTA, ceiling and data-age numbers; the `select` totality fuzz |
| IC-RECORDS-SCHEMA | [4.10](../04_regolith/4_10_module_inventory.md#ic-records-schema-regolith-records) | `regolith-records` | T33 | `R25901 outside_validity_domain`, `R25902 capability_expired`, `R25903 row_without_source` |
| IC-PROTO | the IC-TIME block | `regolith-proto` | T33 | `R10319 proto_layer_foreign`, `R10320 wave_lanes_ragged` |
| IC-RNG | [4.10](../04_regolith/4_10_module_inventory.md#ic-scenario-ic-rng) | `regolith-rng` | T34a | the Random123 known-answer vectors; the stream-stability property |
| IC-SCENARIO | same block | `regolith-scenario` | T34b | the T34 codes (`T1xxxx`, `T2xxxx` grammar codes, `R26611 evidence_below_proved` to `R26615 expect_unbounded`) |
| IC-LSP | [4.10](../04_regolith/4_10_module_inventory.md#ic-lsp-regolith-lsp-v05) | `regolith-lsp` | T39 | LSP diagnostics equal the `--format json` stream on every `full` case |

### Wire and workspace contracts

### IC-RECORDS (`lithos-protocol`, T16)
Purpose: the compiler-to-CLI record stream. Semantics: [13 Compiler](../13_compiler/README.md).
- Invocation: `<prod> check --format records --workspace <root> --member <path> --carries <dir> [--release <sel>] [--as-of <date>]`; NDJSON records on stdout, logs on stderr, exit by class ([10 Tools](../10_tools/README.md)).
- Record kinds: `carry` (a full carry body the CLI writes through `lithos-io`), `request` (a compiler-formed request, 4.8, returned by a refusing run too), `claim_row`, `proof`, `view`, `build_report`, `diagnostic` (the IC-DIAG JSON object), `dependency_set` (per claim, for incremental work), `summary` (one per run, with counts; a clean run prints it with zeros).
- The member table of each kind is [10.1, The records protocol](../10_tools/10_1_lithos_cli.md); this block adds no member.
- Schema `lithos-protocol/records.schema.json`; every object carries `"v": 1`; a schema change bumps `"v"`. A product's own text output is the same stream rendered by the same printer.

### IC-PRODUCER (`lithos-protocol`, T16)
Purpose: the producer wire. Semantics: [10 Tools](../10_tools/README.md).
- Invocation: `<pack> --request <file.json> --out <dir>`; stdin closed; environment cleared except `PATH` and the names listed in the adapter's `env`; cwd a scratch directory; no network unless `--licensed` grants manifest endpoints.
- Request: `{"v":1,"producer":"feldspar-stats","version":"0.1.0","profile":"v1","numeric_env":{..},"request":{"fn":"fit",..canonical, value-level..},"inputs":[{"name":..,"carry":..,"digest":..}]}`. `producer` is the pack (the binary pinned in `[engines]`); the function of a producer id `feldspar.<pack>.<function>` is the `fn` member of `request` (IP-2; of `sim.transient`, `transient`); input bodies are files under `inputs/` in the scratch directory, named by digest.
- The member table is [10.5](../10_tools/10_5_feldspar.md); `profile` is the short form of the profile version (4.7, N14-L220).
- Response: carry bodies as `carry` records on stdout; an output over the 64 KiB inline limit is a file under `--out` named in the body by blob ref, which the CLI moves into the store (10.5). Each body has `---claims` naming checkers, `predicts` lines, `repro_tol`, `status: ok | failed` with typed diagnostics.
- Invariant: two runs on one request give byte-identical bodies (double-run gate).

### IC-COSIM (`lithos-protocol`, T16)
Purpose: the simulator backend wire, also the GPL boundary. Semantics: [11 Testing](../11_testing/README.md).
- Transport: frames over stdio. A frame is a `u32` little-endian byte count, then that many bytes of UTF-8 JSON, one object `{"v":1,"op":..}`; a count over 16 MiB is a protocol error. The master sends one request frame and reads one reply frame; a backend never speaks first.
- Frames: `hello` (first frame; reply `{"v":1,"ok":true,"backend":..,"engine_hash":..}`), `load(blob)` (the image, by blob ref), `step(ticks)`, `peek(addr)` (reply `bytes`), `poke(addr, bytes)`, `irq(line)`, `snapshot` (reply `id`), `restore(id)`, `trace(port)` (reply `samples`). A reply is `{"v":1,"ok":true,..}` or `{"v":1,"ok":false,"error":{"code":..,"slug":..,"message":..}}`. Byte strings are lower-case hex. Cases: the frame goldens under `crates/lithos/lithos-protocol/tests/golden/cosim/`; `ci-avr` (gate 11). (Proposed framing, N14-L222; chapter 11 states none.)
- Invariant: the frame set is the whole interface between `lithos-sim` and any backend process; nothing else crosses.

### IC-IO (`lithos-io`, T17)
Semantics: [10 Tools](../10_tools/README.md) (lock, release record, `.view`).
```rust
pub struct Writer { root: PathBuf }
impl Writer {
    pub fn new(root: &Path) -> Writer;                                              // reads and creates nothing (N14-L428)
    pub fn write_carry(&self, c: &Carry) -> Result<PathBuf, IoError>;               // derived/<product>/..., canonical bytes
    pub fn write_view(&self, path: &Path, rows: &[ViewRow]) -> Result<(), IoError>;  // `<path> | <value> | <posture tag> | <row id>`
    pub fn write_release_record(&self, r: &Carry) -> Result<PathBuf, IoError>;      // derived/ledger/<selector>.lart (IP-8)
    pub fn write_artifact(&self, rel: &Path, bytes: &[u8]) -> Result<BlobRef, IoError>;   // a product build output: image, build_report, impl_result, bitstream
    pub fn write_cache(&self, key: &Sha256, bytes: &[u8]) -> Result<(), IoError>;    // the run cache under .lithos/ (10.1, Scheduling)
    pub fn rewrite_source(&self, path: &Path, bytes: &[u8]) -> Result<(), IoError>;  // `lithos fmt` only
    pub fn put_blob(&self, bytes: &[u8]) -> Result<BlobRef, IoError>;                // the only blob write (N14-L217)
    pub fn apply_gc(&self, plan: &GcPlan) -> Result<GcReport, IoError>;              // deletes what regolith_store::gc_plan lists; GcReport { deleted: Vec<Sha256>, bytes: u64 }, a blob already absent counted as deleted (N14-L262)
    pub fn lock(&self) -> Result<LockGuard, IoError>;                                // lithos.lock.lck advisory lock: M00109 lock_busy
}
impl LockGuard {
    pub fn read(&self) -> Result<Lock, Vec<Diagnostic>>;                             // regolith_carry::Lock::parse over the file bytes
    pub fn replace(self, l: &Lock) -> Result<(), IoError>;                           // Lock::print, temp-and-rename
}
pub fn verify_view(path: &Path) -> Result<(), Diagnostic>;       // M00103 view_hand_edited
pub fn merge_driver(base: &[u8], ours: &[u8], theirs: &[u8]) -> MergeResult;
pub fn init(root: &Path) -> Result<(), IoError>;                 // .gitattributes eol=lf for derived/** and *.lart; refuses outside a clone: M00121 not_a_clone
pub fn scan_proof_files(root: &Path) -> Vec<PathBuf>;            // Proof@1 files in the tree outside .lithos/: R26204 proof_hand_written, raised by lithos-cli before the join (LV-12)
pub enum IoError { Refused { rel: String, why: String }, Host { path: String, text: String } }   // N14-L428
```
`BlobRef` is `regolith-store`'s. `IoError::Refused` is a path the method does not write (for `write_artifact`, one outside `derived/`, absolute or holding `..`): a defect of the caller, class 3, nothing written. `IoError::Host` is the host refusing (permission, a full disk): class 2, printed by N14-L427, an earlier file at the path left whole. Frozen as stubs for slice 3 (N14-L428): `new` and `write_artifact`; the rest of the block lands with T17.
Invariants: the only crate that opens a file for writing, and `tools/write_lint.py` has no exception list; every write is temp-and-rename; the lock type and its text form are `regolith_carry::Lock` (N14-L213), this crate adds the file protocol only. Cases: `M00103 view_hand_edited`, `M00108 lock_conflict_markers`, `M00109 lock_busy`, `M00121 not_a_clone`; the two-writer scenario tests; the merge-driver corpus `conformance/lithos/lock/merge/`.

### IC-MAGNETITE (`magnetite`, T18)
```rust
pub fn read_manifest(path: &str, bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>>;   // the root manifest; edition 0.1 grammar; an unknown key prints the nearest names; `path` is a label, never opened (N14-L419)
pub fn read_package(path: &str, bytes: &[u8]) -> Result<Package, Vec<Diagnostic>>;     // a member or package manifest: the `[package]` table of 10.2 (N14-L419)
pub fn resolve(m: &Manifest, lock: &Lock) -> Result<Resolution, Vec<Diagnostic>>;   // path packages by hash; offline; Lock is regolith_carry::Lock
pub fn lock_entries(r: &Resolution) -> Vec<LockEntry>;                      // data (regolith_carry::LockEntry); the caller writes them through lithos-io (IP-11)
pub fn verify_lock(lock: &Lock, r: &Resolution) -> Vec<Diagnostic>;         // M00101 lock_mismatch
pub fn package_row(r: &Resolution, pkg: &str, row: &str) -> Result<RowRef, Diagnostic>;   // the read-only resolver products use (IP-5)
pub struct Manifest { pub edition: String, pub members: Vec<String>, pub toolchain: Toolchain, pub dependencies: Vec<Dependency>,
                      pub products: Vec<ProductTable>, pub unread: Vec<(String, Span)> }   // N14-L428
pub struct Toolchain { pub lithos: String, pub build: Vec<(String, String)> }             // (platform, sha256:<hash>)
pub struct Dependency { pub name: String, pub version: String, pub path: Option<String>, pub span: Span }
pub struct ProductTable { pub product: String, pub version: String, pub span: Span }
pub struct Package { pub name: String, pub version: String, pub products: Vec<String>, pub files: Vec<String>,
                     pub unread: Vec<(String, Span)> }
```
Every `Vec` keeps the order written. `unread` holds the keys of the 10.2 grammar a reader parses and does not model yet (`stores`, `ledger_store`, `operators`, `labs`, `cc`, product keys past `version`, `requires`), dotted, in file order; the caller refuses each as a tool defect naming it, never as a user diagnostic (N14-L428). Frozen as stubs for slice 3: the two readers and these records; `resolve`, `lock_entries`, `verify_lock` and `package_row` land with T18.
Semantics: [10 Tools](../10_tools/README.md) (manifest, packages, keys, adapters). Invariants: decides nothing about the ledger; opens no file (the caller passes bytes, and `path` is the workspace-relative label with `/` separators that every span of the two readers carries, so a diagnostic leaves them with a whole span; the positions of a missing key are those of 10.1, Spans of findings outside a source file; decision N14-L419); the manifest is the trust boundary. Cases: the T18 codes (14.3.6), `M00101 lock_mismatch` and `M00113 toolchain_mismatch` among them.

### IC-LIR (`quartzite-lir`, T23 stage S1)
Purpose: `LIR@1`, what stage 6 hands to a backend: the unit type, the canonical text, the verifier, the reference interpreter. Semantics, rule ids and the text grammar: [quartzite 29.5.1 and 29.5.7](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md). Decisions N14-L399, N14-L405 (the crate), N14-L409, N14-Q223, N14-Q224, N14-Q230, N14-Q231, N14-Q235. Dependencies: `regolith-diag` (`Symbol`) only; `quartzite-mid` produces `LirUnit` values and depends on this crate, never the reverse.
```rust
pub struct LirUnit { pub name: Symbol, pub context: Symbol, pub spaces: Vec<LirSpace>, pub data: Vec<LirData>,
                     pub fns: Vec<LirFn>, pub bounds: Vec<BoundRow>, pub ranges: Vec<RangeRow>,
                     pub windows: Vec<WindowRow>, pub spans: Vec<SpanRow> }      // field order is text order (29.5.7)
pub struct InstrRef { pub func: Symbol, pub block: u32, pub line: u32 }           // `@<fn> b<k>.<i>`
pub enum LirRule { LV1, LV2, LV3, LV4, LV5, LV6, LV7, LV8, LV9, LV10, LV11, LV12, LV13, LV14, LV15 }
pub struct Refusal { pub rule: LirRule, pub unit: Symbol, pub at: Option<InstrRef>, pub detail: String }
pub struct ForeignSym { pub sym: Symbol, pub params: Vec<LirTy>, pub result: Option<LirTy>, pub space_bits: u8 }   // a 41.10a symbol

pub fn parse_unit(text: &[u8]) -> Result<LirUnit, Refusal>;      // LV10 on a text that is not canonical; no other rule is judged here
pub fn print_unit(unit: &LirUnit) -> Vec<u8>;                    // canonical; print_unit(parse_unit(t)) == t
pub fn verify_unit(unit: &LirUnit) -> Vec<Refusal>;              // the per-unit clauses of LV1 to LV9, LV11 to LV15
pub fn verify_build(units: &[LirUnit], foreign: &[ForeignSym]) -> Vec<Refusal>;   // the whole-build clauses of LV4, LV11, LV13; units in unit order
pub struct VerifiedBuild<'a> { /* private: only verify_all makes one */ }
impl<'a> VerifiedBuild<'a> { pub fn units(&self) -> &'a [LirUnit]; pub fn foreign(&self) -> &'a [ForeignSym]; }
pub fn verify_all<'a>(units: &'a [LirUnit], foreign: &'a [ForeignSym]) -> Result<VerifiedBuild<'a>, Vec<Refusal>>;   // verify_unit on each, then verify_build

pub struct Extent { pub lo: u64, pub hi: u64, pub load: Option<u64> }             // LK8
pub struct AddressMap { pub symbols: BTreeMap<Symbol, u64>, pub stack: Extent,
                        pub extents: BTreeMap<(Symbol, SectionKind), Extent> }     // LI1; keyed by region and kind
pub enum SectionKind { Vectors, Code, Rodata, Data, Bss, Noinit }                 // the order of LK4
pub enum RamMode { Initialised, Reset }                                           // LI1, LI6
pub struct LirValue { pub ty: LirTy, pub bits: u64 }
pub struct ForeignCall { pub result: Option<LirValue>, pub writes: Vec<(u64, Vec<u8>)> }
pub struct InterpRun<'a> { pub build: &'a VerifiedBuild<'a>, pub entry: &'a Symbol, pub args: &'a [LirValue],
                           pub map: &'a AddressMap, pub ram: RamMode, pub step_limit: u64 }
pub trait InterpWorld {                                                           // the script of LI1; a fake at `sim` (29.5.6)
    fn load(&mut self, space: &Symbol, addr: u64, width: u8) -> Option<u64>;     // None: the script is empty, the run ends `script_end`
    fn store(&mut self, space: &Symbol, addr: u64, width: u8, value: u64);
    fn foreign(&mut self, sym: &Symbol, args: &[LirValue]) -> Option<ForeignCall>;
    fn wait(&mut self) -> bool { true }                                           // LI8: false ends the run `Idle` after this `wait` (N14-L411)
}
pub enum AccessClass { Volatile, Mmio1 }
pub enum TraceEvent { Access { class: AccessClass, store: bool, space: Symbol, addr_bits: u8, addr: u64, width: u8, value: u64 },
                      MaskRaise { level: u32 }, MaskRestore, Wait, Barrier, SpSet { addr: u64, addr_bits: u8 },
                      Foreign { sym: Symbol, args: Vec<LirValue> }, InvalidOp { at: InstrRef } }
pub enum FactRow { Range { func: Symbol, value: u32 }, Bound { func: Symbol, block: u32 }, SlotInit, RamInit, AccessOutsideItem }
pub enum TraceEnd { Ret(Option<LirValue>), Trap(u32), FactViolated(FactRow), ScriptEnd, StepLimit, Idle }   // Idle: LI8
pub struct LirTrace { pub events: Vec<TraceEvent>, pub end: TraceEnd }
pub enum InterpError { MalformedCase(String), Unsupported(&'static str) }         // `unsupported(float)` until stage S3 (LI7)
pub fn interpret(run: &InterpRun<'_>, world: &mut dyn InterpWorld) -> Result<LirTrace, InterpError>;
pub fn print_trace(t: &LirTrace) -> Vec<u8>;                                         // the trace text of 29.5.7
pub struct ScriptWorld { /* loads, foreign calls: the `script` and `[[foreign]]` of a corpus case */ }
impl ScriptWorld { pub fn new(loads: Vec<u64>, foreign: Vec<ForeignCall>) -> ScriptWorld;
                   pub fn with_waits(self, n: u64) -> ScriptWorld; }                // LI8 `waits = n`; 0 states none
pub struct LirMemory { /* private: the bytes of every item and extent of one build under one address map (LI9) */ }
impl LirMemory { pub fn new(build: &VerifiedBuild<'_>, map: &AddressMap, ram: RamMode) -> LirMemory; }
pub fn interpret_in(run: &InterpRun<'_>, mem: &mut LirMemory, world: &mut dyn InterpWorld) -> Result<LirTrace, InterpError>;
                                                                                 // LI9: `run.ram` is not read; `interpret(run, w)` is `interpret_in` on `LirMemory::new(run.build, run.map, run.ram)`
```
`LirSpace`, `LirData`, `LirFn`, `LirTy`, `BoundRow`, `RangeRow`, `WindowRow` and `SpanRow` hold exactly what their line of the 29.5.7 grammar holds; their fields are the owning task's. An operation that can trap holds its `site` (29.5.1 Trap sites, N14-L409). A `ForeignSym` has `space_bits` 32 in this edition (29.5.1). `addr_bits` of an `Access` or `SpSet` event is the `bits` of its space (the unit's `stack` space for `SpSet`), which `print_trace` uses for the address digits of LI2 (N14-L410). Invariants: every function is a pure function of its arguments and opens no file; maps are `BTreeMap` (OB6); the interpreter uses no host float (LI7); a backend takes a `VerifiedBuild`, so "verified before any backend runs" is a type fact; a refusal is a defect of stage 6 and never becomes a user diagnostic (the driver reports exit class 3). Cases: `conformance/quartzite/_toolchain/lir/` (accept, build, one refused unit per rule LV1 to LV15) and `interp/` (29.5.7).

### IC-OBJ (`quartzite-obj`, `quartzite-mc`, `quartzite-native`, `quartzite-link`, `quartzite-rt`, `quartzite-emit`, `qz`; T23 stage S2)
Purpose: `Obj@1`, what a backend hands to the linker; the image and its annotation, what stage 9 reads; the instruction table all three share. Semantics and rule ids: [quartzite 29.5.2 to 29.5.5 and 29.5.7](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md). Decisions N14-L399, N14-L405, N14-L409, N14-Q225, N14-Q226, N14-Q229, N14-Q231, N14-Q232, N14-Q236 to N14-Q239.
```rust
// quartzite-mc: the instruction tables (29.5.4)
pub struct McTable { /* rows: name, operand fields with ranges, word patterns, cycle row and its `source`, relocation kinds, pad bytes, veneer */ }
pub fn thumb() -> &'static McTable;
pub struct McInstr { pub row: Symbol, pub operands: BTreeMap<Symbol, i64> }
pub enum McError { RowUnknown, OperandMissing(Symbol), OperandOutOfRange(Symbol) }
pub enum Decoded { Row { instr: McInstr, words: u8 }, Undefined }
pub fn encode(table: &McTable, i: &McInstr) -> Result<Vec<u16>, McError>;        // MC1
pub fn decode(table: &McTable, words: &[u16]) -> Decoded;                         // MC2; reads one or two words
pub fn cycles(table: &McTable, i: &McInstr) -> Option<CycleRow>;                  // None: the row has no `source`, so no bound that reads it is `proved`

// quartzite-obj: the two records and their encoding (29.5.7 Record encoding)
pub struct Obj { pub unit: Symbol, pub arch: Symbol, pub context: Option<Symbol>, pub provenance: Provenance,
                 pub sections: Vec<ObjSection>, pub symbols: Vec<ObjSymbol>, pub relocs: Vec<ObjReloc>,
                 pub frames: Vec<FrameRow>, pub block_map: Vec<BlockRow>, pub calls: Vec<CallRow>,
                 pub windows: Vec<ObjWindow>, pub contracts: Vec<ContractSite>, pub lines: Vec<LineRow> }
pub enum Provenance { FirstParty, Foreign { block: Symbol, sha256: Sha256 } }
pub enum ObjRule { OB1, OB2, OB4, OB5, OB7 }                                      // OB3 and OB6 are tested properties, not validations
pub fn obj_to_json(o: &Obj) -> Vec<u8>;                                           // canonical JSON, "v": "1"
pub fn obj_from_json(bytes: &[u8]) -> Result<Obj, String>;
pub fn validate_obj(o: &Obj, unit: Option<&LirUnit>, table: &McTable) -> Vec<ObjRule>;   // OB2 and OB7 need the unit; a foreign import passes None
pub struct Annotation { pub image: Sha256, pub functions: Vec<AnnFn>, pub blocks: Vec<AnnBlock>, pub calls: Vec<AnnCall>,
                        pub windows: Vec<AnnWindow>, pub contracts: Vec<AnnContract>, pub lines: Vec<AnnLine> }   // no ranges, no backend id
pub fn annotation_to_json(a: &Annotation) -> Vec<u8>;
pub fn annotation_from_json(bytes: &[u8]) -> Result<Annotation, String>;

// quartzite-native (and the test-only `cc` backend): stage 7
pub enum BackendDefect { Unsupported(&'static str), Internal(String) }           // never a user diagnostic
pub trait Backend {
    fn id(&self) -> Symbol;                                                       // `native(<arch>)` or `cc(<pin>)`
    fn lower(&self, build: &VerifiedBuild<'_>, unit: &LirUnit, table: &McTable) -> Result<Obj, BackendDefect>;   // OB1 to OB7
}
pub fn native_thumb() -> impl Backend;                                           // slice 1: id `native(thumbv7em)`, Obj.arch `thumbv7em` (29.5.2)

// quartzite-link: stage 8
pub struct RegionTable { pub arch: Symbol, pub regions: Vec<Region>, pub place: BTreeMap<Symbol, Symbol>,
                         pub stack_region: Symbol, pub stack_size: u64,
                         pub stack_top: Option<u64> }                             // the `regions.toml` of 29.5.7; `stack_top` the fixed stack's `hi`, `None` the region's top (N14-Q260, N14-L416)
pub struct LinkInput<'a> { pub objs: &'a [Obj], pub regions: &'a RegionTable, pub table: &'a McTable }   // objs in unit order (LK4)
pub struct Image { pub elf: Vec<u8>, pub hex: Option<Vec<u8>>, pub bin: Option<Vec<u8>>, pub map: Option<Vec<u8>> }   // LK6; `elf` alone until stage S3
pub struct Linked { pub image: Image, pub annotation: Annotation, pub map: AddressMap, pub veneers: u32 }
pub fn link(input: &LinkInput<'_>) -> Result<Linked, Vec<Diagnostic>>;           // LK1 to LK8; Q88002 placement_region_overlap, Q88003 region_capacity_exceeded, Q88005 region_overlap
pub fn import_elf(bytes: &[u8], block: &Symbol) -> Result<Vec<Obj>, Vec<Diagnostic>>;   // Q84421 extern_object_escapes, Q84423 extern_relocation_unsupported

// quartzite-rt: startup as a unit (29.5.5)
pub enum InitStep { Zero { region: Symbol }, Copy { region: Symbol } }
pub enum Idle { Wait, Spin }
pub struct StartupSpec { pub arch: Symbol, pub space: Symbol, pub vectors: Vec<Option<Symbol>>, pub early: Option<Symbol>, pub park: Option<Symbol>,
                         pub init: Vec<InitStep>, pub entry: Symbol, pub idle: Idle }   // early: the 24.2 entry phase, called before the first init step (N14-Q241)
pub fn startup_unit(spec: &StartupSpec) -> LirUnit;                              // plain LIR@1; passes verify_all like any unit; how the spec is read: 29.5.5

// quartzite-emit: stage 9
pub enum An3 { Undecodable, BranchLeavesRow, TargetNotAStart, EndMismatch, IndirectBranch, PoolLoadOutsidePool, BranchIntoPoolOrPad }
pub enum An6 { LoopWithoutBound, Irreducible, BoundOnNonLoop }
pub enum An7 { HashMismatch, NotElf, RegionsDiffer { region: Symbol } }
pub enum An9 { StepMissing, StepOutOfOrder, EarlyLoad, AddressUnknown, InitBoundMismatch }
pub enum An10 { OutsideRegion, Overlap, DataLoadRegion, ExecOutsideCode, InRamRegion, AddressFieldsDiffer }
pub enum An11 { Overlap, OutsideRam, Misaligned, StackAlign }
pub enum VerifyDefect { AN2 { addr: u64 }, AN3 { addr: u64, why: An3 }, AN4 { func: Symbol, read: u32, stated: u32 },
                        AN6 { func: Symbol, why: An6 }, AN7 { why: An7 },
                        AN8 { word: u32 }, AN8Table, AN9 { cause: An9, addr: u64 }, AN10 { addr: u64, cause: An10 },
                        AN11 { extent: Symbol, cause: An11 } }   // AN7 defects are the only defects of their run (N14-L575)
pub struct VerifiedImage { pub trusted_rows: Vec<Symbol> }                        // AN5: what a grade line must name, spelled as AN5 says
pub fn verify_image(elf: &[u8], ann: &Annotation, table: &McTable, regions: &[Region]) -> Result<VerifiedImage, Vec<VerifyDefect>>;   // takes no Obj and no backend id (AN1); `regions` is the region table as the facts give it (second source, AN7)

// qz (library half of the driver): the seam the build tests call in process
pub enum BuildFailure { LirRefused(Vec<Refusal>), Backend(BackendDefect), Link(Vec<Diagnostic>), Stage9(Vec<VerifyDefect>) }
pub fn build_units(units: &[LirUnit], foreign: &[ForeignSym], backend: &dyn Backend, regions: &RegionTable, table: &McTable)
    -> Result<Linked, BuildFailure>;                                              // verify_all, lower each unit, link, verify_image
```
Amended by decision N14-L411 (ticket W8M4QBE) before slice 2 code: `StartupSpec.early`, `TraceEnd::Idle`, `InterpWorld::wait`, `ScriptWorld::with_waits`, `LirMemory` and `interpret_in` (IC-LIR above). The dev-only emulator follows them (`quartzite-emu`: a machine that keeps its RAM between runs, an entry run, the `wfi` count; 29.5.1 LI5); its signatures are the owning task's and no shipped crate reads them. The seam from source, `build_program`, and the stage 0 to 6 signatures it orders are IC-QZ, below (decision N14-L412).
`ObjSection`, `ObjSymbol`, `ObjReloc`, `FrameRow`, `BlockRow`, `CallRow`, `ObjWindow`, `ContractSite`, `LineRow`, the `Ann*` rows, `Region` and `CycleRow` hold exactly the fields of their rows in 29.5.2, 29.5.3 and 29.5.7; `AddressMap`, `LirUnit`, `VerifiedBuild`, `Refusal` and `ForeignSym` are IC-LIR's. Invariants: pure functions of their arguments; no function opens a file (the driver passes bytes and writes through `lithos-io`); no process is spawned; `Annotation` has no field that tells one backend from another and `verify_image` takes neither an `Obj` nor a `Backend` (AN1); `Linked.map` is the address map LI5 hands to the interpreter and the emulator; `quartzite-native` and the `cc` backend do not depend on each other; stage 9 in `quartzite-emit` depends on `quartzite-obj` and `quartzite-mc` and imports no backend (the test-only `cc` backend is behind the cargo feature `cc_oracle` of that crate, off in every shipped build, and no stage-9 module names it). The LI5 emulator is the dev-only crate `quartzite-emu` (`pub fn run_image(elf: &[u8], map: &AddressMap, world: &mut dyn InterpWorld, table: &McTable) -> Result<LirTrace, InterpError>`), a dependency of tests only. Cases: `conformance/quartzite/_toolchain/mc/thumb/vectors.tsv` (MC1, MC2), `link/`, `e2e/` (the skeleton first); `Q88003 region_capacity_exceeded`, `Q88005 region_overlap`, `Q84423 extern_relocation_unsupported`, `Q94421 image_object_unprovenanced`.

### IC-QZ (`quartzite-front`, `quartzite-mid`, `qz`; T21, T22, slice 2)
Purpose: the stages between source bytes and `LIR@1` units, and the seam that orders them before `build_units`. Semantics: [quartzite 16.1b](../../quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md) (fact files), [cuprite 7.12](../../cuprite/7_12_netlist_demand_select.md) (the carry fields), [quartzite 29.1 and 29.5.5](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md) (stages, generated units, startup order, the unchecked list). Decisions N14-L412, N14-Q244 to N14-Q252; bumped by N14-L414 and N14-L415 (ticket ~QN4FGE8: N14-Q253, N14-Q254, N14-Q256), N14-L417 and N14-L428 (slice 3, the command line block below); N14-L503 consolidates every additive bump after N14-L428 (the list below the code block). Frozen for the subset of the first from-source slice (one `use`, `policy`, `runtime`, `let`, `task`, `run`, `watchdog`); the stubs are the reference for every field (`crates/quartzite/quartzite-front/src/types.rs`, `crates/quartzite/quartzite-mid/src/types.rs`), and a construct outside the subset is `Unsupported`, never a silent accept.
```rust
// quartzite-front: stages 0 to 2. Opens no file.
pub struct File<'a> { pub path: &'a str, pub bytes: &'a [u8] }       // path as a span prints it, workspace-relative
pub enum FrontDefect { Unsupported(String), UnsupportedAt(Refusal), Internal(String) }   // exit class 3
pub struct Refusal { pub form: String, pub span: Span, pub what: String }   // a source construct outside the subset, located (N14-L417)
pub enum FrontFailure { User(Vec<Diagnostic>), Defect(FrontDefect) }

pub struct FactDb { /* private */ }
pub fn compile_facts(files: &[File<'_>]) -> Result<FactDb, FrontFailure>;        // 16.1b; the kind of a file is its first entry
impl FactDb {
    pub fn arch(&self) -> &ArchFacts;                                 // isa, masking, task_level, atomic_width, extent_align, entry_return, vector_base, level_bits, idle
    pub fn part(&self) -> &Symbol;                                    // the first identity of the `part:` entry (N14-Q256)
    pub fn is_for(&self, identity: &Symbol) -> bool;                  // the `part:` entry states it (N14-Q256)
    pub fn region(&self, name: &Symbol) -> Option<&RegionFact>;       // space, space_bits, lo, hi, caps
    pub fn image(&self, name: &Symbol) -> Option<&ImageFact>;         // region, lo, hi
    pub fn vector(&self, source: &Symbol) -> Option<&VectorFact>;     // word, level, enable, pend
    pub fn vector_words(&self) -> u32;
    pub fn level_value(&self, level: u32) -> Option<u64>;             // the value of a level field for derived level k
    pub fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact>;   // block, space, base, extent, time_source, vector, gate, kernel, start
    pub fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact>;   // offset, bits, access, fields
    pub fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<&SequenceFact>;  // params, steps (Write, Await, WriteParam), settle (N14-Q253)
    pub fn divide(&self, block: &Symbol, param: &Symbol) -> Option<&DivideFact>;     // reg, field, by (N14-Q254)
    pub fn cache(&self, name: &Symbol) -> Option<&CacheFact>;
    pub fn caches(&self) -> &[CacheFact];                             // the part's `caches`, empty for none (N14-Q259, N14-L416)
    pub fn reset_cause(&self) -> Option<&ResetCauseFact>;             // read, clear, map
    pub fn runtime_default(&self) -> Option<&Runtime>;
    pub fn clock_plan(&self, sysclk_hz: &Exact) -> Result<&ClockPlan, Vec<Diagnostic>>;   // the `clock_solved` entry, `apply` a list (N14-Q253); Q07121 fact_clock_node_missing
}

pub struct Board { /* private: the accepted carry joined with the facts of the part it mounts */ }
pub fn bind_board(alias: &Symbol, carry: &Carry, facts: &FactDb) -> Result<Board, FrontFailure>;
impl Board {
    pub fn alias(&self) -> &Symbol;  pub fn mcu(&self) -> &Symbol;  pub fn mcu_identity(&self) -> &Symbol;
    pub fn pin(&self, net: &Symbol) -> Option<&PinFact>;              // pin, port, bit, role, active_high, safe_high
    pub fn unused(&self) -> Option<UnusedMode>;  pub fn has_identity(&self) -> bool;
    pub fn sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure>;   // the one run clock; a front failure is returned, never swallowed (N14-L503)
    pub fn fact_base(&self) -> &FactBase;                             // the accepted carry as IC-TIR carry 0, for resolve_and_type (N14-L414)
}

pub struct Checked { pub program: Symbol, pub tir: Tir, pub items: Items }
pub fn check_program(program: &Symbol, sources: &[File<'_>], board: &Board, facts: &FactDb)
    -> Result<Checked, FrontFailure>;                                 // parse, lower, resolve_and_type, the item readers
pub struct Items { pub policy: Policy, pub runtime: Option<Runtime>, pub lets: Vec<Let>, pub tasks: Vec<Task>,
                   pub runs: Vec<Run>, pub root: Option<Root> }       // source order kept in every Vec
pub struct Runtime { pub tick: Option<Tick>, pub dispatch: Vec<Symbol>, pub budget_timer: Option<Symbol>,
                     pub stack: Option<(Symbol, u64, u64)>, pub frames: Option<Symbol>, pub init: Vec<Init>,
                     pub vectors: Option<Symbol>, pub cache: Option<Vec<Symbol>>, pub idle: Option<IdleMode>, pub fpu: Option<Fpu>,
                     pub panic: Option<Panic>, pub timing: Option<Timing>, pub span: Span }   // an unwritten entry is None or empty; `cache: none` is Some([]) (N14-L416)
pub struct Task { pub name: Symbol, pub params: Vec<Param>, pub states: Vec<State>, pub body: Vec<Stmt>, pub span: Span }
pub enum Stmt { Assign { state: u32, value: Expr, span: Span }, PinSet { param: u32, value: Expr, span: Span },
                BoardPath { path: Symbol, span: Span } }              // BoardPath: a task names `<alias>.<path>` directly; stage 3 raises Q34018 (N14-L416)
pub enum Expr { Bool(bool), State(u32), Not(Box<Expr>) }
pub struct Run { pub task: Symbol, pub args: Vec<Symbol>, pub every_s: Exact, pub deadline_s: Exact, pub budget_s: Exact, pub span: Span }
pub struct Root { pub watchdog: Symbol, pub every_s: Exact, pub startup_s: Exact, pub leaves: Vec<Symbol>, pub span: Span }

// quartzite-mid: stages 3 to 6. Depends on quartzite-front and quartzite-lir; not on quartzite-rt or quartzite-link.
pub enum MidDefect { Unsupported(String), UnsupportedAt(Refusal), Internal(String) }   // exit class 3; UnsupportedAt: N14-L428
pub enum MidFailure { User(Vec<Diagnostic>), Defect(MidDefect) }
pub struct Graph { /* private */ }
pub fn context_graph(c: &Checked, board: &Board, facts: &FactDb) -> Result<Graph, MidFailure>;   // stage 3
impl Graph {
    pub fn contexts(&self) -> &[Context];                             // name, kind, level, vector, dispatched_by, releases; unit order
    pub fn taken(&self) -> &[Taken];                                  // resource, demander, extent; ledger order
    pub fn ledger_line(&self) -> String;                              // `runtime: tick, 1 level, monitor, supervision`
    pub fn unchecked(&self) -> &[&'static str];                       // 29.5.5, decision N14-Q252
}
pub struct BootPlan { pub arch: Symbol, pub space: Symbol, pub vectors: Vec<Option<Symbol>>, pub early: Option<Symbol>, pub park: Option<Symbol>,
                      pub init: Vec<Init>, pub entry: Symbol, pub idle: IdleMode }   // qz maps it to IC-OBJ StartupSpec
pub struct Lowered { pub units: Vec<LirUnit>, pub foreign: Vec<ForeignSym>, pub boot: BootPlan }   // every unit but `startup`, in unit order
pub fn lower(c: &Checked, g: &Graph, board: &Board, facts: &FactDb) -> Result<Lowered, MidFailure>;   // stages 4 to 6

// qz (lib): the seam from source, beside build_units
pub struct ProgramInput<'a> { pub program: &'a Symbol, pub sources: &'a [File<'a>], pub carries: &'a [File<'a>],
                              pub facts: &'a [File<'a>] }
pub struct Built { pub units: Vec<LirUnit>, pub foreign: Vec<ForeignSym>, pub regions: RegionTable, pub linked: Linked,
                   pub ledger_line: String, pub taken: Vec<(Symbol, u64, u64)>, pub unchecked: Vec<&'static str> }
pub enum ProgramFailure { User(Vec<Diagnostic>), Front(FrontDefect), Mid(MidDefect), Build(BuildFailure) }
pub fn region_table(c: &Checked, facts: &FactDb) -> Result<RegionTable, ProgramFailure>;   // regions, `place`, stack from `runtime`
pub fn build_program(input: &ProgramInput<'_>, backend: &dyn Backend, table: &McTable) -> Result<Built, ProgramFailure>;
// compile_facts, parse and accept the carry, bind_board, check_program, context_graph, lower, startup_unit, region_table, build_units
```
`Symbol`, `Span` and `Diagnostic` are `regolith-diag`'s; `Exact` is `regolith-num`'s; `Carry` is `regolith-carry`'s; `Tir` and `FactBase` are IC-TIR's; `LirUnit` and `ForeignSym` are IC-LIR's; `Backend`, `McTable`, `RegionTable`, `Linked` and `BuildFailure` are IC-OBJ's, and `BuildFailure` is unchanged. The fact, board and item records not printed above (`ArchFacts`, `RegionFact`, `ImageFact`, `VectorFact`, `PeripheralFact`, `RegisterFact`, `FieldFact`, `SequenceFact`, `SeqStep`, `SeqValue`, `DivideFact`, `CacheFact`, `ResetCauseFact`, `ClockPlan`, `PinFact`, `Policy`, `Tick`, `Init`, `Let`, `Param`, `State`, `Context`, `Taken`) hold exactly the fields of the stub files. Invariants: every function is pure in its arguments (no file, no clock, no environment, no process); equal inputs give equal outputs byte for byte; `Vec` order is source order or the order a fact file or carry states, never the spelling of a name (CANON K80 clause 9); a `User` failure holds registered codes only; a construct of a program source outside the subset is `UnsupportedAt` (`FrontDefect` at stages 0 to 2, `MidDefect` at stages 3 to 6, N14-L428) with the file, line and column of its first byte and a plain-words `what`, and `Display` of `Refusal`, `FrontDefect`, `MidDefect` and `ProgramFailure` prints `<file>:<line>:<col>: not supported by this toolchain: <what>` (N14-L417); `units[0]` of `Built` is `startup`; `Built.unchecked` equals `Graph::unchecked`. Of IC-TIR the stub of `regolith-tir` holds the part this seam calls (`FactBase::load` without its `records` argument, `resolve_use`, `resolve_and_type` without `spine`, `Tir::uses`, `Binding`); the rest of that block lands with T10. In place of a doc test per signature (14.4.2 item 1) each stub crate has one freeze test, `tests/freeze.rs`, that binds every public function to its frozen type and calls none; the invariants are tested by the rows of the packages that implement them (the slice 2 plan section 7). Cases: the from-source `e2e` cases of 29.5.7 (`e2e/baseline`, `e2e/blinky`).

**Bumped since the slice 3 freeze (decision N14-L503): major.** Every bump below but the first item is additive: no frozen name, field set or invariant of it changed. One change is not: `Board::sysclk_hz` is now `sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure>` (ticket ~6698J3F), where the freeze printed `sysclk_hz(&self, mode: &Symbol) -> Option<Exact>`; the argument is gone and a front failure is returned instead of being swallowed (fail closed). A change to a frozen signature is an IC bump (14.4.2 item 3); because it is not additive, the bump is recorded as major, the others as additive. IC-QZ has no consumer outside this workspace yet, so it is a recorded breaking change, not a silent one, and the contract text above prints the real signature. IC-QZ carries no number; the record of a bump is its decision row, the stub and its freeze test (14.4.2 items 1 and 3). Every item is pinned by `tests/freeze.rs` of its crate (N14-L503 added the pins that were missing: `ParamBind.dec`, `FieldBind.dec`, `LatestBind.preempted`, `Raise`, `Cost`, `SpiIn`, `RtInput.spi`, `Args.deny_unchecked`).
- Non-additive: `Board::sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure>` replaces `Board::sysclk_hz(&self, mode: &Symbol) -> Option<Exact>` (N14-L503); pinned by `crates/quartzite/quartzite-front/tests/freeze.rs`.
- `quartzite-front`, typed `fn` and values: `FnItem.typed: Option<FnSummary>`, `FnSummary`, `BodyField`, `BodyBound`, `BodySite`, `Ratio` (N14-L448); `ConstVal::Fixed { mant: i64, frac: u8 }` (N14-L449); `FnSummary.ir: FnIr` with `FnNode`, `FnOp`, `FnRound`, `IrParam` (N14-L450); `SharedItem.value: Option<ConstVal>` (N14-L451).
- `quartzite-front`, task bodies: `ParamTy::Shared`, `Stmt::SharedWrite` (N14-L466); `Expr::Shared`, `Stmt::Lock` (N14-L467); `Stmt::Lock.budget_s` (N14-L468); `Stmt::Return { span }` (N14-L472); `Expr::And` (N14-L476); `Expr::Or` (N14-L477); `Expr::CmpU(CmpOp, a, b)` (N14-L485); `check_test_names`, `Board::has_name`, `Board::names` (N14-L469).
- `quartzite-front`, numbers: `Num` gains `dec: u8`, the decimal scale exponent, the value being `m * 2^-frac * 10^-dec`; every integer, `fixed<iN, frac: f>`, q15 and q31 have `dec = 0`, `pct<u16>` is `frac 0, dec 4` (N14-L491, N14-L492). A ranged `pct<u16, lo%..=hi%>`, `Duty` (the std alias of `pct<u16, 0%..=100%>`) and an annotated `let` of a `fn` body are readers over the same `Num`: no new type (N14-L498; `Q25514 pct_range_invalid`). Saturating and wrapping operators are the existing `Conv` (N14-L489, N14-L499; `Q25515 sat_product_past_63_bits`).
- `quartzite-front`, claims and facts: `LetValue::Usart(UsartTake)`, `UartParity`, `UsartTake` (N14-L470); `LetValue::I2c`, `I2cTake`, `I2cBus`, `TimingFact` (N14-L493); `LetValue::Spi(SpiTake)`, `SpiBus` (N14-L478, N14-L494); `FactDb::pin_af`, `dead_time`, `generator` (N14-Q288); `FactDb::results`, `SenseChain::map_for` (N14-Q290).
- `quartzite-mid`: `BodyInput.fns`, `FnBind`, `ParamBind`, `fn_unit_name`, `fn_symbol` (N14-L452); `BodyInput.counts`, `BodyInput.consts`, `CountBind` (N14-L453); `BodyInput.latest_binds`, `LatestBind` (N14-L454); `ParamBind.angle` (N14-L457); `BodyInput.period_s` (N14-L459); `FieldBind`, `LatestBind.fields`, `FnBind.fields` (N14-L460); `PwmBind.max` (N14-L461); `FnBind.shapes`, `ParamShape` (N14-L462); `LatestBind.preempted` (N14-L467); `LatestBind.raise`, `LatestBind.cost`, `Raise`, `Cost`, `Estimate`, `LockRegion`, `task_unit_regions`, `Lowered.regions` (N14-L468); `RtInput.usart`, `UsartIn` (N14-L470); `RtInput.spi`, `SpiIn` (N14-L494); `ParamBind.dec: u8` and `FieldBind.dec: u8` (N14-L497); `lower_all`, `ContextKind::Event`, `SensorBind`, `Affine` (tickets ~81Q4QK3, ~4JFPNC2, ~7723AJF).
- `quartzite-obj`, `quartzite-emit`: the annotation gains `regions[]`, `extents[]`, `extent_align`, `functions[].root` and `startup` (29.5.3), `VerifyDefect` gains `AN8`, `AN8Table`, `AN9`, `AN10`, `AN11` and `An7::RegionsDiffer` (additive, IC-OBJ); `verify_image` gains the fourth argument `regions` (N14-L575). The signature change is a recorded breaking change of IC-QZ with no outside consumer (precedent N14-L503), not a silent one.
- `qz`: `Args.deny_unchecked: bool`, the opt-in `--deny-unchecked` flag of `check` and `build` (N14-L502; `M00129 unchecked_denied`). `build_program` and `region_table` are unchanged.
- Not part of the contract, so not bumped: the `u32` and `int<a..=b>` readers (N14-L484 to N14-L488) add no type or variant (N14-L485 adds `Expr::CmpU`, listed above); `Q64501 budget_estimate_exceeded` is a diagnostic (N14-L501). Besides the `Board::sysclk_hz` change above, no frozen signature, field or variant was removed, renamed or retyped since N14-L428.

#### IC-QZ, the command line (`qz`; slice 3)
Purpose: `qz check` and `qz build` on a workspace, run by a person. Semantics: [10.1](../10_tools/10_1_lithos_cli.md) (Global flags, Exit codes and machine output, Outcomes without a code, Per-compiler surface), [10.2](../10_tools/10_2_magnetite.md). Decision N14-L428; the holes it rests on are N14-Q263, N14-L418 to N14-L427.
```rust
// qz (lib), module cli: pure
pub enum Verb { Check, Build { variant: Option<String> }, Version }
pub enum Format { Text, Json }
pub struct Args { pub verb: Verb, pub format: Format, pub workspace: Option<String> }
pub enum ArgFailure { User(Vec<Diagnostic>), Unsupported(String) }       // User: M00104 argument_unresolved, span null (N14-L421)
pub fn parse_args(argv: &[String]) -> Result<Args, ArgFailure>;

// module workspace: the only module of qz that reads a file; writes none
pub struct Loaded { /* crate-private: root, manifest, members, path packages, every file read by workspace-relative path */ }
pub enum LoadFailure { User(Vec<Diagnostic>), Unsupported(String), Io(String) }
pub fn find_root(start: &Path) -> Result<PathBuf, LoadFailure>;          // none: M00125 manifest_incomplete, span null (N14-L424)
pub fn load_workspace(root: &Path) -> Result<Loaded, LoadFailure>;

// module select: pure
pub struct Selected<'a> { pub program: Symbol, pub stem: String, pub sources: Vec<File<'a>>, pub carries: Vec<File<'a>>,
                          pub facts: Vec<File<'a>> }                     // stem `@default` or the variant (N14-L422); facts by N14-Q263
impl Selected<'_> { pub fn input(&self) -> ProgramInput<'_>; }
pub fn select_program<'a>(l: &'a Loaded, variant: Option<&str>) -> Result<Selected<'a>, LoadFailure>;

// module source: stages 0 to 3
pub struct Graphed { pub ledger_line: String, pub taken: Vec<(Symbol, u64, u64)>, pub unchecked: Vec<&'static str> }
pub fn check_program_graph(input: &ProgramInput<'_>) -> Result<Graphed, ProgramFailure>;   // build_program cut after context_graph

// module report: pure
pub enum Defect { Unsupported { form: String, at: Option<Span> }, Internal(String) }   // every class 3 cause (N14-L426)
pub struct RunOutcome { pub verb: &'static str, pub selector: Option<String>, pub diagnostics: Vec<Diagnostic>,
                        pub defect: Option<Defect>, pub io: Option<(String, String)>, pub written: Vec<(String, u64, String)>,
                        pub ledger_line: Option<String>, pub unchecked: Vec<&'static str> }   // io: (path, host text), N14-L427
pub struct Rendered { pub stdout: Vec<u8>, pub stderr: Vec<u8>, pub exit: ExitClass }
pub fn render(o: &RunOutcome, f: Format, r: &Registry) -> Rendered;
pub fn artifacts(b: &Built, program: &Symbol, stem: &str) -> Vec<(String, Vec<u8>)>;   // derived/quartzite/<program>/<stem>.{elf,lir,annotation.json}

pub fn run(argv: &[String], cwd: &Path) -> Rendered;                      // all but the process exit
```
`ExitClass` and `Registry` are IC-DIAG's; `File` and `ProgramInput` are IC-QZ's above. Invariants: `parse_args`, `select_program`, `check_program_graph`, `render` and `artifacts` are pure in their arguments; `workspace` reads and never writes; every write goes through `lithos_io::Writer::write_artifact`, and a refused build writes nothing; no stdout byte holds an absolute path, a `\`, a host name or a time; `diagnostics` keep the order the stages raised them; a `User` failure holds registered codes only; `run` never panics outward (a caught panic is `Defect::Internal`, exit class 3). New crate edges: `qz` to `magnetite`, `lithos-io`, `lithos-protocol`, `regolith-hash`; `magnetite` to `regolith-diag`; `lithos-io` to `regolith-store` and `regolith-hash` (all rows of 14.2.2). Freeze: `crates/quartzite/qz/tests/freeze.rs`, `crates/lithos/magnetite/tests/freeze.rs`, `crates/lithos/lithos-io/tests/freeze.rs` bind every function to its type and call none. Cases: rows 101 to 139 of the slice 3 plan section 7.
