Up: [4. regolith](README.md) | Prev: [4.8 Carries: file, hashes, lifecycle](4_8_carries.md) | Next: [4.10 Module inventory](4_10_module_inventory.md)

# 4.9 Kernel libraries

Status: current

Each library below is one crate or one module of a crate; 4.10 gives its interface contract, invariants and tier.

## network<kind>

One modified nodal analysis (MNA) engine, parameterized by a node kind from the kind lattice (crate `regolith-network`, IC-NET). In plain words: a network is points (nodes) joined by elements; each node has an across value, such as a voltage, measured against a reference, and each element carries a through value, such as a current, and what flows into a node flows out; one engine solves electrical, thermal, hydraulic and mechanical networks alike.

| Kind | Across, through | Owner of instances |
|---|---|---|
| `Electrical` | V, A | cuprite |
| `Thermal` | K (absolute nodes), W | fluorite (CANON K70) |
| `Hydraulic` | Pa or Pag (per `p_kind`), m^3/s (volumetric KCL is an incompressible-liquid hypothesis; a gas medium is fluorite v0.5, CANON K73-K79 reserved, and either refuses it or carries mass flow) | fluorite |
| `Mechanical` | m or rad, N or N*m (1-D lumped chains only, drivetrain and isolator; 6-DOF stiffness is a producer, `fea_result`) | hematite |

- **Electrical reference layer.** An `Electrical` network declares its references as named nodes of distinct roles: `ground` (signal return), `pe` (protective earth), `chassis` and `shield`. They are never merged implicitly: a `bond a -> b at x because "..";` is the only join, a `terminate s at p -> r` states where a shield is bonded, and a `barrier` separates two references whose creepage and clearance cuprite checks with distances and pollution degree from hematite evidence (`unproved` without them; [cuprite 7.7](../../cuprite/7_7_reference_layer.md)).
- **Advection.** Thermal advection (a fluid carrying enthalpy) enters only through element laws (fluorite epsilon-NTU), never as a network stamp; a `Hydraulic` network has no linear form and is `network_op` unless its derived graph is a single cycle (below).
- **One kind per network.** A node carries its kind; an element connecting nodes of two kinds is refused (`R25301 kind_mismatch`). Cross-domain coupling travels by carries, never by a mixed matrix.
- **Linear networks are total.** `net.tf(a, b)` is an exact rational transfer function computed by elimination in a fixed order, and it is bit-exact under the profile.
- **Piecewise-linear networks.** Diodes, switches and clamps are enumerated as regions, inline only while the count stays at or below `policy.cuprite.pwl_regions_max`. Above the cap the operating point is a `dc_op` producer.
- **Nonlinear operating points.** These are producers (pack `feldspar-net`; producer ids in 14.1): cuprite `dc_op`, fluorite `network_op` and `electrothermal_op` (v0.5). In v0 such a carry is the producer's local operating point, its uniqueness unproved (Krawczyk, below). A fluorite single-cycle loop is solved inline by bisection instead (4.7, CANON K67).
- **All kinds live here.** A product instantiates a kind and registers element nouns (`pipe`, `pump`, `net`) and their registry words; it never adds a kind of its own. The registry words of the fluorite `Valve` noun, owned by [fluorite](../../fluorite/README.md), are `characteristic: .linear | .equal_percentage` (the latter with `rangeability: R`), beside the direction and regime words.
- **Transient.** Trapezoidal stepping with a fixed step is available to producers and checkers; it is never a proof by itself.

## lti

`tf<s>`, `tf<z, ts>`, and `ss` with band entries (crate `regolith-lti`, IC-LTI); per-row and per-column units come from `structured`. Canonical form is state space; a polynomial is a view (quartzite s34.1). Discretization methods are `.zoh` (Van Loan matrix exponential, a profile member), `.foh`, `.tustin(prewarp:)`, `.gbt(alpha)` and `.matched`; each takes its required arguments and none has a default. The library covers realization (controllable, observable; balanced realization is a producer), total stability certificates (Routh-Hurwitz and Jury on exact coefficients, Kharitonov in the s domain only, the Edge Theorem, interval Gershgorin, small-gain delay robustness, quantized-coefficient certificates) and the interval DFT. The certificate list, its order by cost and the tier of each item are quartzite s34.4, which every product cites: items 1-4, 6, 7 and 9 are total and inline in v0; items 5, 8 and 10 rest on a float `P` solve that is a `feldspar-lti` producer (v0.5) followed by an inline outward-rounded check.

- **Statuses.** Every certificate returns `proved | proved_under([..]) | unknown | refuted(vertex, witness) | bounded(n)`; `unknown` becomes the ledger row `unproved: <certificate>`.
- **Discrete plant view.** `regolith_lti::discrete_plant(plant, ts, method)` is the read-only discretised view of a `Plant@1` that galena reads (CANON K4; decision U-D59): galena never owns a plant, it reads this view.
- **Closed-loop certificate.** `closed_loop_cert(K, plant)` proves that a stored gain stabilizes the stored plant for every plant in its band; it is the checker of every `satisfies` gain carry. Method (decision N14-L287): the closed-loop matrix `A_cl = A - B K` (for a z-domain plant, the `to_z` result, whose band entries become intervals by the band-matrix exponential of 4.7) is taken with interval entries (each band's `.wc`; source identity is dropped and the step is `conservative`); its characteristic polynomial is enclosed by the Faddeev-LeVerrier recurrence in interval arithmetic at `dyadic_precision_bits` (`c_n = 1`, `M_1 = I`, `c_(n-k) = -tr(A_cl M_k) / k`, `M_(k+1) = A_cl M_k + c_(n-k) I`). An s-domain polynomial goes to Kharitonov. A z-domain polynomial `p(z)` of degree `n` is mapped by `q(w) = (1 - w)^n p((1 + w) / (1 - w))` (exact integer weights, so the coefficient intervals of `q` follow by interval arithmetic), which is Hurwitz exactly when `p` is Schur, and `q` goes to Kharitonov; a leading coefficient interval of `q` that contains `0` is `unknown`. With exact entries the same path reduces to Routh-Hurwitz or Jury. `proved` here means the closed-loop matrix is Hurwitz or Schur for every entry of the bands, for the linear model only; it says nothing about saturation, the hold of 4.12, integrator limits, fixed-point quantization (4.12, dead band) or the delay of a real loop. A certificate that returns `unknown` is not accepted (fail closed): it is the ledger row `unproved: <certificate>` (Statuses above) and refuses the step that needs it (decision N14-L614).

**Transforms** (decision U-D10; one convention family-wide; quartzite s34.7 states the same from the language side):

| Transform | Definition | Tier |
|---|---|---|
| Laplace | unilateral from `0-` | v0 (table pairs over `sym`) |
| z | unilateral | v0 (table pairs) |
| continuous Fourier | ordinary frequency in Hz: `X(f) = integral x(t) e^{-j 2 pi f t} dt`; the angular form is a view | v0 |
| DTFT | `H(e^{j 2 pi f ts})`, periodic in `fs`; a frequency outside `0Hz..=fs/2` is refused by the reading language (quartzite `Q26413 lti_frequency_above_nyquist`), never folded | v0 |
| DFT | `dft(x, ts:, window:, norm:)`, all three arguments required; `norm:` in `.sum`, `.unitary` (times `1/sqrt(N)`), `.mean` (times `1/N`), `.ct_density` (times `ts`, unit `Q*s`); `N` is the transform length (the padded length when padded); `bin_freq(k) = k / (N * ts)`; `idft(X, norm:)` is the inverse of the named forward normalization; interval arithmetic with rational twiddle enclosures, outward-rounded, bit-identical; `N` bounded by fuel | radix-2 (`N` a power of two) v0; Bluestein for any `N` v0.5 |
| `rdft` | the half spectrum of a real sequence | v0 |
| frequency views | `bode`, `freq_cover`, `nyquist` with `encirclements: proved(n) \| unknown` | v0 |
| bilateral Laplace, DTFT objects beyond the table pairs | -- | v0.5 |
| inverse transforms outside the table pairs, closed-form integration | heuristic: the `feldspar-sym` producer, checked by `same_tree` or interval refutation | later |

## sym

The total symbolic toolbox (crate `regolith-sym`, IC-SYM). Expression trees are hash-consed in a canonical form over the rationals; `canonical` and `same_tree` are the only equalities. The crate provides exact differentiation (exact partials for a compiler that derives a closed form; the band engine has its own elementary partials, 4.4), substitution, guarded rewrites that return their side conditions (a cancellation is never silent), forward-mode automatic differentiation over exact values and over bands, equations of motion from a Lagrangian (`euler_lagrange`: `d/dt(dL/dqdot_i) - dL/dq_i = Q_i`) or a Hamiltonian (`hamilton`: `qdot = dH/dp`, `pdot = -dH/dq`; `legendre` from a Lagrangian, refused with `unproved: singular_hessian` when the Hessian in `qdot` is not invertible over the stated box), reduction to a first-order system `x_dot = f(x, u)`, and linearisation with a residual bound.

- **Total, inline, in the owning compiler** (decision U-D9). Differentiation and canonical arithmetic over the rationals are unique and bounded, so derivation and linearisation run inside the build of the product that owns the model, bounded by `policy { sym.fuel: n }`; exceeding the fuel is `R26340 sym_fuel_exceeded` and is never reclassified as a producer. A derived `Dynamics@1` is emitted by that compiler with `computed_from` naming the authored model carries (CANON K8, K36). A hand `ss` or `Dynamics@1` beside a derived one for the same plant with no `computed_from` link is `R26338 dynamics_hand_unlinked`; a closed algebraic chain or a DAE met by `to_first_order` is `R26339 dynamics_algebraic_loop`. A product keeps its own code only where the check is product-specific (quartzite keeps its `Q263xx` model codes, quartzite s40.2); where the fact is kernel-owned the kernel code prints.
- **Linearisation.** `linearize(f, at, over, split)` returns `A, B, C, D` (exact on the exact path, or bands) and a per-row residual bound proved by enclosing `f(z) - f(z0) - J (z - z0)` over each of at most `split` sub-boxes in affine arithmetic with one source per box axis and per parameter source; each smooth elementary primitive is enclosed by its profile affine form (4.7); the result is marked conservative. The residual and the equilibrium term `sup |f(z0, p)|` are the trusted part; the derivative `J` is measured against the residual, so a wrong derivative can only widen the bound (quartzite s40.3, s40.9 state the same trust argument). The derivative rule set is the trusted base of `sym` and has its own conformance corpus with SymPy as the parity oracle ([11. Testing](../11_testing/README.md)).
- **Heuristic work is a producer.** Simplification search, closed-form integration, inverse transforms outside the table pairs and numeric root finding fail U+T and run out of process in `feldspar-sym` (later tier), entering only as `derived` carries a kernel checker re-proves (`same_tree` after canonicalization, or interval refutation); a heuristic result with no checker is `R26601 unchecked_in_const`.
- **Roots.** `root_of(p, index)` names an algebraic number; it is inline only once real root isolation passes the profile gate (v0.5, 4.7).
- **No symbolic engine product.** There is no REPL or notebook; a later front end over `sym` would be one more product over regolith.

## Checkers and solvers

Crate `regolith-checkers` (IC-PROFILE consumers). Every checker implements one trait, `Checker::recheck(carry) -> Verification`; a failed recheck of a certificate is `R26334 proof_recheck_failed`.

| Checker | Proves | Used by | Tier |
|---|---|---|---|
| interval linear solve | the solution of `A x = b` lies in the enclosure, for every `A`, `b` in their bands | network, structured | v0 |
| Krawczyk | a unique zero of `F` in a search box the requester writes; in v0 a nonlinear `dc_op` or `network_op` is `describes` (4.8), posture `model_derived`, grade `estimated`, note `local_op` (the producer's local operating point) | `dc_op`, flownet operating points | v0.5 |
| Riccati residual | stored gains solve the CARE or DARE within the stated residual | `gains.*` carries | v0 (the gains come from a `feldspar-lti` producer in v0.5; v0 gains are sealed hand files checked by the same checkers) |
| outward Cholesky | `P` is positive definite; Lyapunov residual within bound | `lyapunov` carries | v0 |
| root isolation | each stored root enclosure contains exactly one root | `roots` carries | v0.5 |
| closed-loop certificate | stored `K` stabilizes the stored plant for every plant in its band | `satisfies` gain carries | v0 |
| fit recheck | a `Fit@1` narrowing satisfies CANON K5 E1 (`narrows_ok`, 4.4) | `lithos identify`, the ledger join | v0 |

The certificate kinds a kernel recheck accepts are three: an affine form, a Krawczyk box (v0.5), and a covered mode table (CANON K23 D3).

## time, structured, sched

- **time** (crate `regolith-time`). `Instant` and `Ticks` wrap with serial-number ordering (`before`, `after`, after RFC 1982, the serial-number arithmetic that survives counter wrap-around); a comparison gives the true order only when the two values are less than half the counter range apart; equal and exactly-half-range pairs are false for both `before` and `after` (quartzite 13.1), and the order comparison on a `wrap` value stays `R25214 angle_goes_round` (decision N14-L694). Wall and monotonic clocks are different kinds; instants of two epochs combined are `R25216 epoch_mismatch`. The module also holds events, windows, masks, waveform records and the `ClockTree` record (sources with tolerance, derived clocks, ratios) that galena `fabric`, the quartzite `runtime` tick and the simulator master tick all read. [B] RFC 1982, Serial Number Arithmetic, section 3.
- **Arithmetic modes.** One enum `{trap, wrap, sat}` behind the operator families: `+` must not overflow (a possible overflow is `R25505 overflow_path`; a conversion written `.to(T, .trap)` stops the chip if it overflows at run time), `+%` wraps, `+|` saturates. The exact family `+! -! *! /!` is not a run-time mode: it is a static obligation that the operation is exact (no overflow, no rounding), refused at compile time unless the engine proves it, so it has no run-time path (decision Q511 for the kernel half; quartzite s09 and s33 use the same reading). The same enum is behind the `.to(T, mode)` words and the `static x: T wrap | sat` store modes of every language.

  One table fixes each operator against each mode (decision N14-L691); each cell is cited to the owning product's code.

  | Operator | `trap` / no mode written | `wrap` | `sat` |
  |---|---|---|---|
  | `+ - *` | exact interval; narrowing it to a slot needs a mode (quartzite `R25001 narrowing_without_mode`); an intermediate beyond 64 bits is `R25101 intermediate_over_64`, beyond the program's budget `R25104 intermediate_over_budget`; a plain operator whose result can overflow with no mode is `R25505 overflow_path` | `+% -% *%` | `+\| -\|` saturate toward the sign of the true result (the upper bound on a positive result, the lower bound on a negative one) |
  | unary `-`, `abs` | exact; `-MIN` and `abs(MIN)` widen by one bit and never wrap | not a mode of these operators | not a mode of these operators |
  | shifts | exact | -- | -- |
  | `/` | `MIN / -1` overflows: `R25505 overflow_path`, unless the operand intervals exclude the pair | -- | -- |
- **structured** (crate `regolith-structured`). Vectors and matrices with per-row and per-column units, and the structure lattice (`sym`, `spd`, `diag`, `tri`, `orth`) as types. Factorizations are the only division. Lie groups `rot2`, `rot3`, `pose`, `sphere` have tangent spaces (after Sola, the published source whose tangent-space convention the module follows; [B] J. Sola, J. Deray, D. Atchuthan, "A micro Lie theory for state estimation in robotics", arXiv:1812.01537, section 2), used by frames and by tolerance on orientation. The frames forest lives here (4.5).
- **sched** (crate `regolith-sched`). Stack resource policy ceilings (a scheduling rule that bounds how long a task waits for a shared resource), response-time analysis as a fixed point bounded by the deadline, data age, and stack bound as a sum over levels. `response_time` feeds the K37 `hb_jitter` (CANON K37) and the A5 band (CANON K9).

## Record schemas and the part-identity header

regolith defines the schemas (crate `regolith-records`, IC-RECORDS-SCHEMA in 4.10). Data lives in magnetite packages pinned by hash.

| Schema | Required fields | Rule |
|---|---|---|
| part-identity header | `vendor.mpn@datasheet_rev`, package, pin names, pin-function table | one record per part; facets (electrical, thermal, mechanical) are parsed only by their owning product |
| material | grade, condition, form, thickness | every strength value names a basis and a source; strength fields are `hard_limit`; hematite's material records and tables packages are CANON K39 |
| medium | formulation, implementation with version | properties exist only as a `property_envelope` carry over a declared validity box |
| boundary | one record per assembly or system: `<name>: <Band \| Set> source ".."` | the one home of environment; every entry has `source`; its sets are case-space axes; no entry has a default; fluorite's instance is CANON K71 |

Any record narrowed from a library row (`material m: Alloy from rec { .. valid: { temp: a..=b } }`, `medium x: Medium from rec { .. valid: { temp, p } }`; the key is `temp` in every product, the `t_` prefix meaning time) carries a validity box; a read outside it is `R25901 temperature_not_covered`, printing the state that escaped. `facet_consistency` runs in `lithos check` and compares every product's facet against the one header. A datasheet row without min and max imports at grade `estimated` with its locator and enters the ladder only through a CANON K9 typ-only term or a max row (CANON K31). An instrument row is an entry of the release article's instrument facet set (CANON K5); `cal: none` is not a legal instrument row (CANON K16).

## Capability rows

A capability row is the one schema for a number a process, a shop, a standard or a vendor promises: a machining tolerance, a minimum wall, a bend radius, an ampacity table row, a pump curve grade, a pipe roughness. Hematite `process` rows, cuprite `std.tables` rows and fluorite registry rows are instances of it.

| Field | Rule |
|---|---|
| `value` | a `Band<Q>`, interval or set; never a typical value |
| `origin` | `.handbook`, `.vendor`, `.shop_measured(cpk: .., at: <IT grade>, n: .., date: "..")` or `.assumed` |
| `source` | required; a row with no source cannot enter a proof (`R25903 row_without_source`) |
| `expires:` | required for `.vendor`, `.shop_measured` and `.assumed`; a read after the date is `R25902 capability_expired`; a sealed release judges row expiry at its seal date, not at the date it is re-read: `R25902 capability_expired` fires for an unsealed build, and for a sealed one only when the row had expired when the seal was made. A tables package (`.handbook` rows) is read as verified only when `lithos.lock` records `verified_against` for its hash (10.1, Lock); otherwise each tables package read is one counted waiver, printed `tables unverified` |

`.assumed` row reads count as [4.6](4_6_obligation_spine.md), Grade and count, states; a `.shop_measured` row is the natural `lithos identify` target. Data lives in magnetite packages; regolith owns only the schema.

## Life and drift

`boundary.life` is a case axis (`0h..=80_000h`) like `power_mode`. `drift(a ..= b over boundary.life)` is a `Band` whose source is indexed by the life axis: hematite wear, fluorite fouling and cuprite component ageing are one form. A claim over a drifting value is checked at every life corner the posture reads (wc: both ends and every kink), and the life axis enters the case space of every claim that reads it.

## Queries

One engine evaluates `select` in every language (crate `regolith-query`; the spelling is [3. Syntax](../03_syntax/README.md), Queries). A query is a total function of its set, its predicate and its pinned source: the set is a finite named collection a front end registers (quartzite `contexts registers pins ports arrows modes shared protos`; hematite parts, mates, datums; cuprite library and supplier rows), the predicate is a const expression, `rank by` sorts with the stable identity as the total tie-break, and `from` pins the carry the rows come from. The result is a value and is printed with the predicate that produced it; `explain` adds, per candidate, the term that admitted or excluded it. A query in a proof position reads only a pinned source.

`any_of(a, b, ..)` is a set value whose guarantee is the intersection of its members' capability rows: removing a member can only widen the guarantee, adding one can only narrow it.

## Protocols and waves

`proto` and `wave` are kernel records (crate `regolith-proto`) so that three products read one declaration. A `Proto` record holds up to three layers keyed by owner (`electrical` cuprite, `cycle` galena, `driver` quartzite); the front end refuses a layer from a non-owner (`R10319 proto_layer_foreign`). A `Wave` record is a list of lanes, each a signal name and one symbol per cycle from `_ ~ / \ = . x` (low, high, rise, fall, data, hold, don't-care; [3. Syntax](../03_syntax/README.md), Wave literal; the fall symbol is written `\\` inside the literal), of one clock domain; lanes of unequal length are `R10320 wave_lanes_ragged`.

## Scenario core

The kernel defines the test grammar every language, simulator and bench shares (crate `regolith-scenario`); [11. Testing](../11_testing/README.md) is its catalogue. `test` is one scenario (`world`, `latent`, `fault`, `drive`, `expect`, `seed`, `runs`), `world`, `bind`, `suite` and `cosim` are its containers, `forall` quantifies a property test, and the temporal operators are `always`, `never`, `eventually`, `until` and `within`. Expressions inside a test are quartzite const syntax. Test result levels are `sim`, `twin` and `bench` (CANON K12; decision U-D70): `proof` is the compiler's own check, never a test result level, and there is no field level; `rig` and `article` are bench scopes (CANON K10), not levels. The twin level has two forms for galena, `twin(model)` (executes galena model actions) and `twin(impl)` (executes the implementation; each form's input as galena 6.9 gives it); a bare `twin` is `twin(model)` (decision U-D72); the per-product twin backends are CANON K12. The fault registry is `FaultClass{site class, owner, values}` ([11. Testing](../11_testing/README.md)); quartzite writes the same `fault site: activation;` step.

**Verdict.** One enum for every test result:

| Verdict | Means | Reasons | Counts toward release |
|---|---|---|---|
| `pass` | -- | -- | yes |
| `pass(noted)` | inside `.wc`, outside `.stat` | -- | yes |
| `fail(witness)` | -- | -- | no |
| `fail(model_fault)` | a measurement outside the design's `.wc` band; refutes the claim it names | -- | no |
| `fail(tool_defect)` | a verdict that changed on identical `(inputs, seed, run, backend)`, or a backend disagreement as 10.3, Default backend, states | -- | no |
| `inconclusive(reason)` | -- | `uncertainty`: the observed interval straddles the band; `mode`: an outside-band reading of a `conforms .. over` expectation with no mode witness ([11. Testing](../11_testing/README.md)); `ambient`: a bench entry whose measured `temp_amb` lies outside the `boundary.temp_amb` band of the claim it would close | no |
| `incomplete(reason)` | -- | `duration`, `needs_runs(n)`, `rate`, `unmodelled_access` | no |
| `blocked(reason)` | a bench step or session that did not run | `by(step)`, `locked(level)`, `unreachable` ([11. Testing](../11_testing/README.md), Resumable) | no |

Only `pass` and `pass(noted)` count toward a release gate; there is no retry of identical inputs, no quarantine and no warning channel (a bench `retest(..)` is a new signed entry, not a retry).

| Code | Refusal |
|---|---|
| `R26611 evidence_below_proved` | simulated or measured evidence offered for a proved obligation |
| `R26612 seed_missing` | a test with no `seed` whose suite (or the CLI run) gives none either |
| `R26613 noise_model_missing` | noise source without a noise model |
| `R26614 fault_target_kind` | fault target of the wrong kind |
| `R26615 expect_unbounded` | a temporal `expect` (`eventually`, `until`) with no `within` and no test `duration` |

```quartzite
world brownout_room {
    latent vbat: V = uniform(3.0Vdc..=4.2Vdc);
    latent temp_amb: degC = uniform(-20degC..=60degC);
}

test brownout_recovery runs [sim] {
    seed 0x2A;
    world brownout_room;
    latent r_esr: ohm = uniform(50mohm..=200mohm);    // scenario-local latent
    fault board.j1.vin: rail_droop(2.6Vdc, 30ms) at 1s;
    expect recovered: eventually (monitor.state == .ok) within 500ms;
}
```

## RNG

Random inputs come from a random number generator (RNG): a formula that turns a starting number, the seed, into a long sequence that looks random; the same seed always gives the same sequence, so a failing run can be replayed.

Philox4x32-10, counter-based, keyed by `(seed, run, stream_id)` (crate `regolith-rng`). `stream_id` is the sha256 of the stream's stable declared name, so adding a noise source never shifts another stream. The seed is always written (`R26612 seed_missing`). [B] J. Salmon, M. Moraes, R. Dror, D. Shaw, "Parallel random numbers: as easy as 1, 2, 3", SC11, section 3 (Philox). A run is reproducible bit for bit on every host, and event ties in traces order by `(time, stable_id)`. **Stream.** `stream_id = sha256(name)`, `name` the UTF-8 bytes of the stream's K1 path; `stream_id` enters `d` as its raw 32 bytes, never its hex text. `d = sha256(lp("lithos.rng.v1") lp(u64_le(seed)) lp(u32_le(run)) lp(stream_id))`, `lp(b) = u64_le(len(b)) b`. With `d_j` the little-endian u32 at bytes `4j..4j+4` of `d`: key `(d_0, d_1)`; counter `(n mod 2^32, n div 2^32, d_2, d_3)` for block `n = 0, 1, ..`. Philox4x32-10 is the Random123 function: multipliers `0xD2511F53`, `0xCD9E8D57`; key schedule constants `0x9E3779B9`, `0xBB67AE85`; ten rounds; the key bumped before every round but the first. Draw `i` (from 0) of a stream is word `i mod 4` of block `i div 4`; a stream has `2^66` draws and running past them is a defect of the caller. **Variates.** A draw is `u = (w + 1/2) / 2^32`, an exact rational strictly inside `0..1`. `uniform(lo, hi)` is `lo + (hi - lo) * u`, exact; a source variable is `e = 2 * u - 1`. `trunc(uniform, lo..=hi)` is `lo + (hi - lo) * u`, exact (v0). `norm`, `lognorm`, `trunc` over them and each step of `ou` take the midpoint of the profile quantile enclosure at `u` (4.7, distribution set); one draw per variate, no rejection. Those quantiles are not members of profile v1, so these variates are v0.5: they enter with their quantile member, and a v0 scenario that names one is refused as not in tier (decision N14-L297). `vectors/rng_vector_01.json` holds the Random123 known answers of Philox4x32-10 (`philox_kat`). A process draws in time order, one draw per step of its own rate, and nothing else advances a stream.

