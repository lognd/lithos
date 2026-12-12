# 14.4 Interface contracts

Up: [14 Implementation plan](README.md) | Prev: [14.3 Work breakdown](14_3_work_breakdown.md) | Next: [14.5 First vertical slice](14_5_first_vertical_slice.md)

## 14.4.1 What an interface contract is

An interface contract (IC) is the frozen public shape of one crate or one wire format: its purpose, its Rust signatures, its invariants, the rules it implements, the conformance cases that exercise it, and the task that owns it. The blocks below are binding on names, field sets and invariants; exact Rust types (borrowing, generics, error enums, lifetimes) are the owning task's choice (IP-10). Semantics are defined by the chapter cited in each block; where a block and its chapter disagree on meaning, the chapter and [CANON](../registry/CANON.md) win. The kernel blocks (IC-NUM to IC-LEDGER, IC-TIME to IC-LSP) also appear in [4.10 Module inventory](../04_regolith/4_10_module_inventory.md) under the same ids; the two copies carry the same names, and on a difference of meaning 4.10 wins. The workspace and wire blocks (IC-RECORDS, IC-PRODUCER, IC-COSIM, IC-IO, IC-MAGNETITE) have their only block here; their semantics are [10 Tools](../10_tools/README.md), [11 Testing](../11_testing/README.md) and [13 Compiler](../13_compiler/README.md).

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
| IC-PROFILE, IC-CHECK | `regolith-profile`, `regolith-checkers` | T11 | lti, network, obligation, products, producers |
| IC-SYM | `regolith-sym` | T12 | lti, hematite, fluorite, cuprite plant composer, quartzite `linearize` |
| IC-LTI | `regolith-lti` | T13 | quartzite, galena (`discrete_plant`), cuprite |
| IC-NET | `regolith-network` | T14 | cuprite, fluorite, quartzite, `feldspar-net` |
| IC-LEDGER | `regolith-obligation` | T15 | lithos-cli (join), every product (claim IR) |
| IC-RECORDS, IC-PRODUCER, IC-COSIM | `lithos-protocol` | T16 | lithos-cli, products, producers, lithos-sim, simavr adapter |
| IC-IO | `lithos-io` | T17 | lithos-cli, product `build` verbs |
| IC-MAGNETITE | `magnetite` | T18 | lithos-cli, products (read-only) |
| IC-TIME, IC-STRUCT | `regolith-time`, `regolith-structured` | T31 | sched, scenario, quartzite, hematite |
| IC-SCHED, IC-QUERY | `regolith-sched`, `regolith-query` | T32 | quartzite, cuprite |
| IC-RECORDS-SCHEMA, IC-PROTO | `regolith-records`, `regolith-proto` | T33 | tir, products |
| IC-SCENARIO, IC-RNG | `regolith-scenario`, `regolith-rng` | T34 | lithos-sim, products' `test` items, producers |
| IC-LSP | `regolith-lsp` | T39 | product binaries (0.3) |

## 14.4.2 Freezing and bumping a contract

1. **Freeze.** The owning task lands a PR in the stub crate with every `pub` signature of its block, `todo!()` bodies, and one doc test per signature that states the invariant. Reviewers check the shape against the conformance cases that will exercise it ([14.3](14_3_work_breakdown.md)) before approving.
2. **Consume.** Dependent tasks build against the stub. A stub is never a shipped crate; a shipped crate never contains `todo!()`.
3. **Bump.** A change to a frozen name, field set or invariant is an IC bump: one PR that edits this block (markdown first), the stub, and every consumer, with a line in the edition's change report ([14.6.4](14_6_release_plan_and_versioning.md#1464-diagnostic-code-policy-and-change-reports)). The architecture graph ([14.7.6](14_7_licensing_and_docs.md#1476-frob-and-grimble)) records the bump.
4. **Trace.** Each block has an `arch:ic_<name>` anchor; `tools/trace_lint.py` prints the triple (rule or section, IC block, conformance case) for every block and fails on a block with no case.

## 14.4.3 Contracts

### IC-NUM (`regolith-num`, T01)
Purpose: exact magnitudes, dyadic rationals, closed intervals, outward rounding. Semantics: [4 regolith](../04_regolith/README.md), number model.
```rust
pub struct Exact { num: BigInt, den: BigUint /* > 0, lowest terms */, pi_pow: i16 }
impl Exact {
    pub fn from_decimal(s: &str) -> Result<Exact, NumError>;
    pub fn to_shortest_decimal(&self) -> String;
}
pub struct Dyadic { mant: BigInt, exp: i32 }               // mant * 2^exp
pub struct Interval<T> { pub lo: T, pub hi: T }             // closed; lo <= hi always; no PartialEq
impl<T> Interval<T> { pub fn contains(&self, x: &T) -> bool; pub fn within(&self, o: &Interval<T>) -> bool; pub fn overlaps(&self, o: &Interval<T>) -> bool; }
pub fn round_outward(x: &Exact, prec_bits: u32) -> Interval<Dyadic>;   // the caller marks the result conservative
pub fn enclose(x: &Exact, prec_bits: u32) -> Interval<Dyadic>;          // mixed pi powers never collapse to a float
pub enum Mode { Trap, Wrap, Sat }                                        // the one arithmetic-mode enum
```
Invariants: `Exact == Exact` is total; `Interval` has no `==`; `from_decimal(to_shortest_decimal(x)) == x` byte-exactly; no `f64` in any public signature. Cases: `parity/num_units`, `conformance/profile/` rounding entries.

### IC-UNITS (`regolith-units`, T02)
Purpose: dimensions, units, prefixes, log views, affine temperature, kinds. Semantics: [4 regolith](../04_regolith/README.md); [CANON K22](../registry/CANON.md).
```rust
pub struct Dim { exp: [Ratio<i32>; N_BASES] }              // 7 SI + angle + count bases + registered extensions
pub struct Unit { symbol: Symbol, dim: Dim, scale: Exact, offset: Option<Exact> /* affine: degC */ }
pub struct KindId(u32);
pub struct Kind { id: KindId, family: FamilyId, dim: Dim, ops: OpTable }
pub struct UnitTable { /* loaded once per kernel build from data/units.toml plus product fragments */ }
impl UnitTable {
    pub fn parse_unit(&self, s: &str) -> Result<Unit, UnitError>;            // R25313 unit_unknown
    pub fn convert(&self, q: &Quantity, to: &Unit) -> Result<Quantity, UnitError>;   // exact
    pub fn kind_op(&self, a: KindId, op: Op, b: KindId) -> Result<KindId, KindError>; // table lookup; a missing row is a refusal
    pub fn register_fragment(&mut self, product: ProductLetter, toml: &str) -> Result<(), RegistryError>; // kernel build time only
}
pub struct Quantity { mag: Exact, unit: Unit, kind: KindId }
```
Invariants: one table and one literal lexer; prefixes case-sensitive; `m` is never minute; an angle-exponent mismatch is `R25314 angle_exponent_mismatch` with fix-it `.tangential(r)`; products add rows, never rules; `data/units.toml` begins with its `seeded_from` provenance line. Cases: the `R252xx` and `R253xx` cases; `parity/num_units`.

### IC-BAND (`regolith-uncertain`, T03)
Purpose: the affine engine. Semantics: [4 regolith](../04_regolith/README.md); [CANON K5 (E1), K9, K35](../registry/CANON.md).
```rust
pub struct SourceId { instance: InstancePath, site: ContentAddress }   // identity = (instance path, declaring site); two instances of one facet are two sources (4.4)
pub enum SourceForm { Box, Disc, Fresh }
pub struct Source { id: SourceId, form: SourceForm, bound: Exact, dist: Option<Dist> }
pub struct Band<Q> { x0: Exact, terms: Vec<(SourceId, Exact)>, remainder: Exact, kinks: Vec<Kink>, conservative: bool, unit: Unit, _q: PhantomData<Q> }
impl<Q> Band<Q> {
    pub fn wc(&self) -> Interval<Exact>;
    pub fn nominal(&self) -> Exact;
    pub fn sens(&self) -> Vec<Sens>;
    pub fn stat(&self, k_sigma: Exact) -> Result<Interval<Exact>, BandError>;   // R25409 stat_without_distribution
    pub fn q(&self, p: Exact) -> Result<Interval<Exact>, BandError>;
    pub fn coefficient(&self, s: &SourceId) -> Exact;                           // d obs / d s_k, read by the K35 formula
}
pub fn narrows_ok<Q>(new: &Band<Q>, old: &Band<Q>, instrument_res: &Interval<Exact>, serial_hull: &Interval<Exact>, covered_box: &SourceBox) -> Result<(), NarrowRefusal>;  // K5 E1; the refusal prints R26330 narrow_not_enclosed
pub fn hil_debt(claim: &ClaimForm, terms: &[TermRef]) -> Debt;                 // K35; first-order sums marked about; inf on margin <= 0
```
Invariants: `+` and `-` cancel shared sources exactly; a nonlinear step adds a fresh remainder marked conservative; declaring a distribution never changes `.wc`; `.stat` requires every source symmetric; a statistical view is never stored. Cases: the `R254xx` cases; the containment property; `parity/uncertain`.

### IC-HASH (`regolith-hash`, T04)
Purpose: the canonical projection and the K8 hash. Semantics: [CANON K7, K8](../registry/CANON.md); [2.4](../02_boundaries/2_4_interface_catalogue.md).
```rust
pub struct Sha256(pub [u8; 32]);
pub fn sha256(bytes: &[u8]) -> Sha256;
pub fn len_prefixed(parts: &[&[u8]]) -> Vec<u8>;           // u64_le(len(p)) p, for each part in order
pub fn canonical_json(v: &CanonValue) -> Vec<u8>;           // RFC 8785 key order; every number an exact decimal or rational STRING
pub fn k8_hash(type_at_schema: &str, canonical_body: &[u8], computed_from: &[Sha256]) -> Sha256;
    // sha256(len_prefixed(type@schema, canonical_body, concat(sorted(computed_from) as raw 32-byte values)))
```
Invariants: no IEEE double enters a hash; `computed_from` hashes are sorted as raw bytes; the published vector `conformance/lithos/hash/vector_01.json` is reproduced on both hosts. Cases: the hash vectors.

### IC-CARRY (`regolith-carry`, T05)
Purpose: the `.lart` file, the kinds registry, acceptance, integrity, freshness. Semantics: [4 regolith](../04_regolith/README.md); [CANON K1, K8, K36](../registry/CANON.md); [2.4](../02_boundaries/2_4_interface_catalogue.md).
```rust
pub struct Carry { header: Header /* first line `lart 1`, fixed order */, request: Section, values: Section, claims: Section, waivers: Section, custody: Option<Section>, notes: Section }
pub fn parse(bytes: &[u8]) -> Result<Carry, AcceptError>;      // R008xx acceptance family
pub fn print(c: &Carry) -> Vec<u8>;                            // canonical; print(parse(x)) == canonical(x)
pub fn canonical_body(c: &Carry) -> Vec<u8>;                   // JCS projection; hash fields and envelope fields (computed_from, inputs, captured_by) removed
pub fn hash(c: &Carry) -> Sha256;                              // K8: ledger identity and generation key
pub fn self_hash(c: &Carry) -> Sha256;                         // integrity over the file minus notes, field replaced by @@LITHOS_SELF@@
pub fn request_hash(req: &Request, env: &NumericEnv, profile: ProfileVersion) -> Sha256;   // freshness
pub fn integrity(c: &Carry) -> Integrity;                      // intact | hand_edited | malformed
pub fn freshness(c: &Carry, recomputed_request: Sha256, lock: &LockView) -> Freshness;     // fresh | stale(reasons) | orphaned
pub struct KindRegistry { /* registry/kinds.toml: name, schema version, owner product, role, computed_from rule, card id */ }
impl KindRegistry { pub fn lookup(&self, kind: &str) -> Result<&KindRow, AcceptError /* R00803 kind_unregistered */>; }
```
Invariants: inline body at most 64 KiB, else a blob ref; the K7 semantic `body_hash` appears only on `Plant@1`, `Fit@1` and `TestResult.models[]`; a schema bump is a new registry row and the old row stays readable for one edition. Cases: the `R008xx` cases; parse/print fuzz.

### IC-STORE (`regolith-store`, T06)
```rust
pub struct BlobRef { pub sha256: Sha256, pub bytes: u64, pub uri: Option<Uri> }
pub struct Store { root: PathBuf /* .lithos/store */, remote: Option<Uri> /* from lithos.lock [store] */ }
impl Store {
    pub fn put(&self, bytes: &[u8]) -> BlobRef;
    pub fn get(&self, r: &BlobRef) -> Result<Vec<u8>, StoreError>;     // M00106 store_ref_missing
    pub fn gc(&self, pinned: &HashSet<Sha256>) -> GcReport;           // refuses blobs named by any spent set or retire row (K21)
}
```
Semantics: [CANON K21](../registry/CANON.md); [10 Tools](../10_tools/README.md). Invariants: content-addressed, write-once; `M00106 store_ref_missing` is an error for ledger-entering traces. Cases: `M00106 store_ref_missing`.

### IC-DIAG (`regolith-diag`, T07)
Semantics: [4 regolith](../04_regolith/README.md); [13 Compiler](../13_compiler/README.md); [CANON K3, K13, K30](../registry/CANON.md).
```rust
pub struct Code { letter: Letter, stage: u8, family: u8, seq: u8 }   // prints letter, stage, family, seq as five characters; never printed without its slug
pub struct Row { code: Code, slug: Symbol, template: String, fixit: Option<String>, waivable: bool, emitter: Emitter, owner: Product, card: Option<CardId>, since: Edition, renumbered_from: Option<Code> }
pub struct Registry { rows: Vec<Row> }                                // registry/<letter>.toml merged at kernel build; duplicate code or slug fails the build
pub struct Diagnostic { code: Code, args: Vec<Arg>, span: Option<Span>, severity: Severity /* off | report | error */, notes: Vec<String>, fixit: Option<FixIt> }
pub fn render_text(d: &Diagnostic, r: &Registry) -> String;          // "CODE slug: message", "  --> file:line:col", "  = fix: ..", "  = note: .."
pub fn render_json(d: &Diagnostic, r: &Registry) -> serde_json::Value;   // {"v":1,"code":..,"slug":..,"severity":..,"span":{..},"message":..,"fixit":{..},"notes":[..]}
```
Invariants: a slug is unique and is the waiver name; a non-waivable code is always `error`; a lowered level is a counted waiver; severity is never `warn`. Cases: every registered code has a case (lint), the JSON schema golden.

### IC-LEX, IC-CST (`regolith-syntax`, T08)
Semantics: [3 Syntax](../03_syntax/README.md); [CANON K15, K34](../registry/CANON.md).
```rust
pub fn lex(src: &[u8]) -> TokenStream;                        // never fails: bad bytes become error tokens
pub fn parse(tokens: &TokenStream, table: &KeywordTable) -> Cst;   // error-tolerant; error nodes span bad tokens
pub fn print(cst: &Cst) -> Vec<u8>;                           // byte-identical to the source
pub fn fmt(cst: &Cst, layout: &LayoutTable) -> Vec<u8>;       // trivia only; applies exactly the retired-spelling fix-its
```
Invariants: the lexical table of 3.2, Encoding; decimal literals exact; quantity literals carry unit tokens through the IC-UNITS lexer; intervals only `a..=b` and `a..b`; `[..]` is never an interval (`R10317 bracket_as_interval`); `print(parse(lex(b))) == b` for every input. Cases: the `R101xx` and `R102xx` cases; lossless fuzz.

### IC-AST, IC-FRONTEND (`regolith-syntax`, T09)
Semantics: [3 Syntax](../03_syntax/README.md); [13 Compiler](../13_compiler/README.md) (front-end registration); [CANON K7, K34](../registry/CANON.md).
```rust
pub fn lower(cst: &Cst) -> (Ast, Vec<Diagnostic>);            // spans kept; retired spellings reported with fix-it
pub fn semantic_hash(item: &AstItem, ctx: &ResolveCtx) -> Sha256;
    // K7: normalised AST; comments, whitespace, source and because stripped; identifiers fully qualified (board. elision expanded);
    // quantities in base units as exact rationals; the normaliser version lives in the numeric-profile header
pub struct KeywordTable { items: Vec<(Symbol, WordClass)>, grammars: Vec<BodyGrammar> }
pub trait FrontEnd {
    fn product(&self) -> ProductLetter;
    fn extension(&self) -> &str;
    fn keywords(&self) -> &KeywordTable;
    fn unit_fragment(&self) -> &str;            // data/units fragment (kinds and units the product adds)
    fn check_kinds(&self) -> &[CheckKindRow];
    fn relation_restrictions(&self) -> &[RelationRestriction];   // K34
    fn registry_toml(&self) -> &str;            // the product's code rows
}
pub fn merge_tables(tables: &[&dyn FrontEnd]) -> Result<MergedSyntax, BuildError>;  // a collision with a kernel word or another table fails the build
```
Invariants: one semantic normaliser for every product (cuprite `Obligation@1.expr_hash` and `bounds.when`, quartzite claim arms); a normaliser change stales exactly what it should through the profile version. Cases: the `R103xx` cases; `conformance/lithos/hash/semantic_*.json`.

### IC-TIR (`regolith-tir`, T10)
Semantics: [4 regolith](../04_regolith/README.md) (type spine); [2.4](../02_boundaries/2_4_interface_catalogue.md) (`use` checks); [13 Compiler](../13_compiler/README.md) stage 2.
```rust
pub struct TirValue { repr: Repr, dim: Dim, kind: KindId, domain: Domain, frame: Option<FrameId>, band: BandClass, shape: Shape, span: Span }
pub fn resolve_and_type(ast: &Ast, facts: &FactBase, table: &UnitTable, spine: &SpineRules) -> Result<Tir, Vec<Diagnostic>>;
pub fn resolve_use(u: &UseHeader, facts: &FactBase) -> Result<Binding, Vec<Diagnostic>>;   // R260xx, R261xx, R262xx, R25xxx
```
Invariants: forward-only typing; every authored number has a `source` or is refused; freshness of every `use` is computed before other stage-2 work so one message names every stale import (`R26005 carry_stale`); every toleranced literal and imported source creates a noise symbol. Cases: the `R25xxx` spine cases, the `R260xx` and `R261xx` cases.

### IC-PROFILE, IC-CHECK (`regolith-profile`, `regolith-checkers`, T11)
Semantics: [4 regolith](../04_regolith/README.md) (numeric profile, checkers); [CANON K5, K19](../registry/CANON.md).
```rust
pub const PROFILE: ProfileVersion;                            // "profile v1"; enters every request_hash
pub fn expm_van_loan(a: &MatI, t: &Exact, prec: u32) -> MatI;
pub fn krawczyk(f: &dyn IntervalFn, x0: &BoxI, iters: u32) -> KrawczykResult;   // v0.5
pub fn interval_solve(a: &MatI, b: &VecI) -> Result<VecI, SolveError>;
pub fn pwl_regions(net: &PwlSystem, cap: u32) -> Result<Regions, PwlError>;
pub fn quantile(d: &Dist, p: &Exact) -> Interval<Exact>;
pub trait Checker { fn recheck(&self, carry: &Carry) -> Verification; }    // R26334 proof_recheck_failed on failure
```
Invariants: every member bit-identical on both hosts; no libm call; results carry `conservative` where a remainder was taken; a toolchain keeps every profile version it shipped and evaluates an older one. Cases: `conformance/profile/`; `R26334 proof_recheck_failed`.

### IC-SYM (`regolith-sym`, T12)
Semantics: [4 regolith](../04_regolith/README.md) (`sym`); [quartzite s40](../../quartzite/07_systems_and_kernel/s40_derived_linearization/00_intro.md).
```rust
pub struct Expr(Arc<Node>);  pub struct Sym(Symbol, Unit);
pub fn canonical(e: &Expr) -> Expr;  pub fn same_tree(a: &Expr, b: &Expr) -> bool;       // the only equalities
pub fn d(e: &Expr, x: &Sym) -> Expr;  pub fn subst(e: &Expr, m: &[(Sym, Expr)]) -> Expr;
pub fn cancel(e: &Expr) -> Guarded<Expr>;                                               // returns its side condition; never silent
pub struct Lagrangian { pub l: Expr, pub q: Vec<Sym>, pub qdot: Vec<Sym>, pub t: Sym, pub q_ext: Vec<Expr> }
pub fn euler_lagrange(l: &Lagrangian, fuel: Fuel) -> Result<Vec<Eq>, SymError>;         // d/dt(dL/dqdot_i) - dL/dq_i = Q_i, exact
pub struct Hamiltonian { pub h: Expr, pub q: Vec<Sym>, pub p: Vec<Sym>, pub t: Sym }
pub fn hamilton(h: &Hamiltonian, fuel: Fuel) -> Result<Vec<Eq>, SymError>;
pub fn legendre(l: &Lagrangian, over: &SourceBox) -> Result<Hamiltonian, SymError>;    // refuses a Hessian in qdot not invertible over the box
pub fn to_first_order(eqs: &[Eq], state: &[Sym]) -> Result<OdeSystem, SymError>;        // R26339 dynamics_algebraic_loop on a DAE
pub fn linearize(f: &OdeSystem, at: &Point, over: &SourceBox, split: u32) -> Result<Linearization, SymError>;  // residual bound by interval AD; conservative
```
Invariants: derivation and linearisation are total and run inline in the owning compiler; fuel exceeded is `R26340 sym_fuel_exceeded` and never falls back silently; a hand `ss` beside a derived one for the same plant without a `computed_from` link is `R26338 dynamics_hand_unlinked`. Cases: those three codes; `parity/sym`.

### IC-LTI (`regolith-lti`, T13)
Semantics: [4 regolith](../04_regolith/README.md) (`lti`, transform definitions); [CANON K4](../registry/CANON.md).
```rust
pub struct Tf<D: Domain> { num: Poly<Band>, den: Poly<Band>, unit_in: Unit, unit_out: Unit, dom: D }   // D = S | Z { ts: Exact }
pub struct Ss { a: Mat<Band>, b: Mat<Band>, c: Mat<Band>, d: Mat<Band> }
pub fn to_z(h: &Tf<S>, ts: Exact, m: Discretization) -> Result<Tf<Z>, LtiError>;     // .zoh .tustin(prewarp:) .gbt(alpha) .matched .foh
pub fn routh_hurwitz(den: &Poly<Exact>) -> Certificate;
pub fn jury(den: &Poly<Exact>, ts: Exact) -> Certificate;
pub fn closed_loop_cert(k: &Mat<Exact>, plant: &Ss) -> Certificate;
pub fn dft(x: &[Interval<Dyadic>], norm: Norm, fuel: Fuel) -> Result<Spectrum, LtiError>;   // norm: mandatory; radix-2 in v0
pub fn discrete_plant(p: &PlantView, ts: Exact, m: Discretization) -> DiscretePlantView;  // the read-only K4 view galena reads
```
Invariants: one Fourier convention (Laplace unilateral from `0-`, CT Fourier in Hz); every function total under the profile. Cases: `R25305 tf_domain_mismatch`; `parity/lti`.

### IC-NET (`regolith-network`, T14)
```rust
pub struct Network<K: NodeKind> { /* kind-typed nodes and branches */ }
impl<K: NodeKind> Network<K> {
    pub fn tf(&self, a: NodeId, b: NodeId) -> Tf<S>;            // exact
    pub fn dc(&self) -> Result<DcSolution, NetError>;
    pub fn pwl_regions(&self, cap: u32) -> Result<Regions, NetError>;
    pub fn trapezoid_step(&self, h: Exact) -> StepMatrices;     // for producers
}
```
Semantics: [4 regolith](../04_regolith/README.md) (`network`); [quartzite s36](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md). Invariants: a node of one kind never connects to another kind (stage-2 refusal); nonlinear operating points are a producer carry (4.9). Cases: `parity/network`.

### IC-LEDGER (`regolith-obligation`, T15)
Semantics: [4 regolith](../04_regolith/README.md) (obligation spine); [2 Boundaries](../02_boundaries/README.md); [CANON K1, K3, K5, K8-K12, K17, K20, K32-K37](../registry/CANON.md).
```rust
pub struct Claim { subject: SubjectId, name: Symbol, expr_hash: Sha256, case_set: CaseSpace, posture: Posture, span: Span }
pub struct ObligationRow { id: SubjectId, keyword: Symbol, expr_hash: Sha256, named_carries: Vec<CarryRef>, bounds: Bounds, proved_by: ProverRef, at: Option<Grade>, hard_limit: bool }  // Obligation@1 (K8)
pub enum Outcome { Proved(Option<Marker>), Refuted(Witness), Unproved(What) }
pub enum Grade { Unspecified, Sketch, Allocated, Contract, Assumed, Estimated, Measured, Proved }
pub enum LeafClass { Scope, Spec, Rechecked, Sourced, SourcedTyp, Measured, Model, Authored, Waiver, Premise, Placeholder }   // 2.4.3
pub enum Leaf { Own { class: LeafClass, path: SubjectId }, Carried { field: SubjectId, grade: Grade, causes: Vec<Cause> } }   // Carried = one leaf_grades entry of an inline-derived carry (4.8)
pub struct Cause { grade: Grade, class: LeafClass, path: SubjectId }   // LeafClass::Model also stands for a closing step of method grade estimated (2.4.3)
pub struct LedgerRow { id: SubjectId, outcome: Outcome, grade: Grade, causes: Vec<Cause>, method: Grade, at: Option<Grade>, hard_limit: bool, waivers: Vec<Waiver> }   // hard_limit: the row reads a flagged field (2.4.3)
pub fn grade(leaves: &[Leaf], method: Grade) -> (Grade, Vec<Cause>);   // the grade function of 2.4.3; method = the method grade of the closing step (2.4.3)
pub struct ProofView { id: SubjectId, proves: Sha256, outcome: Outcome, method: Grade, leaves: Vec<Cause>, premises: Vec<Premise>, inputs: Vec<(CarryRef, Vec<FieldPath>)>, request_hash: Sha256 }   // Proof@1 as the join reads it (CANON K8, decision N14-L59)
pub struct FieldPath(Vec<PathSeg>);   // PathSeg = Name(Symbol) | Index(u32); covers(a, b) = a is a prefix of b or b of a at a segment boundary (CANON K8, decision N14-L77)
pub struct Waiver { slug: Symbol, site: SiteAddress, because: String, expires: Expiry }   // Expiry = On(Date) | ModeExit | Unset (3.6; Unset: an unsafe site, 4.6); R25904 waiver_expired reads On only
pub fn admit(row: &LedgerRow, min: Grade) -> bool;   // the admit rule of 4.6, premise clause and the one unproved exception included
pub struct Term { ident: Symbol, kind: TermKind, observable: ObsRef, band: BandExpr, source: SourceRef, retire: RetireLevel, term_hash: Sha256 }
pub enum RetireLevel { Proof, Sim, Twin, Bench(Scope), Identify(Symbol), Premise(PremiseReason), ClosedDerived }
pub struct LedgerInput { records: Vec<ProductRecords>, carries: Vec<Carry>, lock: LockView, policy: Policy, as_of: Date, release: Option<Selector> }
pub fn join(input: &LedgerInput) -> Ledger;                                 // closure, edges, one owner, absence codes per K3; no fixed-point iteration
pub fn cycle_check(carries: &[CarryNode]) -> Vec<Diagnostic>;               // Tarjan SCC over computed_from only: R26205 carry_cycle, R26337 computed_from_missing
pub fn proof_stale(p: &ProofView, now: &LedgerView) -> Option<Diagnostic>;     // K32 (a) and (b): R26310 proof_stale, a defect case (11.11)
pub fn rederive(p: &ProofView, stage: &dyn ProvingStage) -> Result<(), Diagnostic>;   // K33, every mode: admit only this run's proofs; R26334 proof_recheck_failed
pub fn absence(rows: &[ObligationRow], proofs: &[ProofView]) -> Vec<Diagnostic>;   // K3 owner codes, emitter kernel(ledger_join)
pub fn transfer_grade(claim: &Claim, via: &[RefinesRow]) -> (Grade, Vec<OpenResidual>);   // K5 G1 with the retire-row cap
pub fn ladder(ledger: &Ledger) -> LadderPrint;                              // bench_residuals, hil_debt, gating_debt, premises, latent exceptions, retired by waiver
```
Invariants: every row ends with exactly one outcome and one grade; a proof carry terminates in the ledger and is never a graph edge; the join is the same function the compilers link; a `Proof@1` request carries `unit_source_hash`, `facet_set_hash` and `lock_hash` as named fields (U-D47). Cases: the `R262xx`, `R263xx` cases and every product absence case (14.3, T15).

### IC-RECORDS (`lithos-protocol`, T16)
Purpose: the compiler-to-CLI record stream. Semantics: [13 Compiler](../13_compiler/README.md).
- Invocation: `<prod> check --format records --workspace <root> --member <path> --carries <dir> [--release <sel>] [--as-of <date>]`; NDJSON records on stdout, logs on stderr, exit by class ([10 Tools](../10_tools/README.md)).
- Record kinds: `carry` (a full carry body the CLI writes through `lithos-io`), `request` (a compiler-formed request, 4.8, returned by a refusing run too), `claim_row`, `proof`, `view`, `build_report`, `diagnostic` (the IC-DIAG JSON object), `dependency_set` (per claim, for incremental work), `summary` (one per run, with counts; a clean run prints it with zeros).
- Schema `lithos-protocol/records.schema.json`; every object carries `"v": 1`; a schema change bumps `"v"`. A product's own text output is the same stream rendered by the same printer.

### IC-PRODUCER (`lithos-protocol`, T16)
Purpose: the producer wire. Semantics: [10 Tools](../10_tools/README.md).
- Invocation: `<pack> --request <file.json> --out <dir>`; stdin closed; environment cleared except `PATH` and the names listed in the adapter's `env`; cwd a scratch directory; no network unless `--licensed` grants manifest endpoints.
- Request: `{"v":1,"producer":"feldspar-stats","version":"0.1.0","profile":"v1","numeric_env":{..},"request":{"fn":"fit",..canonical, value-level..},"inputs":[{"name":..,"carry":..,"digest":..}]}`. `producer` is the pack (the binary pinned in `[engines]`); the function of a producer id `feldspar.<pack>.<function>` is the `fn` member of `request` (IP-2; of `sim.transient`, `transient`); input bodies are files under `inputs/` in the scratch directory, named by digest.
- Response: carry bodies as records on stdout, each with `---claims` naming checkers, `predicts` lines, `repro_tol`, `status: ok | failed` with typed diagnostics.
- Invariant: two runs on one request give byte-identical bodies (double-run gate).

### IC-COSIM (`lithos-protocol`, T16)
Purpose: the simulator backend wire, also the GPL boundary. Semantics: [11 Testing](../11_testing/README.md).
- Transport: length-prefixed JSON frames over stdio, each `{"v":1,"op":..}`.
- Frames: `step(ticks)`, `peek(addr)`, `poke(addr, bytes)`, `irq(line)`, `snapshot`, `restore(id)`, `trace(port)`; replies carry `ok` or a typed error.
- Invariant: the frame set is the whole interface between `lithos-sim` and any backend process; nothing else crosses.

### IC-IO (`lithos-io`, T17)
Semantics: [10 Tools](../10_tools/README.md) (lock, release record, `.view`).
```rust
pub struct Writer { root: PathBuf }
impl Writer {
    pub fn write_carry(&self, c: &Carry) -> Result<PathBuf, IoError>;               // derived/<product>/..., canonical bytes
    pub fn write_view(&self, path: &Path, rows: &[ViewRow]) -> Result<(), IoError>;  // `<path> | <value> | <posture tag> | <row id>`
    pub fn write_release_record(&self, r: &Carry) -> Result<PathBuf, IoError>;      // derived/ledger/<selector>.lart (IP-8)
    pub fn put_blob(&self, bytes: &[u8]) -> BlobRef;
    pub fn lock(&self) -> Result<LockGuard, IoError>;                                // lithos.lock.lck advisory lock: M00109 lock_busy
}
impl LockGuard { pub fn read(&self) -> Result<Lock, IoError>; pub fn replace(self, l: &Lock) -> Result<(), IoError>; }   // temp-and-rename
pub fn parse_lock(bytes: &[u8]) -> Result<Lock, IoError>;   // `lithos-lock 1`; sections [locked] [packages] [engines] [store] [computed]
pub fn merge_driver(base: &[u8], ours: &[u8], theirs: &[u8]) -> MergeResult;
pub fn init(root: &Path) -> Result<(), IoError>;            // .gitattributes eol=lf for derived/** and *.lart; refuses outside a clone: M00121 not_a_clone
pub fn scan_proof_files(root: &Path) -> Vec<PathBuf>;       // Proof@1 files in the tree outside .lithos/: R26204 proof_hand_written, raised by lithos-cli before the join (LV-12)
```
Invariants: the only crate that opens a file for writing; every write is temp-and-rename; the lock is sorted, one entry per line. Cases: `M00101 lock_mismatch`, `M00103 view_hand_edited`, `M00109 lock_busy`, `M00121 not_a_clone`.

### IC-MAGNETITE (`magnetite`, T18)
```rust
pub fn read_manifest(bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>>;   // edition 0.1 grammar; an unknown key prints the nearest names
pub fn resolve(m: &Manifest, lock: &Lock) -> Result<Resolution, Vec<Diagnostic>>;   // path packages by hash; offline
pub fn lock_entries(r: &Resolution) -> Vec<LockEntry>;                      // data; the caller writes them through lithos-io (IP-11)
pub fn package_row(r: &Resolution, pkg: &str, row: &str) -> Result<RowRef, Diagnostic>;   // the read-only resolver products use (IP-5)
```
Semantics: [10 Tools](../10_tools/README.md) (manifest, packages, keys, adapters). Invariants: decides nothing about the ledger; writes nothing; the manifest is the trust boundary. Cases: the `magnetite` share of `M001xx` (`M00113 toolchain_mismatch` among them).

### IC-TIME, IC-STRUCT (`regolith-time`, `regolith-structured`, T31)
```rust
pub struct Instant(..);  pub struct Ticks<C: ClockKind>(..);          // serial-number ordering
pub struct ClockTree { .. }  pub struct Window { lo: Instant, hi: Instant }  pub struct Waveform { .. }
pub struct MatU { /* per-row and per-column units */ }  pub enum Structure { Sym, Spd, Diag, .. }
pub enum LieGroup { Rot2, Rot3, Pose, Sphere }  pub struct FramesForest { .. }   // refuses a cycle
```
Semantics: [4 regolith](../04_regolith/README.md); [quartzite s13](../../quartzite/02_numerics_and_measurement/s13_time/00_13_time.md), [s14](../../quartzite/02_numerics_and_measurement/s14_vectors_matrices_and_groups.md). Invariants: durations come only from monotonic `Instant`; unit-carrying matrices refuse a unit mismatch per row and column.

### IC-SCHED, IC-QUERY (`regolith-sched`, `regolith-query`, T32)
```rust
pub fn srp_ceilings(tasks: &[TaskModel], shared: &[SharedObj]) -> Ceilings;
pub fn response_time(task: &TaskModel, hp: &[TaskModel]) -> Result<Interval<Exact>, SchedError>;   // fixed point bounded by the deadline
pub fn data_age(path: &[Hop]) -> Interval<Exact>;
pub fn stack_bound(levels: &[Frame]) -> Exact;
pub fn select(q: &Query, facts: &FactBase) -> Selection;   // total
pub fn explain(sel: &Selection) -> Explanation;
```
Semantics: [quartzite s21](../../quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/00_intro.md), [s24](../../quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md), [s35](../../quartzite/07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md); [CANON K37](../registry/CANON.md) (`hb_jitter` reads `response_time`).

### IC-RECORDS-SCHEMA, IC-PROTO (`regolith-records`, `regolith-proto`, T33)
```rust
pub struct Schema { name: &'static str, version: u16, fields: Vec<FieldSpec> }   // part identity, material, medium, boundary, capability row, instrument row, plant_terms
pub fn validate(rec: &Record, schema: &Schema) -> Result<(), Vec<Diagnostic>>;   // R259xx: R25901 outside_validity_domain, R25903 row_without_source
pub struct Proto { layers: Vec<Layer> }  pub struct Wave { .. }                  // owner-checked layers
```
Semantics: [4 regolith](../04_regolith/README.md) (records); [CANON K5, K10, K31, K39](../registry/CANON.md); [cuprite 7.6](../../cuprite/7_6_interface_protos.md).

### IC-SCENARIO, IC-RNG (`regolith-scenario`, `regolith-rng`, T34)
```rust
pub enum Level { Sim, Twin, Bench }                         // result levels (CANON K12); proof is the compiler's
pub enum Verdict { Pass, Fail(Reason), Inconclusive(Reason) }
pub struct FaultRegistry { .. }  pub fn parse_test(ast: &AstItem) -> Result<TestModel, Vec<Diagnostic>>;
pub fn stream(seed: u64, run: u32, name: &str) -> Philox;  // Philox4x32-10; stream_id = sha256(name)
```
Semantics: [11 Testing](../11_testing/README.md); [CANON K12, K16](../registry/CANON.md). Invariants: one test grammar for every product; the RNG is the profile member; bare `twin` means `twin(model)`.

### IC-LSP (`regolith-lsp`, T39, toolchain 0.3)
```rust
pub fn serve(front: &dyn FrontEnd, io: LspIo) -> Result<(), LspError>;   // embedded as `<prod> lsp`
```
Semantics: [13 Compiler](../13_compiler/README.md) (editor surface). Invariants: published diagnostics equal the `--format json` stream; caches are in-memory and output-invisible.
