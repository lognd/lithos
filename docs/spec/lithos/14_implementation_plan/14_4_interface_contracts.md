# 14.4 Interface contracts

Up: [14 Implementation plan](README.md) | Prev: [14.3 Work breakdown](14_3_work_breakdown.md) | Next: [14.5 First vertical slice](14_5_first_vertical_slice.md)

## 14.4.1 What an interface contract is

An interface contract (IC) is the frozen public shape of one crate or one wire format: its purpose, its Rust signatures, its invariants, the rules it implements, the conformance cases that exercise it, and the task that owns it. The blocks are binding on names, field sets and invariants; exact Rust types (borrowing, generics, error enums, lifetimes) are the owning task's choice (IP-10). Semantics are defined by the chapter cited in each block; where a block and its chapter disagree on meaning, the chapter and [CANON](../registry/CANON.md) win. A kernel contract (IC-NUM to IC-LEDGER, IC-TIME to IC-LSP) has its only Rust block in [4.10 Module inventory](../04_regolith/4_10_module_inventory.md); 14.4.3 holds one index row for it and prints no kernel signature (N14-L210). A `pub` name printed in two blocks of this handoff is a defect: `tools/ic_lint.py` (gate 1) fails on a Rust fence under a kernel contract in this file and on a name defined twice. The workspace and wire blocks (IC-RECORDS, IC-PRODUCER, IC-COSIM, IC-IO, IC-MAGNETITE) have their only block here; their semantics are [10 Tools](../10_tools/README.md), [11 Testing](../11_testing/README.md) and [13 Compiler](../13_compiler/README.md).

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
| IC-LIR, IC-OBJ | `quartzite-mid` (`LIR@1`), `quartzite-native` and `quartzite-link` (`Obj@1`, the image annotation) | T23 | the `native` and `cc` backends, the linker, stage 9 |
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
| IC-SOLVE | not written yet (decision N14-L363 names the crate and its invariants: deterministic, pure Rust, fixed operation order, no fused multiply-add, no platform `libm`, never on a proof path; the signatures are owed before the crate is built) | `regolith-solve` | with T24 | none yet |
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
```
Invariants: the only crate that opens a file for writing, and `tools/write_lint.py` has no exception list; every write is temp-and-rename; the lock type and its text form are `regolith_carry::Lock` (N14-L213), this crate adds the file protocol only. Cases: `M00103 view_hand_edited`, `M00108 lock_conflict_markers`, `M00109 lock_busy`, `M00121 not_a_clone`; the two-writer scenario tests; the merge-driver corpus `conformance/lithos/lock/merge/`.

### IC-MAGNETITE (`magnetite`, T18)
```rust
pub fn read_manifest(bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>>;   // edition 0.1 grammar; an unknown key prints the nearest names
pub fn resolve(m: &Manifest, lock: &Lock) -> Result<Resolution, Vec<Diagnostic>>;   // path packages by hash; offline; Lock is regolith_carry::Lock
pub fn lock_entries(r: &Resolution) -> Vec<LockEntry>;                      // data (regolith_carry::LockEntry); the caller writes them through lithos-io (IP-11)
pub fn verify_lock(lock: &Lock, r: &Resolution) -> Vec<Diagnostic>;         // M00101 lock_mismatch
pub fn package_row(r: &Resolution, pkg: &str, row: &str) -> Result<RowRef, Diagnostic>;   // the read-only resolver products use (IP-5)
```
Semantics: [10 Tools](../10_tools/README.md) (manifest, packages, keys, adapters). Invariants: decides nothing about the ledger; opens no file (the caller passes bytes); the manifest is the trust boundary. Cases: the T18 codes (14.3.6), `M00101 lock_mismatch` and `M00113 toolchain_mismatch` among them.

### IC-LIR, IC-OBJ (`quartzite-mid`, `quartzite-native`, `quartzite-link`, T23)
No Rust block yet: the signatures are owed before backend code (decision N14-L399). Semantics, field sets and rule ids: [quartzite 29.5](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md). Shape: `parse` and `print` of the `LIR@1` text (LV10), `verify(unit) -> Vec<RuleId>` (LV1 to LV9, LV11 to LV13, decision N14-Q223), `interpret(unit, fn, args, script) -> Trace` (LI1 to LI7, N14-Q224), `Backend::lower(unit) -> Obj` (OB1 to OB7, N14-Q225), `import_elf(bytes) -> Obj` (N14-Q229), `link(objs, regions) -> (Image, Annotation)` (LK1 to LK7, AN1 to AN6, N14-Q226). Build order S1 to S4 (N14-Q228). Invariants: pure functions of their arguments; open no file; no backend id in the annotation. Cases: one refused unit per LV rule, interpreter traces, `mc` vectors (MC1, MC2), link cases, `Q84423 extern_relocation_unsupported`; the corpus home is the conformance owner's.
