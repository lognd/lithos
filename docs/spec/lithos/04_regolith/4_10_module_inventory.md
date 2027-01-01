Up: [4. regolith](README.md) | Prev: [4.9 Kernel libraries](4_9_kernel_libraries.md) | Next: [4.11 The diagnostic registry](4_11_diagnostic_registry.md)

# 4.10 Module inventory

Status: current

regolith is built as the crates below, in one Cargo workspace with every product (Rust, edition 2024, MSRV pinned in `rust-toolchain.toml`; decision U-D6). Every crate is MIT, `#![forbid(unsafe_code)]`, has no C or C++ compiled into it, and uses a pure-Rust bigint. Crates are named `regolith-<module>`, Rust paths `regolith_<module>`, public types `CamelCase`, functions and fields `snake_case` (decision U-D7). The repository layout, the work breakdown and the critical path are the [implementation plan](../14_implementation_plan/README.md); this section is the kernel's interface.

**Relation to the work breakdown.** The [implementation plan, 14.4](../14_implementation_plan/14_4_interface_contracts.md) indexes these contracts with the task that produces each, the tasks that consume it and its cases, and holds the wire and workspace contracts; it prints no kernel signature. The blocks below are the only text of the kernel contracts (N14-L210).

**How to read an interface contract.** Each `IC-<module>` block gives the public API as Rust signatures. The blocks are the shape: binding on names, argument roles, return kinds and invariants, not on exact generic bounds or lifetimes. A task may start against a frozen shape before the producing crate is finished, using a stub crate whose bodies are `todo!()` (allowed only in the stub crate, never in a shipped crate); a shape freeze is a pull request that lands the `pub` signatures with a doc test per signature. A changed signature after freeze is a documented contract bump. An error type a block annotates with a code implements `Into<Diagnostic>`, and that conversion is the only place the code is named. A type name used by two or more crates has its home in the Shared types table below; every other type a block names without defining is the owning task's (IP-10).

## Inventory at a glance

| Crate | Contract | Responsibility | CANON rows | Tier |
|---|---|---|---|---|
| `regolith-num` | IC-NUM | exact `p/q * pi^k`, dyadic intervals, outward rounding, decimal round trip, the arithmetic-mode enum | -- | v0 |
| `regolith-units` | IC-UNITS | dimension vectors, the unit table, prefixes, log views, affine temperature, the kind lattice, `.tangential`, `.to(kind, method)` | K22 | v0 |
| `regolith-uncertain` | IC-BAND | `Band<Q>`, sources, propagation, kinks, accessors, distributions, correlation, drift, narrowing predicate, debt coefficient | K5 E1, K9 (band forms), K17, K35 | v0 (Monte Carlo, Sobol and FORM stay in `feldspar-stats`, v0.5) |
| `regolith-syntax` | IC-LEX, IC-CST, IC-AST | the one lexer, the lossless CST, AST lowering, word classes, directives, retired-spelling rewrites, the K7 semantic hash, the K34 term grammar, the merged word table, `trait FrontEnd` | K7, K15, K34 | v0 |
| `regolith-tir` | IC-TIR | name resolution, the typed IR over the type spine, `use` resolution checks, noise-symbol creation | K3 (provenance), K4 (edges at `use`) | v0 |
| `regolith-sym` | IC-SYM | canonical expressions, exact derivatives, guarded rewrites, forward AD, Euler-Lagrange, Hamilton, Legendre, first-order reduction, linearisation with residual bound, `root_of` | -- | v0; `root_of` evaluation v0.5 |
| `regolith-lti` | IC-LTI | `tf<s>`, `tf<z, ts>`, `ss`, discretisation, realization, certificates, transforms, interval DFT, `discrete_plant` | K4 (discrete plant view) | v0; Bluestein, bilateral Laplace v0.5 |
| `regolith-network` | IC-NET | kind-typed MNA, exact `net.tf`, capped PWL, trapezoidal stepping for producers | K70 (thermal-net soundness, via fluorite) | v0 |
| `regolith-checkers` | IC-CHECK | Krawczyk, interval solve, Riccati residual, outward Cholesky, closed-loop certificate, fit recheck, root isolation | K5 E1, K23 D3 | v0; Krawczyk and root isolation v0.5 |
| `regolith-profile` | IC-PROFILE | the numeric profile v1: members, constants, version string, `fp_env` validation, the bit-identity corpus | K19, K72 | v0 |
| `regolith-hash` | IC-HASH | sha256, JCS with string numbers, `len_prefixed`, the published vector | K8 (hash rule) | v0 |
| `regolith-carry` | IC-CARRY | the `.lart` file, parse and print, `canonical_body`, the four hashes, acceptance matrix, integrity, freshness, the kind registry | K8, K36 (`computed_from` envelope) | v0 |
| `regolith-store` | IC-STORE | content-addressed blobs, blob refs, gc rule | K21 | v0 |
| `regolith-obligation` | IC-LEDGER | claims, outcomes, grades, posture, relations, terms, waivers, the ledger join, staleness, re-derivation, cycle check, transfer grade, debt, ladder print | K3, K5 G1, K8-K12, K17, K20, K32-K36 | v0 |
| `regolith-diag` | IC-DIAG | the registry rows, code format, the one printer (text and JSON), levels | K13, K30 | v0 |
| `regolith-time` | IC-TIME | `Instant`, `Ticks`, serial ordering, clock kinds, `ClockTree`, events, windows, waveform records | -- | v0 |
| `regolith-structured` | IC-STRUCT | unit-carrying matrices, the structure lattice, Lie groups, the frames forest | -- | v0 |
| `regolith-sched` | IC-SCHED | SRP ceilings, RTA bounded by the deadline, data age, stack bound | K37 (`hb_jitter` input), K9 (A5 band input) | v0 |
| `regolith-records` | IC-RECORDS-SCHEMA | part-identity header, material, medium, boundary, capability row, instrument row, `plant_terms` facet section, validity boxes | K5 (instrument row), K10 (`hard_limit` flag), K31, K39, K71 | v0 |
| `regolith-query` | IC-QUERY | total `select`, `any_of`, `explain` | -- | v0 |
| `regolith-proto` | IC-PROTO | `proto` and `wave` records with owner-checked layers | -- | v0 |
| `regolith-scenario` | IC-SCENARIO | the test grammar core, result levels, fault registry, verdict enum | K12, K16 | v0 |
| `regolith-rng` | IC-RNG | Philox4x32-10 keyed streams | -- | v0 |
| `regolith-solve` | IC-SOLVE | deterministic `F64` cores for the simulator and the producer packs: dense solve, matrix exponential, exact discretization, classical Runge-Kutta, a Newton skeleton; never on a proof path (4.2, decision N14-L363) | -- | v0 |
| `regolith-lsp` | IC-LSP | one language server over `syntax` and `tir`, embedded by each product binary as `<prod> lsp` | -- | v0.5 |

Neighbours that are not regolith: `lithos-protocol` (the NDJSON record, producer and cosim wire schemas, [13. Compiler](../13_compiler/README.md); serde types only, read by `regolith-obligation`), and three that regolith never depends on: `lithos-io` (the one file writer), `magnetite` (manifest, packages, keys) and `lithos-cli` ([10. Tools](../10_tools/README.md)).

## Build layers

The dependency table and the layers derived from it are [14.2](../14_implementation_plan/14_2_dependency_dag_and_layers.md); this section repeats neither. No `regolith-*` crate depends on a product crate, on `lithos-io` or on `magnetite` (rule R-d), and no product crate depends on another product's crates (decision U-D3).

## Shared types

| Type | Home crate | Used by |
|---|---|---|
| `Span`, `Symbol`, `ProductLetter`, `Letter` | `regolith-diag` | every crate that names a source position, an identifier or a product |
| `Sha256`, `ProfileVersion` | `regolith-hash` | syntax (`semantic_hash`), carry (`request_hash`, `parse`), profile (the value `PROFILE`) |
| `SourceId`, `SourceBox`, `Dist` | `regolith-uncertain` | sym, records, checkers, profile |
| `Mat<T>`, `Poly<T>` | `regolith-structured` | profile, sym, lti, checkers |
| `Tf<D>`, `Ss`, `Certificate` | `regolith-lti` | network, checkers |
| `BlobRef` | `regolith-store` | carry, lithos-io |
| `Carry`, `CarryRef`, `Lock`, `LockEntry` | `regolith-carry` | tir, query, obligation, lithos-io, magnetite |
| `FactBase` | `regolith-tir` | products, lsp |
| `Diagnostic`, `Code` | `regolith-diag` | every crate that reports |

## IC-NUM: `regolith-num`

Responsibility: exact magnitudes `p/q * pi^k`; closed intervals; dyadic outward rounding; the decimal round trip; the one arithmetic-mode enum (4.2, 4.9).

```rust
pub struct Exact { num: BigInt, den: BigUint /* > 0, lowest terms */, pi_pow: i16 }
impl Exact {
    pub fn from_decimal(s: &str) -> Result<Exact, NumError>;
    pub fn to_shortest_decimal(&self) -> Result<String, NumError>;  // NotDecimal unless pi_pow == 0 and the reduced denominator is 2^a * 5^b (4.2)
    pub fn to_canonical(&self) -> String;                           // CANON K8 CN; total (rationals and pi powers)
    pub fn from_canonical(s: &str) -> Result<Exact, NumError>;      // accepts CN only; R00805 number_not_exact otherwise
    pub fn checked_add(&self, o: &Exact) -> Result<Exact, NumError>;   // MixedPiPowers unless equal pi powers (or one side zero)
    pub fn checked_sub(&self, o: &Exact) -> Result<Exact, NumError>;   // as checked_add
    pub fn checked_mul(&self, o: &Exact) -> Result<Exact, NumError>;   // total but for PiPowerOverflow (pi powers add)
    pub fn checked_div(&self, o: &Exact) -> Result<Exact, NumError>;   // DivisionByZero; pi powers subtract
    pub fn checked_pow_ratio(&self, p: i32, q: u32) -> Result<Exact, NumError>;   // NotExact when the q-th root is irrational
    pub fn signum(&self) -> i8;  pub fn is_zero(&self) -> bool;  pub fn pi_pow(&self) -> i16;
}
impl Ord for Exact { .. }                                           // total: equal pi powers compare exactly; unequal ones by the elementary ladder of 4.7 (never equal unless both zero)
pub enum NumError { Syntax(String), DivisionByZero, MixedPiPowers /* R25220 pi_powers_inexact at the caller */, PiPowerOverflow /* exact value over the cap (4.2) at the caller */, Cap /* num or den past 65536 bits (4.2) at the caller */, NotDecimal, NotExact, InvertedInterval, NotCanonical(String) /* R00805 number_not_exact at the caller */ }
pub struct Dyadic { mant: BigInt, exp: i32 }                    // mant * 2^exp
pub struct Interval<T> { pub lo: T, pub hi: T }                  // closed; lo <= hi always
impl<T: Ord> Interval<T> { pub fn contains(&self, x: &T) -> bool; pub fn within(&self, o: &Interval<T>) -> bool; pub fn overlaps(&self, o: &Interval<T>) -> bool; }
pub fn round_outward(x: &Exact, prec_bits: u32) -> Interval<Dyadic>;   // the caller marks the result conservative
pub fn enclose(x: &ExactExpr, prec_bits: u32) -> Interval<Dyadic>;     // mixed pi powers; never a float
pub struct ExactExpr { terms: Vec<Exact> }                       // a sum with at most one term per pi power
pub enum Mode { Trap, Wrap, Sat }
pub enum Cmp { Holds, Fails(Exact), Indeterminate }              // interval primitive: the interval is an enclosure (no design source), so Fails(x.lo) only when x.lo > c; a claim calls regolith_uncertain::compare (4.2, 4.4)
pub fn compare_le(x: &Interval<Exact>, c: &Exact) -> Cmp;
```

Invariants: `Exact == Exact` is total; `Interval` implements no `==`; mixed pi powers never collapse to a float, they become an `Interval` only through `enclose`; `from_canonical(to_canonical(x)) == x` for every `Exact`, and `to_canonical(from_canonical(s)) == s` for every accepted `s` (CANON K8 CN; `conformance/lithos/hash/vector_02_canonical.json`); `to_shortest_decimal` is `Ok` exactly when `pi_pow == 0` and the reduced denominator has no prime factor but 2 and 5 (every binary64 value qualifies), and then `from_decimal(to_shortest_decimal(x)) == x`; no `f32` or `f64` appears in any public signature. CANON: none (K15 spelling lives in `syntax`). Tier v0. Conformance: decimal golden corpus, property tests of interval containment.

## IC-UNITS: `regolith-units`

Responsibility: dimension vectors (7 SI bases, angle, the count bases, extensible bases), the unit table, prefixes, log views, affine temperature, the kind lattice and its operation table, `.tangential(r)`, `.to(kind, method)` (4.3).

```rust
pub struct Dim { exp: [Ratio<i32>; N_BASES] }                    // rational exponents; angle is a base
pub struct Unit { symbol: Symbol, dim: Dim, scale: Exact, offset: Option<Exact> /* affine: degC */ }
pub struct KindId(u32);
pub struct Kind { id: KindId, family: FamilyId, dim: Dim, ops: OpTable, absolute: bool }
pub struct UnitTable { .. }                                      // from data/units.toml plus data/fragments/<letter>.toml, merged by build.rs through UnitTable::load (N14-L216)
impl UnitTable {
    pub fn load(core: &str, fragments: &[(&str, &str)]) -> Result<UnitTable, TableError>;   // duplicate symbol = build failure
    pub fn parse_unit(&self, s: &str) -> Result<Unit, UnitError>;                         // R25313 unit_unknown
    pub fn convert(&self, q: &Quantity, to: &Unit) -> Result<Quantity, UnitError>;         // exact; R25301 kind_mismatch, R25314 angle_exponent_mismatch
    pub fn kind_op(&self, a: KindId, op: Op, b: KindId) -> Result<KindId, KindError>;    // table lookup; a missing row is the refusal
    pub fn tangential(&self, omega: &Quantity, r: &Quantity) -> Result<Quantity, UnitError>;
    pub fn to_kind(&self, q: &Quantity, kind: KindId, method: Method) -> Result<Quantity, UnitError>;
}
pub struct Quantity { mag: Exact, unit: Unit, kind: KindId }
```

Invariants: one table and one lexer for unit literals (shared with `syntax`); prefixes case-sensitive; `m` is never a minute; a leading `d` on a pressure delta is a kind marker; kinds compose by table only (products add rows, never rules); `data/units.toml` carries its `seeded_from` provenance line. CANON K22. Codes: `R25201 dimensionless_literal`, `R25301 kind_mismatch` to `R25314 angle_exponent_mismatch`, `R20102 kind_ambiguous_type`, `R20103 angle_untyped`, `R20104 rotation_representation_missing`. Tier v0.

## IC-BAND: `regolith-uncertain`

Responsibility: the affine engine (4.4): `Band<Q>`, sources with identity, propagation, kinks, accessors, distributions, correlation, drift over `boundary.life`, the CANON K5 E1 narrowing predicate and the K35 coefficient.

```rust
pub struct SourceId { instance: InstancePath, site: ContentAddress }   // identity = (instance path, declaring site); two instances of one facet are two sources (4.4); an authored interval has one too (decision N14-L288)
pub enum SourceForm { Box, Disc, Fresh }                          // Box: e in -1..=1 (an authored lo..=hi included); Disc: u^2 + v^2 <= 1; Fresh: enclosure only
pub enum SourceClass { Design, Enclosure }                        // 4.4 source table; Box and Disc are Design, Fresh is Enclosure
pub enum Dist { Norm { k: Exact }, LogNorm { k: Exact }, Uniform, Trunc(Box<Dist>, Interval<Exact> /* normalised source units, inside -1..=1 */) }
pub struct Source { id: SourceId, form: SourceForm, class: SourceClass, bound: Exact, dist: Option<Dist>, bound_only: bool /* 4.4 Bound-only terms */ }
pub enum CmpOp { Le, Lt, Ge, Gt }
pub enum Verdict { Proved, Refuted { point: Vec<(SourceId, Exact)> /* a disc source listed twice, u then v */, value: Exact }, Unproved(Interval<Exact>) }
// a claim expression the engine can re-evaluate at a witness point (decision N14-L295); the leaves are bands, whose terms carry their class, so compare needs no SourceTable
pub enum BandExpr { Leaf(Box<Band<()>>), Add(Box<BandExpr>, Box<BandExpr>), Sub(Box<BandExpr>, Box<BandExpr>), Mul(Box<BandExpr>, Box<BandExpr>), Div(Box<BandExpr>, Box<BandExpr>), Scale(Box<BandExpr>, Exact), Neg(Box<BandExpr>), Apply(Box<BandExpr>, ElemFn), Max(Box<BandExpr>, Box<BandExpr>), Min(Box<BandExpr>, Box<BandExpr>) }
impl BandExpr {
    pub fn eval(&self) -> Result<Band<()>, BandError>;                                    // the engine's forms, bottom up
    pub fn eval_at(&self, point: &[(SourceId, Exact)]) -> Result<Band<()>, BandError>;   // V(p): every design source of `point` fixed, enclosure sources at full range
}
pub fn compare(expr: &BandExpr, op: CmpOp, limit: &Exact) -> Result<Verdict, BandError>;           // 4.4 Comparison at `at wc`; one witness point, no search; limit in the coherent SI unit of the expression
pub fn compare_within(expr: &BandExpr, range: &Interval<Exact>) -> Result<Verdict, BandError>;     // upper side first
pub enum Coef { Box(Exact), Disc(Exact, Exact) /* (a_u, a_v) */ }
pub struct Band<Q> { x0: Exact, terms: BTreeMap<SourceId, (SourceClass, Coef)>, remainder: Exact /* >= 0, the fresh enclosure term */, kinks: Vec<Kink>, conservative: bool, dim: Dim /* runtime; Q is a marker */, _q: PhantomData<Q> }
pub struct SourceBox { axes: Vec<(SourceId, Interval<Exact>)> }      // a box over named sources; sorted by SourceId
pub struct SourceTable { .. }                                        // SourceId -> Source plus the correlation groups; one per compilation
impl SourceTable { pub fn insert(&mut self, s: Source); pub fn get(&self, id: &SourceId) -> Option<&Source>; pub fn correlate(&mut self, g: CorrelationGroup); }
pub struct CorrelationGroup { members: Vec<SourceId> /* sorted */ }  // `correlated { a, b }`: registered in the SourceTable, read by stat
pub fn correlate(group: &[SourceId]) -> CorrelationGroup;
pub enum ElemFn { Recip, Sqrt, Exp, Ln, Sin, Cos, Abs /* a kink */, Pow(i32) /* 4.7: n >= 2 fold (even powers by the 4.7 rule), 0 and 1 trivial, n <= -1 is 1/x^(-n) */, Tan, Atan, Asin, Acos, PowRat { p: i32, q: u32 } /* lowest terms, q >= 2 */, Root(u32) /* odd n */ }   // the engine's own partials (4.4); nothing here calls regolith-sym; the last six are the N14-L388 min-range forms of 4.7; atan2 and a band exponent are compositions (4.7), not variants
pub struct Kink { op: &'static str /* abs, max, min */, sources: Vec<SourceId> }
pub enum BandError { OperandOutsideDomain { op } /* R25414 operand_outside_domain; also exp past the 4.7 argument range */, NotInline { op }, StatWithoutDistribution { source } /* R25409 */, KsigmaOnAsymmetric { source } /* R25411 */, RssConfidenceMissing /* R25412 */, QuantileNotInProfile, KindMismatch { .. } /* R25301 */, AngleExponentMismatch { .. } /* R25314 */, DimOverflow { op } }
impl<Q> Band<Q> {
    pub fn exact(x: Exact, unit: &Unit) -> Band<Q>;                                  // every constructor converts into the coherent SI unit exactly (scale, and the offset of an absolute temperature)
    pub fn from_source(x0: Exact, s: &Source, unit: &Unit) -> Band<Q>;               // box: x0 + t e; disc: x0 + t u; fresh: the remainder t
    pub fn from_disc(x0: Exact, s: &Source, a_u: &Exact, a_v: &Exact, unit: &Unit) -> Band<Q>;
    pub fn tol(x: &Exact, s: &Source, minus: &Exact, plus: &Exact, unit: &Unit) -> Band<Q>;   // x.tol(-minus, +plus): x0 shifted, coefficient scaled
    pub fn authored(id: SourceId, iv: &Interval<Exact>, unit: &Unit) -> Band<Q>;    // lo..=hi: one design box source under its declaring identity
    pub fn enclosure(iv: &Interval<Exact>, unit: &Unit) -> Band<Q>;                  // lo..=hi: one fresh enclosure term, no identity
    pub fn add(&self, o: &Band<Q>) -> Result<Band<Q>, BandError>;  pub fn sub(&self, o: &Band<Q>) -> Result<Band<Q>, BandError>;   // shared sources cancel exactly; unequal dimensions R25301 kind_mismatch
    pub fn neg(&self) -> Band<Q>;  pub fn scale(&self, k: &Exact) -> Band<Q>;
    pub fn mul<R, S>(&self, o: &Band<R>) -> Result<Band<S>, BandError>;  pub fn div<R, S>(&self, o: &Band<R>) -> Result<Band<S>, BandError>;   // 4.7 forms; the result dimension is the product (quotient) of the runtime dimensions, S only names it
    pub fn apply<R>(&self, f: ElemFn) -> Result<Band<R>, BandError>;                // 4.7 forms; sin, cos and tan take an angle operand, the inverse functions return one (4.3)
    pub fn max(&self, o: &Band<Q>) -> Result<Band<Q>, BandError>;  pub fn min(&self, o: &Band<Q>) -> Result<Band<Q>, BandError>;  pub fn saturate(&self, lo: &Exact, hi: &Exact) -> Band<Q>;   // kinks (4.4)
    pub fn linear<R>(x0: Exact, partials: &[(Band<()>, Exact)], remainder: Exact, unit: &Unit) -> Band<R>;   // a caller that has exact partials (regolith-sym) builds the band
    pub fn nominal(&self) -> Exact;
    pub fn wc(&self) -> Interval<Exact>;
    pub fn is_conservative(&self) -> bool;  pub fn remainder(&self) -> Exact;  pub fn kinks(&self) -> &[Kink];  pub fn dim(&self) -> Dim;
    pub fn sens(&self) -> Vec<Sens>;
    pub fn stat(&self, k_sigma: Option<&Exact>, sources: &SourceTable) -> Result<Interval<Exact>, BandError>;   // the `Stat` interval of 4.4; R25412 rss_confidence_missing (None), R25409 stat_without_distribution, R25411 ksigma_on_asymmetric
    pub fn q(&self, p: Exact, sources: &SourceTable) -> Result<Interval<Exact>, BandError>;            // QuantileNotInProfile for norm and lognorm sources in profile v1 (4.7)
    pub fn coefficient(&self, s: &SourceId) -> Exact;                // a_k of a box source, unit of the band (normalised source)
    pub fn disc_coefficients(&self, s: &SourceId) -> Option<(Exact, Exact)>;
    pub fn at_point(&self, point: &[(SourceId, Exact)]) -> Band<Q>;  // design sources of `point` fixed
}
pub fn narrows_ok<Q>(new: &Band<Q>, old: &Band<Q>, instrument_res: &Interval<Exact>, serial_hull: &Interval<Exact>, covered_box: &SourceBox) -> Result<(), NarrowBreach /* R26330 narrow_not_enclosed */>;
pub fn drift<Q>(a: Interval<Exact>, life: &Interval<Exact>, unit: &Unit) -> Band<Q>;   // life: the boundary.life axis as a span
```

Invariants: every `+` and `-` cancels shared sources exactly; a nonlinear step adds a fresh remainder marked conservative; declaring a distribution never changes `.wc`; `.stat` requires every tolerance source symmetric; a `Stat` is never stored; containment property (4.4): for every corpus expression, every vertex and every sampled interior point `p` of its source box, `V(p)` lies inside `wc()`. CANON K5 E1, K9 (band forms of terms), K17 (short fits narrow nothing), K35 (coefficients). Codes: the `R254nn` band codes of 4.4 (`R25403 interval_as_number` to `R25413 nominal_in_proof`), `R26330 narrow_not_enclosed`, `R26326 fit_escapes_envelope`. Tier v0.

## IC-LEX, IC-CST, IC-AST: `regolith-syntax`

Responsibility: the one lexer (the lexical table of 3.2, Encoding; decimal literals exact; quantity literals carry unit tokens; `a..=b` and `a..b` intervals; `[..]` vectors), the lossless CST, AST lowering, directive attachment, doc comments, word classes (R item heads, C clause words, the 14 G words), retired-spelling rewrites, the CANON K7 semantic hash, the CANON K34 term grammar, the merged word table (data rows per product, N14-L216) and front-end registration of grammars.

```rust
// owned by T08 (IC-LEX, IC-CST)
pub enum WordClass { ItemHead, ClauseWord { introducer: Symbol }, Reserved /* the 14 G words and orelse catch try else within */ }
pub struct WordRow { word: Symbol, class: WordClass, product: Option<ProductLetter> /* None: a kernel word */ }
pub fn merge_words(core: &str, fragments: &[(ProductLetter, &str)]) -> Result<Vec<WordRow>, RegistrationError>;   // called by build.rs over data/keywords/; a collision without a homonym row (3.2) is Err, so a build failure
pub fn words() -> &'static [WordRow];                             // the merged table of this kernel build
pub struct KeywordTable { items: Vec<WordRow>, grammars: Vec<BodyGrammar> }   // one product's view: kernel rows, its own rows, its grammars
pub fn lex(src: &[u8]) -> TokenStream;                            // never fails: bad bytes become error tokens (R10101 lexical_invalid)
pub fn parse(tokens: &TokenStream, table: &KeywordTable) -> Cst;  // error-tolerant; error nodes span bad tokens; resumes at the next item keyword
pub fn print(cst: &Cst) -> Vec<u8>;                               // byte-identical to the source
pub fn fmt(cst: &Cst, layout: &LayoutTable) -> Vec<u8>;           // trivia only; applies exactly the retired-spelling fix-its
// owned by T09 (IC-AST, IC-FRONTEND)
pub trait FrontEnd {
    fn product(&self) -> ProductLetter;  fn extension(&self) -> &str;  fn grammars(&self) -> &[BodyGrammar];
    fn check_kinds(&self) -> &[CheckKindRow];  fn relation_restrictions(&self) -> &RelationTable;
    fn producers(&self) -> &[ProducerSig];  fn checkers(&self) -> &[CheckerSig];
}
pub fn register(front: &dyn FrontEnd) -> Result<KeywordTable, RegistrationError>;   // at product start: every head word of the product's rows has exactly one grammar
pub fn lower(cst: &Cst) -> (Ast, Vec<Diagnostic>);                // spans kept; retired spellings reported with a machine-applicable fix-it
pub trait ResolveCtx { fn qualify(&self, name: &Path, at: Span) -> Option<CanonicalPath>; }   // implemented by regolith-tir; a test implements it over a map
pub fn semantic_hash(node: &AstNode, ctx: &dyn ResolveCtx, profile: ProfileVersion) -> Sha256;   // CANON K7 rules (1)-(6); ProfileVersion is regolith_hash's
pub fn parse_term(cst: &CstNode) -> Result<TermDecl, Diagnostic>; // CANON K34
```

Invariants: `print(parse(lex(b))) == b` for every input; `lithos fmt` changes trivia only (and applies exactly the retired-spelling fix-its); `semantic_hash` is the one normaliser for `body_hash`, `term_hash`, `expr_hash` and `bounds.when` (CANON K7): the six steps of CANON K7 over the K7 Tag table: unit literals as `(qty (num <CN triple>) (dim ..) (kind ..))`, consts inlined, other names as canonical paths, no folding and no reordering, `sha256(lp("lithos.k7.sexp") enc(root))`; `conformance/lithos/hash/vector_k7_01.json` passes on both hosts; the normaliser version is part of the profile version (decision U-D8), so a normaliser change stales exactly the hashes it produced. CANON K7, K15, K34. Codes: `R10101 lexical_invalid`, `R10102 reserved_word_as_name`, `R10201 syntax_unexpected` to `R10204 keyword_foreign`, `R10317 bracket_as_interval` to `R10320 wave_lanes_ragged`. Tier v0.

## IC-TIR: `regolith-tir`

Responsibility: name resolution and the typed IR over the type spine (4.5); the `use` checks of [2.4.6](../02_boundaries/2_4_interface_catalogue.md); noise-symbol creation for every toleranced literal and imported source.

```rust
pub struct FactBase { .. }                                        // stage 0 (13.3): accepted carries, narrowed records, the unit and kind tables, the profile, the lock
impl FactBase { pub fn load(carries: &[Carry], records: &[Record], units: &UnitTable, lock: &Lock) -> Result<FactBase, Vec<Diagnostic>>; }
pub struct ValueId(u32);  pub struct ItemId(u32);
pub struct TirValue { repr: Repr, dim: Dim, kind: KindId, domain: Domain, frame: Option<FrameId>, band: BandClass, shape: Shape, span: Span }
pub struct TirItem { id: ItemId, head: Symbol, name: CanonicalPath, values: Vec<ValueId>, children: Vec<ItemId>, span: Span }
pub struct Tir { .. }
impl Tir {
    pub fn items(&self) -> &[TirItem];  pub fn item(&self, id: ItemId) -> &TirItem;  pub fn value(&self, id: ValueId) -> &TirValue;
    pub fn band(&self, id: ValueId) -> Option<&Band<()>>;  pub fn uses(&self) -> &[Binding];  pub fn sources(&self) -> &SourceTable;
}
pub fn resolve_and_type(ast: &Ast, facts: &FactBase, spine: &SpineRules) -> Result<Tir, Vec<Diagnostic>>;
pub fn resolve_use(u: &UseHeader, facts: &FactBase) -> Result<Binding, Vec<Diagnostic>>;   // R26001 no_edge-R26007 carry_failed, R26101 case_space_unmapped
pub fn freshness_all(uses: &[UseHeader], facts: &FactBase) -> Vec<Diagnostic>;           // one batched R26005 carry_stale before other stage-2 work
```

Invariants: forward only (a later stage never retypes); every authored number has `source` or is refused; freshness for every `use` is computed before any other stage-2 work so one message names every stale import. CANON K3 (provenance), K4 (edges checked at `use`). Codes: the stage-2 `R2` families (`R20201 name_unresolved`, `R25xxx` spine codes, `R26001 no_edge` to `R26205 carry_cycle`). Tier v0.

## IC-SYM: `regolith-sym`

Responsibility: the total symbolic toolbox (4.9 `sym`).

```rust
pub struct Expr(Arc<Node>);  pub struct Sym(Symbol, Unit);
pub fn canonical(e: &Expr) -> Expr;  pub fn same_tree(a: &Expr, b: &Expr) -> bool;   // the only equalities
pub fn d(e: &Expr, x: &Sym) -> Expr;  pub fn subst(e: &Expr, m: &[(Sym, Expr)]) -> Expr;
pub fn cancel(e: &Expr) -> Guarded<Expr>;                          // returns its side condition; never silent
pub fn ad_forward(e: &Expr, at: &[(Sym, Band<()>)]) -> (Band<()>, Vec<Band<()>>);
pub struct Lagrangian { pub l: Expr, pub q: Vec<Sym>, pub qdot: Vec<Sym>, pub t: Sym, pub q_ext: Vec<Expr> /* generalised forces */ }
pub fn euler_lagrange(l: &Lagrangian, fuel: Fuel) -> Result<Vec<Eq>, SymError>;
pub struct Hamiltonian { pub h: Expr, pub q: Vec<Sym>, pub p: Vec<Sym>, pub t: Sym }
pub fn hamilton(h: &Hamiltonian, fuel: Fuel) -> Result<Vec<Eq>, SymError>;
pub fn legendre(l: &Lagrangian, over: &SourceBox, fuel: Fuel) -> Result<Hamiltonian, SymError>;   // unproved: singular_hessian
pub fn to_first_order(eqs: &[Eq], state: &[Sym]) -> Result<OdeSystem, SymError>;                // R26339 dynamics_algebraic_loop
pub fn linearize(f: &OdeSystem, at: &Point, over: &SourceBox, split: u32, fuel: Fuel) -> Result<Linearization, SymError>;
pub struct Linearization { pub a: Mat<Band<()>>, pub b: Mat<Band<()>>, pub c: Mat<Band<()>>, pub d: Mat<Band<()>>, pub residual: Vec<Interval<Exact>>, pub equilibrium: Vec<Interval<Exact>>, pub conservative: bool }
pub fn root_of(p: &Poly<Exact>, index: u32) -> AlgebraicNumber;   // a value; evaluation v0.5
```

Invariants: every function is total under `fuel` (exceeded fuel is `SymError::Fuel`, printed `R26340 sym_fuel_exceeded`, never a producer call); the residual bound holds over the whole box measured against the returned matrices; units are carried on every `Sym` and every matrix entry. Codes: `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded` (`R26338 dynamics_hand_unlinked` compares two plants and a `computed_from` link, which this crate never sees: it is `regolith-obligation::check_relation`). Tier: v0 (everything except `root_of` evaluation, v0.5). Conformance: the derivative rule set against SymPy as parity oracle; the residual containment property by random sampling inside the box. Callers in v0: the compilers that emit `Dynamics@1` (hematite, fluorite, the cuprite plant composer) and `regolith-lti`; `regolith-uncertain` never calls this crate (a caller with exact partials builds the band through `Band::linear`); quartzite's surface (`std.control.model`, `linearize`) is quartzite v0.5 and its Lagrangian model layer quartzite later (quartzite s40.0).

## IC-LTI: `regolith-lti`

Responsibility: typed LTI values, discretisation, realization, certificates, transforms, the interval DFT, the discrete plant view (4.9 `lti`).

```rust
pub struct Tf<D: Domain> { num: Poly<Band<()>>, den: Poly<Band<()>>, unit_in: Unit, unit_out: Unit, dom: D }   // D = S | Z { ts: Exact }
pub struct Ss { a: Mat<Band<()>>, b: Mat<Band<()>>, c: Mat<Band<()>>, d: Mat<Band<()>> }
pub enum Discretization { Zoh, Foh, Tustin { prewarp: Option<Exact> }, Gbt { alpha: Exact }, Matched }
pub fn to_z(h: &Ss, ts: Exact, m: Discretization) -> Result<Ss, LtiError>;            // zoh via Van Loan expm (profile)
pub fn routh_hurwitz(den: &Poly<Exact>) -> Certificate;  pub fn jury(den: &Poly<Exact>) -> Certificate;
pub fn kharitonov(den: &Poly<Interval<Exact>>) -> Certificate;                        // s domain only
pub fn edge_theorem(den: &AffinePoly, max_params: u32) -> Certificate;
pub fn closed_loop_cert(k: &Mat<Exact>, plant: &Ss) -> Certificate;
pub enum Norm { Sum, Unitary, Mean, CtDensity }
pub fn dft(x: &[Interval<Exact>], ts: Exact, window: Window, norm: Norm, fuel: Fuel) -> Result<Spectrum, LtiError>;   // radix-2 v0; Bluestein v0.5
pub fn idft(x: &Spectrum, norm: Norm, fuel: Fuel) -> Result<Vec<Interval<Exact>>, LtiError>;
pub fn mag_at(h: &Tf<impl Domain>, f: &Quantity) -> Result<Interval<Exact>, LtiError>;  // Hz only; rad/s is R25314 angle_exponent_mismatch
pub fn discrete_plant(p: &PlantView, ts: Exact, m: Discretization) -> DiscretePlantView;   // read-only (CANON K4)
pub enum Certificate { Proved, ProvedUnder(Vec<Premise>), Unknown, Refuted { vertex: Point, witness: Witness }, Bounded(u32) }
```

Invariants: every function is total under the profile; a result carries `conservative` where a remainder was taken; the Fourier convention is one; `s` and `z` values never mix (`R25305 tf_domain_mismatch`, `R25307 sample_period_mismatch`). CANON K4 (`discrete_plant`). Tier v0; Bluestein DFT and bilateral transforms v0.5. Conformance: python-control parity corpus (containment of the reference values).

## IC-NET: `regolith-network`

```rust
pub struct Network<K: NodeKind> { nodes: Vec<Node<K>>, elements: Vec<Element<K>> }
impl<K: NodeKind> Network<K> {
    pub fn add_element(&mut self, e: Element<K>) -> Result<ElementId, NetError>;   // a node of another kind is refused
    pub fn tf(&self, a: NodeId, b: NodeId) -> Result<Tf<S>, NetError>;             // exact elimination in a fixed order
    pub fn dc(&self) -> Result<Solution, NetError>;                               // linear networks
    pub fn pwl_regions(&self, cap: u32) -> Result<Vec<Region>, NetError>;         // cap from policy, no default
    pub fn trapezoidal(&self, step: Exact, n: u32) -> Trace;                      // for producers and checkers; never a proof
}
```

Invariants: one kind per network; `tf` is bit-exact under the profile; above the PWL cap the operating point is a producer carry (4.9). CANON K70 (fluorite thermal-net soundness rules are applied by fluorite over this engine). Tier v0. Conformance: ngspice parity corpus.

## IC-CHECK: `regolith-checkers`

```rust
pub trait Checker { fn kind(&self) -> CheckerKind; fn recheck(&self, carry: &Carry, ctx: &CheckCtx) -> Verification; }
pub enum Verification { Verified, Unverified(Reason), Refuted(Witness) }          // a failed certificate recheck prints R26334 proof_recheck_failed
pub fn krawczyk(f: &IntervalFn, x: &SourceBox, iters: u32) -> Verification;       // unique zero in the box; v0.5
pub fn interval_solve(a: &Mat<Interval<Exact>>, b: &[Interval<Exact>]) -> Result<Vec<Interval<Exact>>, CheckError>;
pub fn riccati_residual(gains: &Mat<Exact>, plant: &Ss, kind: CareOrDare) -> Verification;
pub fn cholesky_outward(p: &Mat<Exact>) -> Verification;
pub fn root_isolation(p: &Poly<Exact>, roots: &[Interval<Exact>]) -> Verification;   // v0.5
```

Invariants: a checker recomputes from the carry's request inputs, never from its reported verdict; certificate kinds are affine form, Krawczyk box and covered mode table (CANON K23 D3). Tier v0; Krawczyk and root isolation v0.5.

## IC-PROFILE: `regolith-profile`

```rust
pub const PROFILE: ProfileVersion = ProfileVersion("regolith-profile 1");   // the type is regolith_hash::ProfileVersion; these bytes enter every request_hash; short form "v1" (N14-L220)
pub struct ProfileConstants { /* every field of data/profile_v1.toml, 4.7 */ }
pub fn constants() -> &'static ProfileConstants;
pub fn expm_van_loan(a: &Mat<Exact>, prec: u32) -> Mat<Interval<Dyadic>>;   // exact input (4.7 Pinned algorithms); a band matrix goes through expm_band
pub fn expm_band(a: &Mat<Band<()>>, prec: u32) -> Result<Mat<Interval<Dyadic>>, ProfileError>;   // 4.7: expm of the nominals widened by the perturbation bound; R25414 past the exp range
pub fn interval_solve(a: &Mat<Interval<Exact>>, b: &Mat<Interval<Exact>>, prec: u32) -> Result<Mat<Interval<Exact>>, ProfileError /* Singular | NotContracting */>;   // 4.7 Pinned algorithms; regolith-checkers::interval_solve calls it
pub fn bisect_monotone(f: &IntervalFn, x: Interval<Exact>, steps: u32) -> Interval<Exact>;
pub fn quantile(dist: &Dist, p: Exact) -> Result<Interval<Exact>, ProfileError>;   // uniform and trunc(uniform) exact; NotInProfile for norm and lognorm (4.7)
pub fn interpolate(table: &Table, x: &Exact) -> Result<Interval<Exact>, ProfileError>;   // only with a declared derivative or Lipschitz bound
pub fn validate_fp_env(env: &FpEnv) -> Result<(), Vec<MissingField /* T50805 lowering_field_missing */>>;      // CANON K19
```

Invariants: every member is bit-identical on both gated hosts (the `conformance/profile/` golden corpus, CI gate); no member calls a platform `libm`; changing any constant or member is a new `PROFILE` string. CANON K19, K72. Tier v0 (root isolation member v0.5).

## IC-HASH: `regolith-hash`

```rust
pub fn sha256(bytes: &[u8]) -> Sha256;
pub struct Sha256(pub [u8; 32]);
pub enum CanonValue { Object(BTreeMap<String, CanonValue>), Array(Vec<CanonValue>), String(String) }   // no number, bool or null
pub fn canonical_json(value: &CanonValue) -> Vec<u8>;             // RFC 8785 over CanonValue; ASCII keys
pub fn len_prefixed(parts: &[&[u8]]) -> Vec<u8>;                  // u64_le(len(p)) p, for each part in order
pub fn k8_hash(type_at_schema: &str, canonical_body: &[u8], computed_from: &[Sha256]) -> Sha256;   // CANON K8; computed_from sorted as raw bytes
```

Invariants: `canonical_json` never emits an IEEE number; `k8_hash` sorts the `computed_from` hashes by raw bytes and passes their concatenation as the third part; the published vector `conformance/lithos/hash/vector_01.json` passes on both hosts. CANON K8 (hash rule). Tier v0.

## IC-CARRY: `regolith-carry`

```rust
pub struct Carry { header: Header, request: Option<Section>, values: Option<Section>, claims: Option<Section>, waivers: Option<Section>, custody: Option<Section>, notes: Option<Section>, envelope: Envelope }
pub struct Envelope { computed_from: Option<Vec<CarryRef>>, inputs: Option<Vec<CarryRef>>, captured_by: Option<CarryRef> }
pub fn parse(bytes: &[u8], registry: &KindRegistry, profiles: &[ProfileVersion]) -> Result<Carry, AcceptError>;   // R00801 format_version_unsupported-R00813 platform_scope_mismatch
pub fn print(c: &Carry) -> Vec<u8>;                               // canonical; print(parse(x)) == canonical(x)
pub fn canonical_body(c: &Carry) -> Vec<u8>;                      // canonical_json(PJ(c)), CANON K8 Canonical text and projection
pub fn hash(c: &Carry) -> Sha256;                                 // CANON K8
pub fn self_hash(c: &Carry) -> Sha256;
pub fn request_hash(req: &Request, producer: &ProducerId, env: &NumericEnv, profile: ProfileVersion) -> Sha256;
pub fn integrity(c: &Carry) -> Integrity;                         // Intact | HandEdited | Malformed
pub fn freshness(c: &Carry, recomputed_request: Sha256, lock: &Lock) -> Freshness;   // Fresh | Stale(Vec<Reason>) | Orphaned
pub struct KindRegistry { .. }                                    // from data/kinds.toml (4.8)
impl KindRegistry { pub fn lookup(&self, kind: &str) -> Result<&KindRow, AcceptError /* R00803 kind_unregistered */>; }
// the lock (CANON K21; text form: 10.1, lithos.lock). The one lock type of the workspace (N14-L213).
pub struct Lock { locked: Vec<LockedLine>, packages: Vec<LockEntry>, engines: Vec<EngineLine>, store: Option<StoreLine>, refdes: Vec<RefdesLine> /* 4.8 [refdes] */, computed: Vec<ComputedLine> }   // `lithos-lock 1`
impl Lock {
    pub fn parse(bytes: &[u8]) -> Result<Lock, Vec<Diagnostic>>;    // M00108 lock_conflict_markers; a function of bytes
    pub fn print(&self) -> Vec<u8>;                                // canonical: sections in order, each sorted, one entry per line; parse(print(l)) == l
    pub fn lock_hash(&self) -> Sha256;                             // sha256 of the lines from `[locked]` to the line before `[computed]` (decision Q795)
}
```

Invariants: an inline body is at most 64 KiB; a value carry without `computed_from` is accepted by `parse` and refused by the ledger join (`R26337 computed_from_missing`, CANON K36); the registry is closed per kernel build. CANON K8, K36. Tier v0.

## IC-STORE: `regolith-store`

```rust
pub struct Uri(String);   // an RFC 3986 absolute URI, kept as written; schemes `file`, `https` (a ledger or blob store, 10.2); never parsed for identity (N14-L262)
pub struct BlobRef { pub sha256: Sha256, pub bytes: u64, pub uri: Option<Uri> }
pub struct Store { root: PathBuf /* .lithos/store */, remote: Option<Uri> }
pub enum StoreError { Missing /* M00106 store_ref_missing */, Mismatch /* M00118 store_hash_mismatch: the hash, or the length against `bytes` */ }
pub struct GcPlan { pub delete: Vec<Sha256> /* ascending, local store only */, pub bytes: u64 /* sum of their lengths */ }
impl Store {
    pub fn path_of(&self, h: &Sha256) -> PathBuf;                  // where lithos_io::Writer::put_blob writes; this crate opens no file for writing (N14-L217)
    pub fn get(&self, r: &BlobRef) -> Result<Vec<u8>, StoreError>; // M00106 store_ref_missing, M00118 store_hash_mismatch
    pub fn gc_plan(&self, pinned: &HashSet<Sha256>) -> GcPlan;     // never lists a member of `pinned`; the caller fills `pinned` from every spent set and retire row (K21)
}
```

Invariants: a blob is named by its hash only; `uri` is a hint. A blob whose length differs from `BlobRef.bytes` is refused like a hash mismatch, `M00118 store_hash_mismatch`, before its hash is computed. `gc_plan` lists only blobs of the local store (`root`), never a remote one. CANON K21. Tier v0.

## IC-LEDGER: `regolith-obligation`

Responsibility: claim records, the claim IR, outcomes and grades, the posture lattice, the relation registry (CANON K34), unmodelled terms and retire levels (K9-K12), waivers and ceilings (K10), the ledger join (R1-R3, closure, edges, one owner), staleness (K32), re-derivation in every `check` (K33), the cycle check (K36), debt (K35), transfer grade (K5 G1), serials (K17), the engine-hash rule (K20), the absence rule (K3) (4.6).

```rust
pub struct Claim { subject: SubjectId, name: Symbol, expr_hash: Sha256, case_set: CaseSpace, posture: Posture, span: Span }
pub struct ObligationRow { id: SubjectId, keyword: Symbol, expr_hash: Sha256, named_carries: Vec<CarryRef>, bounds: Bounds, proved_by: ProverRef, at: Option<Grade>, hard_limit: bool }  // Obligation@1 (K8)
pub enum Outcome { Proved(Option<Marker /* Bound | Linearised | Affinity */>), Refuted(Witness), Unproved(What) }
pub enum Grade { Unspecified, Sketch, Allocated, Contract, Assumed, Estimated, Measured, Proved }   // one chain
pub enum LeafClass { Scope, Spec, Rechecked, Sourced, SourcedTyp, Measured, Model, Authored, Waiver, Premise, Placeholder }   // 2.4.3
pub enum Leaf { Own { class: LeafClass, path: SubjectId }, Carried { field: SubjectId, grade: Grade, causes: Vec<Cause> } }   // Carried = one leaf_grades entry of an inline-derived carry (4.8)
pub struct Cause { grade: Grade, class: LeafClass, path: SubjectId }   // LeafClass::Model also stands for a closing step of method grade estimated (2.4.3)
pub struct LedgerRow { id: SubjectId, outcome: Outcome, grade: Grade, causes: Vec<Cause>, method: Grade, at: Option<Grade>, hard_limit: bool, waivers: Vec<Waiver> }   // hard_limit: the row reads a flagged field (2.4.3)
pub fn grade(leaves: &[Leaf], method: Grade) -> (Grade, Vec<Cause>);   // the grade function of 2.4.3; method = the method grade of the closing step (2.4.3)
pub struct ProofView { id: SubjectId, proves: Sha256, outcome: Outcome, method: Grade, leaves: Vec<Cause>, premises: Vec<Premise>, inputs: Vec<(CarryRef, Vec<FieldPath>)>, request_hash: Sha256 }   // Proof@1 as the join reads it (CANON K8, decision N14-L59)
pub struct FieldPath(Vec<PathSeg>);   // PathSeg = Name(Symbol) | Index(u32); covers(a, b) = a is a prefix of b or b of a at a segment boundary (CANON K8, decision N14-L77)
pub fn admit(row: &LedgerRow, min: Grade) -> bool;   // the admit rule of 4.6, premise clause and the one unproved exception included
pub enum TermKind { Delay, AddOut, Gain, Param, Dyn }
pub enum RetireLevel { Proof, Sim, Twin, Bench(Scope), Identify(Symbol), Premise(PremiseReason), ClosedDerived }
pub enum PremiseReason { Destructive, OneShot, UnsafeToExcite, Unobservable }
pub struct Term { ident: Symbol, kind: TermKind, observable: ObsRef, band: BandExpr, source: SourceRef, retire: RetireLevel, term_hash: Sha256 }
pub struct Waiver { slug: Symbol, site: SiteAddress, because: String, expires: Expiry }   // Expiry = On(Date) | ModeExit | Unset (3.6; Unset: an unsafe site, 4.6); R25904 waiver_expired reads On only
pub struct LedgerInput { records: Vec<ProductRecords> /* ProductRecords: the lithos-protocol record set of one product run */, carries: Vec<Carry>, lock: Lock, policy: Policy, as_of: Date, release: Option<Selector> }
pub struct Ledger { rows: Vec<LedgerRow>, diagnostics: Vec<Diagnostic>, summary: Summary }
pub fn join(input: &LedgerInput) -> Ledger;                       // one pass; never iterates to a fixed point
pub fn cycle_check(carries: &[CarryNode]) -> Vec<Diagnostic>;     // Tarjan SCC over computed_from only: R26205 carry_cycle, R26337 computed_from_missing
pub fn proof_stale(p: &ProofView, now: &LedgerView) -> Option<Diagnostic>;     // K32 (a) and (b): R26310 proof_stale, a defect case (11.11)
pub fn rederive(p: &ProofView, stage: &dyn ProvingStage) -> Result<(), Diagnostic>;   // K33: R26334 proof_recheck_failed (R26204 proof_hand_written is a tree scan of lithos-cli before the join, IC-IO scan_proof_files)
pub fn absence(rows: &[ObligationRow], proofs: &[ProofView]) -> Vec<Diagnostic>;   // K3 owner codes, emitter kernel(ledger_join)
pub fn check_relation(r: &RelationRow, ctx: &RelationCtx) -> Vec<Diagnostic>;      // R26320 relation_direction-R26329 structure_change_in_fit_chain, R26336 premise_reason_unchecked
pub fn transfer_grade(claim: &Claim, via: &[RefinesRow]) -> (Grade, Vec<OpenResidual>);   // K5 G1 with the retire-row cap
pub enum Debt { Finite(Exact), Inf }
pub struct ClaimDebt { margin: Exact, swings: Vec<(Symbol, Exact)>, hil: Debt, premise: Debt, gating: Debt }
pub fn debt_partial(slack: &BandExpr, term: &SourceId, at: &DebtPoint) -> Interval<Exact>;   // d_k = dS/ds_k, K35; a point when exact
pub fn hil_debt(claim: &Claim, terms: &[Term], slack: &BandExpr) -> ClaimDebt;            // K35; slack per comparison form; inf rules at margin <= 0
pub fn ladder(ledger: &Ledger) -> LadderPrint;   // bench_residuals, hil_debt, gating_debt, premises, latent_exceptions, retired_by_waiver
pub fn engine_check(result: &ResultView, lock: &Lock) -> Result<(), Diagnostic>;      // K20; M00120 engine_missing at release
```

Invariants: every row ends with exactly one outcome and one grade; a `proof` carry terminates in the ledger and is never a graph edge; the join is the same function the compilers link; the join reads only its `LedgerInput` (no file, no clock: `as_of` is read once by the caller); `estimated` and the grade chain stay (CANON K23 D4 rejected). CANON K3, K5 G1, K8-K12, K17, K20, K32-K36. Codes: `R26101 case_space_unmapped`, `R26201 intent_reads_use` to `R26205 carry_cycle`, `R26301 export_unproved` to `R26311 release_image_mismatch`, `R26320 relation_direction` to `R26337 computed_from_missing`, `R26341 ledger_not_released`, `R25221 posture_waiver_misplaced`, `R25904 waiver_expired` to `R25906 waiver_binding_changed`, and the product absence codes it emits on the owner's behalf. Tier v0. Conformance: the BLDC slice ledger ([implementation plan](../14_implementation_plan/README.md)) and one two-product fixture per kernel-emitted absence code.

## IC-DIAG: `regolith-diag`

Responsibility: the registry (4.11), the one printer, the JSON object, levels.

```rust
pub struct Code { letter: Letter, stage: u8, family: u8, seq: u8 }   // prints R25411 ksigma_on_asymmetric
pub enum Severity { Off, Report, Error }                             // never "warn"
pub struct Row { code: Code, slug: Symbol, template: String, fixit: Option<String>, waivable: bool, emitter: Emitter, owner: Product, card: Option<CardId>, since: Edition, renumbered_from: Option<Code> }
pub struct Span { file: Symbol, line: u32, col: u32, len: u32 }  pub struct Symbol(..);  pub enum ProductLetter { Q, G, C, H, F }   // the shared vocabulary (Shared types)
pub struct Registry { rows: Vec<Row> }                                // registry/<letter>.toml, merged at kernel build; duplicate code or slug = build failure
pub struct Diagnostic { code: Code, args: Vec<(Symbol, Arg)> /* the witness fields, by name */, emitter: Emitter, span: Option<Span>, severity: Severity, notes: Vec<String>, fixit: Option<FixIt> }
pub fn render_text(d: &Diagnostic, r: &Registry) -> String;          // "R25411 ksigma_on_asymmetric: <message>" then "  --> file:line:col", "  = fix: ..", "  = note: .."
pub fn render_json(d: &Diagnostic, r: &Registry) -> serde_json::Value;   // {"v":1,"code":..,"slug":..,"severity":..,"emitter":..,"span":{..},"message":..,"witness":{<name>:<rendered value>,..},"fixit":{"text":..,"replace":{..}},"notes":[..]}
pub fn explain(key: &str, r: &Registry) -> Option<Explanation>;      // by code or slug; an old code prints its new one for one edition
```

Invariants: a code is never printed without its slug; a slug is unique family-wide and is the waiver name; a non-waivable code is always `error`; a lowered level is a counted waiver; every registered code has a conformance fixture or the registry build fails (decision U-D26). The text and JSON formats are the ones of [13. Compiler](../13_compiler/README.md) (decision U-D14). CANON K13, K30. Tier v0.

## IC-TIME, IC-STRUCT, IC-SCHED, IC-QUERY, IC-PROTO

```rust
// regolith-time
pub struct Instant<C: Clock> { ticks: u64, epoch: EpochId }  pub struct Ticks<C: Clock>(u64);
pub fn before<C: Clock>(a: Instant<C>, b: Instant<C>, width: u8) -> Result<bool, TimeError /* R25216 epoch_mismatch */>;   // RFC 1982 over 2^width, width in 1..=64 (the clock counter's, quartzite 13.1): (b - a) mod 2^width in 1..=2^(width-1)-1
pub struct Event<C: Clock> { pub at: Instant<C>, pub source: Symbol }
pub struct Window<C: Clock> { pub open: Instant<C>, pub close: Instant<C> }          // half-open [open, close), one epoch
pub struct Mask<C: Clock> { pub windows: Vec<Window<C>> }                            // ascending, disjoint: the instants at which a source's events are masked (quartzite 21.3 storm mask)
pub enum Hold { Zoh, Foh, None }                                                      // the rate contract `hold:` (quartzite 20.1)
pub struct Waveform { pub t: Vec<Exact> /* s, strictly ascending */, pub v: Vec<Interval<Exact>> /* same length */, pub unit: Unit, pub hold: Hold }
pub struct ClockTree { sources: Vec<ClockSource /* Band<Hz> */>, derived: Vec<DerivedClock> }
// regolith-structured
pub struct Mat<T> { rows: usize, cols: usize, row_units: Vec<Unit>, col_units: Vec<Unit>, data: Vec<T> }
pub enum Structure { General, Sym, Spd, Diag, Tri, Orth }
pub enum LieGroup { Rot2, Rot3, Pose, Sphere }   pub struct FrameForest { .. }
impl FrameForest { pub fn add(&mut self, child: FrameId, parent: FrameId, pose: Pose) -> Result<(), FrameError>; pub fn path(&self, a: FrameId, b: FrameId) -> Result<Pose, FrameError /* R25308 frame_mismatch */>; }
// regolith-sched
pub fn srp_ceilings(tasks: &[TaskSpec], resources: &[ResourceSpec]) -> Ceilings;
pub fn response_time(task: &TaskSpec, higher: &[TaskSpec], blocking: Exact) -> Result<Interval<Exact>, Unschedulable>;   // fixed point bounded by the deadline
pub fn data_age(chain: &[Edge]) -> Interval<Exact>;  pub fn stack_bound(levels: &[LevelSpec]) -> u64;
// regolith-query
pub fn select(set: &RegisteredSet, pred: &ConstExpr, rank_by: Option<&ConstExpr>, from: &CarryRef) -> QueryResult;   // stable identity tie-break
pub fn any_of(members: &[CapabilityRow]) -> CapabilityRow;           // intersection of guarantees
pub fn explain(q: &QueryResult) -> Vec<CandidateNote>;
// regolith-proto
pub struct Proto { layers: BTreeMap<Owner /* Electrical | Cycle | Driver */, Layer> }   pub struct Wave { lanes: Vec<Lane>, domain: DomainId }
```

Invariants: `before` is correct only within half the counter range, refuses a `width` outside `1..=64` (a serial width error; the width is the `wrap<W>` type width, so a source program cannot reach it and the refusal guards IC-TIR input), and is false for both `before` and `after` at equality and at exactly half range (quartzite 13.1; decision N14-L693, N14-L694); factorizations are the only division; `response_time` never iterates past the deadline; `select` is total and its result is printed with its predicate; a proto layer from a non-owner is `R10319 proto_layer_foreign`, ragged wave lanes `R10320 wave_lanes_ragged`. CANON: `sched` feeds K37 `hb_jitter` and the K9 A5 band. Tier v0.

## IC-RECORDS-SCHEMA: `regolith-records`

```rust
pub enum Schema { PartIdentity, Material, Medium, Boundary, CapabilityRow, InstrumentRow, PlantTermsFacet }
pub fn validate(rec: &Record, schema: Schema) -> Result<(), Vec<Diagnostic>>;   // R25901 outside_validity_domain, R25902 capability_expired, R25903 row_without_source
pub fn narrow(row: &Record, valid: &SourceBox) -> NarrowedRecord;            // carries its validity box
pub fn facet_consistency(header: &PartIdentity, facets: &[FacetView]) -> Vec<Diagnostic>;
```

Invariants: regolith holds schemas, never rows; every row has `source`; `hard_limit` is a field flag, never a carry. CANON K5 (instrument row), K10 (`hard_limit`), K31 (typ-only rows), K39 (hematite material records), K71 (fluorite boundary). Tier v0.

## IC-SCENARIO, IC-RNG

```rust
// regolith-scenario
pub enum ResultLevel { Sim, Twin, Bench }                         // CANON K12; proof is the compiler, no field level
pub enum Verdict { Pass, PassNoted, Fail(Witness), FailModelFault, FailToolDefect, Inconclusive(InconclusiveReason), Incomplete(IncompleteReason), Blocked(BlockedReason) }
pub struct FaultClass { site_class: SiteClass, owner: Product, values: Vec<FaultValue> }
pub fn parse_test(cst: &CstNode) -> Result<TestDecl, Vec<Diagnostic>>;   // R26611 evidence_below_proved-R26615 expect_unbounded
pub fn counts_toward_release(v: &Verdict) -> bool;                       // Pass and PassNoted only
// regolith-rng
pub fn stream(seed: u64, run: u32, name: &str) -> Philox4x32_10;         // key and counter prefix per 4.9 (lithos.rng.v1)
pub fn draw_u(s: &mut Philox4x32_10) -> Exact;                           // (w + 1/2) / 2^32
```

Invariants: no retry of identical inputs, no quarantine, no warning channel; a stream depends only on `(seed, run, name)`; event ties order by `(time, stable_id)`. CANON K12, K16. Tier v0.

## IC-SOLVE: `regolith-solve`

```rust
pub type MatF = Mat<f64>;                                         // regolith-structured
pub enum SolveError { Singular { pivot: usize }, NonFinite, Shape }
pub fn solve_dense(a: &MatF, b: &MatF) -> Result<MatF, SolveError>;   // LU with partial pivoting; a tie picks the lowest row
pub fn expm(a: &MatF) -> Result<MatF, SolveError>;                // Pade of fixed degree 13 with scaling and squaring; the squaring count from the binary exponent of the 1-norm
pub struct Discrete { pub ad: MatF, pub bd: MatF }
pub fn discretize_exact(a: &MatF, b: &MatF, dt: f64) -> Result<Discrete, SolveError>;   // one expm of the augmented matrix [[a, b], [0, 0]] * dt
pub fn step_exact(d: &Discrete, x: &mut [f64], u: &[f64]);        // x := ad x + bd u, rows in order, each row summed left to right
pub trait Rhs { fn dim(&self) -> usize; fn eval(&mut self, t: f64, x: &[f64], u: &[f64], dx: &mut [f64]); }
pub fn rk4_step(f: &mut dyn Rhs, t: f64, dt: f64, x: &mut [f64], u: &[f64], scratch: &mut [f64]);   // classical RK4; scratch holds 5 * dim
pub struct NewtonCfg { pub max_iter: u32, pub tol: f64 }
pub enum NewtonEnd { Converged { iters: u32 }, MaxIter, Failed(SolveError) }
pub trait Residual { fn dim(&self) -> usize; fn eval(&mut self, x: &[f64], r: &mut [f64], jac: &mut MatF); }
pub fn newton(f: &mut dyn Residual, x: &mut [f64], cfg: &NewtonCfg) -> NewtonEnd;   // v0.5: the skeleton only; no v0 caller
```

Invariants (decision N14-L363, block by N14-L406): only `+ - * /` and `sqrt` on `f64`, one operation per statement in the order the doc test of each function pins; no `mul_add`, no `f64::exp`, `sin`, `powf` or any other platform `libm` call; no sum over an unordered collection; no thread; a non-finite intermediate is `SolveError::NonFinite`, never a returned value; no crate on a proof path depends on this one (R-i of 14.2.3). The results are `F64` readings: none is an enclosure and none reaches a `Proof@1`. Dependencies: `regolith-num`, `regolith-structured`, `regolith-diag` (14.2.2). Cases: bit-pattern goldens `conformance/profile/solve/*.json` (inputs and outputs as hex `f64`), equal on both gated hosts and on two runs. The Pade degree and the tie rule are proposed here and frozen with the first golden. Tier v0 (`newton`: v0.5).

## IC-LSP: `regolith-lsp` (v0.5)

One shared crate over `syntax` and `tir`: diagnostics, go-to-definition, hover with the spine type and unit, fix-its; embedded by each product binary as `<prod> lsp` (one server per product binary; decision U-D15). It uses the in-memory caches of [13. Compiler](../13_compiler/README.md) and writes no file. Not in v0: `lithos fmt`, `--format json` diagnostics with spans and fix-its, and `lithos explain` cover editors until then.

```rust
pub fn serve(front: &dyn FrontEnd, check: &dyn Fn(&WorkspaceView) -> Vec<Diagnostic>, io: LspIo) -> Result<(), LspError>;   // `check` is the product's own check entry; the server calls no product crate
```

## CANON rows the kernel implements

| CANON row | Crate and function |
|---|---|
| K3 restatement, absence emitter | `regolith-obligation::absence`, `join` |
| K5 E1 narrowing, G1 transfer grade, instrument rows | `regolith-uncertain::narrows_ok`, `regolith-obligation::transfer_grade`, `regolith-records` |
| K7 semantic hash, `R26332 fit_unpinned`, `R26333 plant_edit_same_fit` | `regolith-syntax::semantic_hash`; the read checks in `regolith-tir::resolve_use` and the publish check in `regolith-obligation::join` |
| K8 registry rows, hash rule, file and hash names | `regolith-carry` (registry, `hash`, `canonical_body`), `regolith-hash` |
| K9 term bands and the exact rule; K10 retire rules, premises, ceilings; K11 eps naming; K12 retire versus `proved_by`, result levels | `regolith-obligation` (terms, relation check, closure map), `regolith-scenario::ResultLevel` |
| K13, K30 code format and numbering | `regolith-diag` |
| K15 interval spelling | `regolith-syntax` (lexer, `R10317 bracket_as_interval`) |
| K16 PIL posture, K19 b2b and `fp_env` | `regolith-scenario` (posture of target counters), `regolith-profile::validate_fp_env` |
| K17 serials | `regolith-uncertain::narrows_ok`, `regolith-obligation` (`retire: identify`) |
| K20 engine hash | `regolith-obligation::engine_check` |
| K21 store and lock format | `regolith-store`; the lock type `Lock` (parse, print, `lock_hash`) in `regolith-carry`; the lock file protocol in `lithos-io` |
| K22 unit table | `regolith-units` |
| K23 D3 certificate kinds, `R26335 rev_incoherent` | `regolith-checkers`, `regolith-obligation` |
| K28 `std.control` specification | 4.12 (a regolith-checked source package, `packages/std.control`) |
| K31 typ-only rows | `regolith-records` |
| K32 staleness, K33 re-derivation and gate edge | `regolith-obligation::proof_stale`, `rederive`, `join` |
| K34 term grammar, relations, `term_hash`, `omits` | `regolith-syntax::parse_term`, `regolith-obligation::check_relation` |
| K35 debt | `regolith-uncertain::Band::coefficient`, `regolith-obligation::hil_debt`, `ladder` |
| K36 `computed_from` and the cycle check | `regolith-carry::Envelope`, `regolith-obligation::cycle_check` |
| K72 profile constants | `regolith-profile` |

The rows not listed (K1, K2, K4, K6, K14, K18, K24-K27, K29, K37-K48, K60-K71 except those named) are product or boundary rules: the kernel stores and joins their records but owns none of their text.
