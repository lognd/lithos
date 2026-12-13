# Math kernels: one definition, four readings

Status: current
Ticket: ~6Q0CEMT. Design note, not normative. Proposes; edits no spec text.
Date: 2026-12-12. Scope widened the same day by the owner: every kernel and solver of every
language, plus a strategy for adding a new one.

Sources read: lithos 4 (4.2, 4.4, 4.7, 4.9, 4.10, 4.12), 10.3-10.5, 11.12, 14.1, 14.2, 14.7;
quartzite s08, s09, s11, s14, s29, s34; galena 6.4, 6.5, 6.15; cuprite 7.10, 7.13, 7.21;
fluorite 4, 9, 11; hematite 3.3, 4.4, 4.10, 7.4, 8, 18; CANON K9, K19, K20; DECISIONS rows
U-D5, U-D6, U-D9, N14-L343, N14-L344, N14-L345; `Downloads/lithos-research` (s1, s4a, s5 as
background); the crates as they stand. Not read in full: quartzite s35, s40, s41, galena 6.6-6.9,
cuprite 7.3-7.9, hematite 5-6, lithos 11 except 11.12 and the gate list. Rows that rest on an
unread section are marked `nf` (not found in this sweep).

## 0. Summary

Four consumers need the same mathematics:

1. **Proofs** (the compilers discharging `require` rows): must be sound and bit-identical.
2. **Compile-time precomputation** (coefficients, gains, tables, discretized plants): must be
   exact or enclosed, then rounded once into the device format.
3. **Device run time** (quartzite on a microprocessor, galena on fabric): must be fast, bounded
   in time and memory, in `f32` or fixed point.
4. **Simulators and producers** (`lithos-sim`, the feldspar packs): must be fast in `f64` and
   reproducible.

Recommendation, in one paragraph. Split every operation by one question: **does it run on the
device?** If yes, it is written once as a *law* (a total, loop-bounded function in the shared
const language, shipped as source in a `std` package) and read four ways: exactly (proof),
exactly then rounded once (precompute), lowered to C in the device format (run time), and
lowered to the host (simulation). The proof reading models every device rounding as a bounded
error source, so the proof covers the emitted code. If no, it is kernel-only: written once in
Rust, generic over a small scalar trait, and instantiated at exact rationals, outward intervals
and `f64`. Anything that fails the U+T test stays a producer whose float answer the kernel
re-checks (guess and verify). One containment harness holds every fast reading inside its sound
reading. No third-party code enters a compiler, the kernel, or emitted firmware.

## 1. Words used

| Word | Meaning here |
|---|---|
| enclosure | a pair `lo..=hi` that provably contains the true value |
| sound | never claims more than is true; a sound bound may be loose, never wrong |
| outward rounding | rounding `lo` down and `hi` up, so an enclosure stays an enclosure |
| dyadic | a fraction whose denominator is a power of two; a binary machine holds it exactly |
| band | lithos 4.4 affine form: nominal plus one term per named error source |
| ulp | unit in the last place: the gap between two neighbouring floats at a magnitude |
| U+T | lithos 4.7: a routine's output is Unique and its step count is bounded (Total) |
| inline | runs inside a compiler build because it passes U+T |
| producer | an out-of-process solver that fails U+T; its result arrives as a carry (4.7, 10.5) |
| carry | a hashed result file one tool writes and another reads (4.8) |
| checker | kernel code that re-proves a producer result on every build (4.9) |
| posture, grade | how much a result may be trusted (`proved`, `model_derived`, `simulated`, ..) |
| law | this note: one device-runnable operation written once in the const language |
| reading | this note: one way of evaluating a law or a generic routine (a scalar type plus rounding) |
| IR | intermediate representation: the compiler's in-memory form of a program |
| lowering | translating the IR to a lower form (here: to C, or to host code) |
| monomorphization | the Rust compiler making one specialised copy of generic code per type |
| guess and verify | a float solver proposes an answer; exact or interval code proves it afterwards |
| containment test | for sampled inputs, the fast result must lie inside the sound enclosure |
| b2b | back-to-back: the same stimulus through two implementations, outputs compared (K19) |
| A6 | the ladder term for controller numerics (CANON K9): fixed-point or float error |
| ZOH, Tustin | two ways of turning a continuous system into a sampled one (quartzite 34.2) |
| SOS, DF1, DF2T | filter structures: second-order sections, direct form 1, transposed direct form 2 |
| MNA | modified nodal analysis: the standard matrix form of a circuit or flow network |
| Krawczyk | an interval test that proves a system has exactly one solution in a box |
| FMA | fused multiply-add: one rounding where two operations would round twice |

## 2. What exists today (crates)

| Crate | State | Relevant content |
|---|---|---|
| `regolith-num` | 2033 lines | bigint, `Exact` (`p/q * pi^k`), `Dyadic`, `Interval<T>`, `round_outward` |
| `regolith-uncertain` | about 1700 lines | `Band`, affine forms; `elem.rs` holds elementary enclosures that are outward but, by its own header, not the correctly rounded pair 4.7 requires |
| `regolith-profile` | 1795 lines | `expm` (Van Loan, Pade 13), bisection, interpolation, quantile, `fp_env`; its own private `iv.rs` interval type and its own `mat.rs` `Mat<T>` ("IC-STRUCT has no matrix type yet") |
| `regolith-sym` | 2389 lines | expression trees, calculus, `eval_band`, forward AD, mechanics |
| `regolith-structured`, `-lti`, `-network`, `-checkers` | stubs (4 lines) | nothing |
| `regolith-elem` | not created | 14.2 places the elementary members here |
| `quartzite-front`, `-mid`, `-emit`, `lithos-sim`, `feldspar-stats` | stubs | nothing |

Finding: duplication has already started inside the kernel. There are two interval types
(`regolith-num::Interval`, `regolith-profile::iv`), a matrix type living in the wrong layer
(`regolith-profile::mat`, L4, while `regolith-structured` is L3 and empty), and elementary
enclosures in `regolith-uncertain` instead of `regolith-elem`. Phase 0 of section 10 fixes
this before more code lands on top.

## 3. Inventory: every operation and who needs it

Columns. **P** compiler proof or obligation check. **C** compile-time precomputation.
**D** device run time. **S** simulator. **X** producer (float, out of process).
Class: `inline` (U+T, kernel), `law` (device-runnable, section 6), `X+chk` (producer, kernel
re-proves), `X graded` (producer, consistency check only, never `proved`), `ext` (external
engine as a process). Tier is the spec's where stated. `nf`: need inferred, not found stated.

### 3.1 Scalars, elementary functions, uncertainty

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | exact `p/q * pi^k` arithmetic, bigint, decimal round trip | x | x | | | | all | inline | `regolith-num` | v0, exists |
| 2 | dyadic outward interval arithmetic | x | x | | | | all | inline | `regolith-num` | v0, exists twice |
| 3 | complex interval arithmetic (evaluate `H(j w)`, `H(e^{j w ts})`, DFT bins) | x | x | | | | quartzite, cuprite | inline | `regolith-num` | v0, nf as a type |
| 4 | affine bands: `+ - * /`, `sqrt exp ln sin cos`, integer powers, kinks | x | x | | | | all | inline | `regolith-uncertain` | v0, exists |
| 5 | sensitivities (dual numbers), RSS `.stat`, first-order yield | x | x | | | | all | inline | `regolith-uncertain` | v0 |
| 6 | elementary enclosures `pi sqrt exp ln sin cos`, correctly rounded pair | x | x | | | | all | inline | `regolith-elem` | v0, not conforming yet |
| 7 | `tan`, `atan`, `atan2`, `asin`, `acos`, non-integer power | x | x | | | | quartzite (prewarp, `.phase_at`, margins, Lie `log`), hematite (`R^1.6`, 7.4) | 4.7 says not inline | -- | gap, section 9 item 3 |
| 8 | target floats `f16 f32 f64`, classes, soft float, directed rounding | x | x | x | x | | quartzite | law + emit | quartzite std, `quartzite-emit` | v0 |
| 9 | fixed point `fixed<iN, f>`, rounding words, `trap wrap sat` | x | x | x | x | | quartzite, galena | law + emit | `regolith-num` (mode enum), emitters | v0 |
| 10 | device elementary functions (`sin cos atan2 sqrt exp log`), CORDIC, table plus interpolation | x | x | x | x | | quartzite, galena | law + proved error bound | `std.math` | v0 (bound via `fp_env.libm` today) |
| 11 | integer and fixed range analysis, accumulator widths | x | | | | | quartzite, galena | inline | `regolith-uncertain` | v0 |
| 12 | float rounding-error bound `.ferr` (each rounding a fresh source) | x | | | | | quartzite | inline | `regolith-uncertain` | v0 |
| 13 | units and dimension algebra, kind lattice | x | x | | | | all | inline | `regolith-units` | v0, exists |
| 14 | RNG Philox, exact uniform variates; `norm`, `lognorm`, `ou` variates | | | | x | x | all tests | inline | `regolith-rng` | v0; normal family v0.5 |
| 15 | quantile functions (`uniform` exact; `norm`, `lognorm` enclosures) | x | | | x | x | all | inline / X | `regolith-elem`, `feldspar-stats` | v0 / v0.5 |
| 16 | Monte Carlo, Sobol indices, FORM, mixed-family quantiles | | | | | x | all | X graded | `feldspar-stats` | v0.5 |
| 17 | distribution and parameter fitting (`lithos identify`) | | | | | x | cuprite, fluorite, hematite | X+chk (`narrows_ok`) | `feldspar-stats` | v0 |
| 18 | run-count confidence (`1 - 0.05^(1/n)`), `Cpk` rows | x | | | x | | all tests, hematite | inline | `regolith-elem` | v0 |
| 19 | tolerance Monte Carlo, tolerance and part allocation | | | | | x | hematite | X graded / `allocated` | `feldspar-tol`, `feldspar-alloc` | v0.5 |

### 3.2 Dense and sparse linear algebra

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 20 | `vec`, `mat`, product, transpose, views, units per row and column | x | x | x | x | x | all | law + generic | `regolith-structured`, quartzite s14 | v0 |
| 21 | structure lattice `diag sym spd tri orth`, closure rules | x | x | x | | | quartzite, hematite | type rule | `regolith-structured` | v0 |
| 22 | factorizations `chol ldl lu qr`, solves, `det`, `inverse` | x | x | x | x | x | quartzite | law + generic | `regolith-structured`, `std.linalg` | v0 |
| 23 | exact Gauss-Jordan inverse, fixed elimination order | x | x | | | | cuprite (`net.tf`), profile | inline | `regolith-structured` | v0 |
| 24 | interval linear solve (inverse-midpoint preconditioner, 16 Krawczyk steps) | x | x | | | | cuprite, fluorite, quartzite | inline, pinned | `regolith-profile` | v0, partly exists |
| 25 | matrix exponential (Van Loan, Pade 13), band-matrix form | x | x | | | | quartzite, galena view, fluorite (`holds_for`, v0.5) | inline, pinned | `regolith-profile` | v0, exists |
| 26 | `f64` matrix exponential and linear solve | | | | x | x | sim, packs | generic at `F64` | proposed `regolith-solve` | v0 |
| 27 | characteristic polynomial (Faddeev-LeVerrier, interval) | x | | | | | quartzite, cuprite | inline | `regolith-lti` | v0 |
| 28 | outward Cholesky (positive definiteness), residual checks | x | | | | | quartzite | inline checker | `regolith-checkers` | v0 |
| 29 | eigenvalues, Schur, SVD, condition number, bounded pseudo-inverse | | | x (`pinv`) | x | x | quartzite | X+chk; device `pinv` is a law | `feldspar-linalg`, `std.linalg` | v0.5 |
| 30 | Lie groups `rot2 rot3 pose sphere`: `exp log`, Jacobians, renormalize | x | x | x | x | | quartzite, hematite (frames) | law + generic | `regolith-structured`, `std.linalg` | v0 |
| 31 | frames forest, pose composition (exact for right-angle rotations) | x | x | | | | hematite, quartzite | inline | `regolith-structured` | v0 |
| 32 | Kalman update and covariance propagation (`kalman` store mode) | x | | x | x | | quartzite | law | `std.control` | v0 |
| 33 | sparse factorization (large MNA, finite elements) | | | | x | x | cuprite, fluorite, hematite | X graded | `feldspar-net`, `feldspar-fea` | nf, later |

### 3.3 Polynomials, LTI systems, signal processing (s and z)

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 34 | polynomial arithmetic, Horner, `tf` algebra (series, parallel, feedback) | x | x | | x | | quartzite, cuprite | inline | `regolith-structured` (`Poly<T>`), `regolith-lti` | v0 |
| 35 | `tf` to `ss`, canonical realizations, descriptor elimination | x | x | | | | quartzite, cuprite | inline | `regolith-lti` | v0 |
| 36 | balanced realization, model reduction | | | | | x | quartzite | X+chk | `feldspar-lti` | v0.5 |
| 37 | discretization `.zoh .foh .tustin .gbt .matched .backward_euler .forward_euler` | x | x | | x | | quartzite, galena, sim | inline | `regolith-lti` | v0 (`.matched` needs roots) |
| 38 | delays: integer as states, Thiran fractional allpass | x | x | x | x | | quartzite | inline + law | `regolith-lti` | v0 |
| 39 | certificates: Routh-Hurwitz, Jury, Kharitonov, Edge Theorem, interval Gershgorin, small gain | x | | | | | quartzite, cuprite, galena | inline | `regolith-lti` | v0 |
| 40 | closed-loop certificate for stored gains | x | | | | | quartzite | inline checker | `regolith-lti` | v0 |
| 41 | frequency views: `mag_at phase_at`, margins, `bode`, `nyquist` encirclements, bandwidth | x | x | | | | quartzite, cuprite | inline | `regolith-lti` | v0 |
| 42 | time views: `step_settle`, `rise`, impulse-response L1 norm with spectral-radius tail | x | x | | | | quartzite | inline | `regolith-lti` | v0 |
| 43 | Lyapunov and Riccati solves (CARE, DARE), `lqr`, `lqe` | | | | | x | quartzite | X+chk (Riccati residual, Cholesky) | `feldspar-lti` | v0.5 |
| 44 | quadratic stability over vertices (one `P` for all: a semidefinite feasibility problem) | | | | | x | quartzite | X+chk | `feldspar-lti` | v0.5 |
| 45 | invariant sets: ellipsoid (closed form `c`); polyhedral (linear programs) | x | | | | x | quartzite | X+chk | `feldspar-lti` | v0.5; polyhedral later |
| 46 | real root isolation (Sturm, Descartes), `root_of`, `.poles()`, `.zeros()` | x | x | | | x | quartzite | X+chk, inline from v0.5 | `regolith-checkers`, `regolith-profile` | v0.5 |
| 47 | DFT: interval radix-2; Bluestein | x | x | | | | quartzite | inline, pinned | `regolith-lti` | v0 / v0.5 |
| 48 | run-time FFT, windows, FIR, decimation | | x (tables) | x | x | | quartzite, galena (nf) | law | `std.dsp` | v0 (library) |
| 49 | filter run-time structures: `df1 df2t sos`, `ema`, FIR step | x | x | x | x | | quartzite | law | `std.dsp` / `filter` store mode | v0 |
| 50 | filter analyses: coefficient quantization, overflow, accumulator width, limit-cycle and roundoff-noise bounds (Gramians) | x | | | | | quartzite | inline | `regolith-lti` | v0 |
| 51 | filter design (prototypes, windowed and equiripple FIR), section pairing (Jackson) | | | | | x | quartzite | X+chk (product equals `H`, exact) | `feldspar-lti` | v0.5 |
| 52 | `pid`, `pi_aw`, `rate_limit`, `limiter`, anti-windup | x | | x | x | | quartzite | law | `std.control` (4.12) | v0 |
| 53 | fixed-point plant solver on fabric (`lower plant`, mat-vec schedule, ROM) | x | x | x | x | | galena | law lowered by galena | `regolith-lti::discrete_plant` + galena | v1 |
| 54 | Laplace and z table pairs; inverse transforms beyond the table | x | x | | | x | quartzite | inline / X+chk | `regolith-sym`, `feldspar-sym` | v0 / later |

### 3.4 Symbolic

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 55 | canonical expression trees, `same_tree`, substitution, guarded rewrites | x | x | | | | all | inline | `regolith-sym` | v0, exists |
| 56 | exact differentiation, forward AD over exact values and bands | x | x | | | | all | inline | `regolith-sym` | v0, exists |
| 57 | Euler-Lagrange, Hamilton, Legendre, first-order reduction | x | x | | | | hematite, cuprite, quartzite | inline | `regolith-sym` | v0, exists |
| 58 | linearization with a proved residual bound (sub-box enclosure) | x | x | | | | quartzite s40 | inline | `regolith-sym` | v0 |
| 59 | interval Jacobian, mean-value enclosure (3D stacks) | x | | | | | hematite 4.10 | inline | `regolith-sym` + `-uncertain` | v0 (aligned case) |
| 60 | simplification search, closed-form integration, series, code generation | | | | | x | all | X+chk (`same_tree`, interval refutation) | `feldspar-sym` | later |
| 61 | equations of motion of an assembly from geometry | | | | | x | hematite | X graded | `feldspar-mech` | v0 |

### 3.5 Networks and nonlinear algebra

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 62 | linear MNA, exact `net.tf(a, b)` by fixed-order elimination | x | x | | | | cuprite, quartzite | inline | `regolith-network` | v0 |
| 63 | piecewise-linear region enumeration under a cap | x | | | | | cuprite | inline, pinned | `regolith-network` | v0 |
| 64 | thermal net interval solve, merge hull, radiation widening fixed point | x | | | | | fluorite | inline | `regolith-network` + fluorite | v0 |
| 65 | monotone bisection (Colebrook, single-cycle operating point) | x | | | | | fluorite | inline, pinned | `regolith-profile` | v0, exists |
| 66 | closed forms over bands (epsilon-NTU, NPSH, valve sizing, surge law, lug and buckling forms, fatigue, L10) | x | | | | | fluorite, hematite | inline | the product crates | v0 |
| 67 | table interpolation with a derivative or Lipschitz bound | x | x | x | x | | all (curves, media, datasheets) | inline + law | `regolith-profile`, `std.math` | v0, exists |
| 68 | nonlinear DC operating point (Newton, stated aids only) | | | | | x | cuprite | X graded; Krawczyk checker v0.5 | `feldspar-net` | v0 |
| 69 | hydraulic parallel-network operating point | | | | | x | fluorite | X graded; Krawczyk v0.5 | `feldspar-net` | v0 |
| 70 | coupled electro-thermal operating point | | | | | x | fluorite, cuprite | X graded | `feldspar-net` | v0.5 |
| 71 | AC sweep (complex linear solves over a frequency list) | | | | | x | cuprite | X graded | `feldspar-net` | v0 |
| 72 | fluid property envelopes (equation of state, CoolProp), sub-box hull queries | x (hull) | | | | x | fluorite | X graded | `feldspar-media` | v0 |
| 73 | load flow, short circuit, harmonics, PDN impedance, signal integrity (IBIS), noise integration | | | | | x | cuprite | X graded | producers of 7.10 | v1 |
| 74 | trace impedance and ampacity closed forms; field solver | x | | | | x | cuprite | inline / X | cuprite, a later pack | v0.5 / v1 |

### 3.6 Differential equations and fields

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 75 | linear ODE, exact discretization (matrix exponential) | x | x | | x | | quartzite, fluorite, sim | inline + `F64` reading | `regolith-profile`, `regolith-solve` | v0 |
| 76 | Gauss-Markov and Ornstein-Uhlenbeck latents, exact step | | | | x | | sim | `F64` reading | `regolith-solve` | v0 / v0.5 |
| 77 | fixed-step trapezoid on a network (RC thermal trace, circuit transient) | | | | x | x | fluorite, cuprite | X graded; `2n` rerun check | `regolith-network`, `feldspar-trace`, `feldspar-net` | v0 / v0.5 |
| 78 | nonlinear plant stepping `x_dot = f(x, u)` from `Dynamics@1` | | | | x | | sim (all plants) | `F64` reading | not stated in 10.3; proposed `regolith-solve` | gap, section 9 item 7 |
| 79 | method of characteristics (water hammer) | | | | | x | fluorite | X graded | `feldspar-trace` | v0 |
| 80 | RC `holds_for` bounds (series chains; junction nets need verified `expm`) | x | | | | | fluorite | inline | `regolith-profile` + fluorite | v0 / v0.5 |
| 81 | validated ODE integration (Taylor models: a proved tube around a trajectory) | x | | | | | any | not in the spec | -- | later, optional |
| 82 | differential-algebraic systems | | | | | | all | refused (`R26339 dynamics_algebraic_loop`) | -- | never inline |
| 83 | finite elements: linear static, modal, thermal stress | | | | | x | hematite | ext (CalculiX, Code_Aster); reaction balance + mesh convergence | `feldspar-fea` | v0; `fea_lite` v0.5 |
| 84 | computational fluid dynamics | | | | | x | fluorite | ext; residual check only | `feldspar-cfd` | later |

### 3.7 Discrete mathematics, search, logic, geometry, time

| # | Operation | P | C | D | S | X | Languages | Class | Home | Tier |
|---|---|---|---|---|---|---|---|---|---|---|
| 85 | finite searches with a total tie-break (baud, PLL, CAN timing, sampling time) | x | x | | | | quartzite, galena | inline | `regolith-profile` | v0 |
| 86 | response-time analysis (fixed point bounded by the deadline), ceilings, data age, stack bound, cycle-count intervals | x | | | | | quartzite | inline | `regolith-sched` | v0 |
| 87 | graph algorithms: topological order, cycle detection (K36), path queries (stacks, load and heat paths), reachability over the context graph | x | | | | | all | inline | product crates, `regolith-obligation` | v0 |
| 88 | case-space enumeration (corners, modes, life) and box inclusion (`refines`) | x | | | | | all | inline | `regolith-obligation`, products | v0 |
| 89 | clock tree rationals, `lcm` tick, serial-number ordering | x | x | x | x | | quartzite, galena, sim | inline + law | `regolith-time` | v0, exists |
| 90 | SAT, SMT, bounded model checking, k-induction, equivalence (`emit_equiv`) | | | | | x | galena | ext (SymbiYosys, eqy and their solvers) | process adapters | v0 (BMC), v0.5 |
| 91 | static timing, place and route | | | | | x | galena | ext or adapter, `attested` | adapters | v0 |
| 92 | linear, quadratic, semidefinite programming | | | | | x | quartzite (rows 44, 45), hematite (allocation) | X+chk (dual or KKT certificate) | no pack named; proposed `feldspar-opt` | v0.5, gap |
| 93 | nonlinear least squares (fits, identification) | | | | | x | all | X+chk (`narrows_ok`) | `feldspar-stats` | v0 |
| 94 | shrinking, delta debugging, bisection of fault time and magnitude | | | | x | | sim | deterministic search | `lithos-sim` | v0 |
| 95 | exact geometry: half-spaces, convex polyhedra, cylinders, cones, CSG; volume, mass, inertia, distance, containment | x | x | | | | hematite | inline | hematite crates over `regolith-num` | v0 |
| 96 | boundary-representation CAD: STEP read, face tables, mass properties | | | | | x | hematite | X graded; bracket check | `feldspar-cad`, `feldspar-mech` (OCCT, LGPL: open conflict) | v0 |
| 97 | board geometry extraction (track width, clearance) | | | | | x | cuprite | X / adapter | `pcb_extract` | v0.5 |
| 98 | hashing (`sha256`), canonical number text, semantic-hash normaliser | x | x | | | | all | inline | `regolith-hash` | v0, exists |
| 99 | device checksums and codes (CRC and similar) | | x (tables) | x | x | | quartzite, galena | law | quartzite std | nf |

Reading the table: of 99 rows, 65 have a proof side, 36 involve a producer or an external
engine, 28 a simulator, and 17 run on a device. Only the 17 device rows need the full four readings. That is where the
duplication risk the owner asks about is concentrated, and it is small enough to do properly.

## 4. What can be shared and what must differ

### 4.1 Shared (write once)

| Shared thing | How |
|---|---|
| the definition of a device-runnable operation | one law in a `std` package (section 6) |
| the algorithm skeleton of a kernel-only routine | one Rust function generic over the scalar trait (section 5) |
| shape, unit and structure checking | `regolith-structured` types; quartzite s14 types are views of them |
| constants | computed once exactly or as an enclosure; each consumer rounds once from that value, never from another consumer's rounded value |
| reference semantics | the exact reading is the reference of every other reading; there is no second specification |
| test vectors | one corpus per operation, generated from the exact reading, replayed against every reading |
| the containment harness | one generic test: fast reading inside sound reading (section 7) |
| request and result schemas | `lithos-protocol`; a producer and its checker share one record type |

### 4.2 Must differ (and why it is not duplication)

| Aspect | Proof reading | Device reading | Simulator or producer reading |
|---|---|---|---|
| number | exact rational, or dyadic interval | `f32`, fixed point | `f64` |
| rounding | none, or outward | nearest (floats), the written word (fixed) | nearest |
| operation order | pinned (part of the profile member) | the law's order, exactly; no reassociation, no FMA | pinned in sim; free inside a pack (within `repro_tol`) |
| pivoting | first non-zero pivot (exact needs no stability) | none or fixed (bounded time) | partial pivoting |
| iteration | fixed count, no early exit | fixed count (a time budget needs it) | adaptive allowed in packs only |
| elementary functions | correctly rounded enclosure pair | polynomial or table with a proved error bound | pure-Rust `f64` routine, identical on every host |
| failure | refusal or `unknown` | widened class, saturation, typed error | `status: failed` carry |
| storage | heap, arbitrary size | fixed shape, specialised, no heap | heap |
| algorithms only one side has | Kharitonov, Krawczyk, Sturm | SIMD kernels, table lookups | Newton, QR iteration, sparse orderings |

The rows of 4.2 are parameters of a reading, not separate programs. A reading is a scalar type
plus a small policy (rounding, pivot rule, iteration rule). Where an algorithm exists on one side
only (last row), there is nothing to share and nothing duplicated.

## 5. Kernel-only routines: one generic Rust definition

For operations that never run on a device (rows marked inline or checker, and the float cores
that simulators and packs both need).

A trait family in `regolith-num` (names are proposals):

```text
trait Ring      { zero, one, add, sub, mul, neg }            // by reference; Exact is not Copy
trait Field     : Ring { div -> Result }                     // division is partial
trait Ordered   { cmp3 -> Less | Greater | Equal | Unknown } // intervals compare three-valued
trait Elem      : Field { sqrt, exp, ln, sin, cos, pi }      // each returns the reading's best
trait Rounds    { after_op(&mut self, policy) }              // outward to w bits; no-op for Exact, F64
```

Instances: `Exact`, `Interval<Dyadic>` (with the precision carried in the policy), `Band`
(`regolith-uncertain`), `F64` and `F32` (newtypes that forbid FMA and platform `libm`), `Cplx<T>`
over any of them, and `Fix` (a bit-accurate fixed-point value with its format and mode, used by
const evaluation of device code).

`regolith-structured` then owns one `Mat<T>` and one `Poly<T>` and the generic algorithms: the
pinned-order product, triangular solves, LU with a pivot-rule parameter, Cholesky, LDL,
Householder QR, Gauss-Jordan, Faddeev-LeVerrier, Horner, polynomial product and division, the
Routh and Jury tables. `regolith-profile` keeps only what is *pinned*: the member's parameters
and loop order, expressed as a call of the generic routine at `Interval<Dyadic>`. `regolith-lti`
writes discretization and the certificates once over `T: Field` and gets the exact path, the
band path and (for simulators) the `F64` path from the same text.

Limits, stated honestly:

- Generic code does not make a float algorithm sound or an exact algorithm fast. Gaussian
  elimination on `Exact` suffers coefficient growth. The exact instance should use the
  fraction-free (Bareiss) variant, which keeps intermediate integers small; that is a second
  routine, kept because it is a different algorithm, and held equal to the generic one by test.
- Partial pivoting changes the operation order, so the `F64` result of a pivoted solve is not
  the rounding of the exact result. That is fine: the `F64` reading is checked by containment
  or by a residual, not by bit equality.
- `forbid(unsafe_code)` (U-D6) stays. No SIMD intrinsics in the kernel; the compiler's own
  vectorization of monomorphized loops is enough for simulators at these sizes.

## 6. Device-runnable operations: one law, four readings

### 6.1 The law

A law is a function in the shared const language (the language `packages/std.control` is already
written in, lithos 4.12) restricted so that all four readings exist:

- total: every loop bound is a compile-time shape or constant; no recursion; no allocation;
- pure, or with state passed explicitly (`&PidState`);
- generic over its element type through the quartzite type parameters (`T` in `mat<R, C, T>`);
- every narrowing carries its rounding and range words (s08), so the law text fixes each rounding.

Laws live in `packages/std.math`, `std.linalg`, `std.dsp`, `std.control` (MIT source). The
typed IR of a law (regolith `tir`) is the single artifact the readings consume.

### 6.2 The four readings

| Reading | Evaluator | Scalar | Used for |
|---|---|---|---|
| R1 proof | abstract evaluation of the law's IR in the kernel | `Exact`, `Band`, `Interval` | obligations: ranges, overflow, `.ferr`, stability of the stored coefficients |
| R2 precompute | the same evaluator on constant inputs, then one rounding into the target type | `Exact` then `Fix` or float | folded constants, tables, discretized matrices, twiddle factors |
| R3 device | `quartzite-mid` specialises, `quartzite-emit` writes C; galena lowers the plant law to RTL | `f32`, `fixed<..>` | the firmware and the fabric |
| R4 simulation | the same C for the host (`host` backend, 10.3); for plants, the kernel `F64` reading | host float, `Fix`, `F64` | `sim` and `twin(model)` runs |

R1 and R2 are one evaluator. R3 and R4 are one lowering with two targets. So a law has two
implementations of its *semantics* (the kernel evaluator and the C emitter), both generic over
all laws. Adding a law adds no evaluator code. That is the minimum: an interpreter and a
compiler for one language.

### 6.3 Why a proof about the mathematics holds for the machine code

Five links. Each is already in the spec in some form; the note only lines them up.

| Link | From | To | Mechanism | Residual trust |
|---|---|---|---|---|
| L1 | the claim (stable, in range, within margin) | the law over real numbers with the *stored* constants | certificates of 34.4 run on the coefficient values the device will hold (the rounded value is an exact dyadic, so it is used exactly, merged with its tolerance band) | the certificate code (kernel, corpus-tested) |
| L2 | the law over reals | the law over device numbers | R1 treats each device rounding as a fresh source bounded by `ulp/2` or by the fixed-point step (4.2); range analysis proves no overflow or names the saturation | the float format model, `fp_env` |
| L3 | the law's IR | the emitted C | the emitter keeps the law's operation order; the `LoweringManifest@1` records `fp_env { contract: off, ftz: off, rounding: nearest_even }` and an operation-sequence digest | the emitter |
| L4 | the C | the machine code | the pinned `cc` binary and flags (s29); no fast-math | the C compiler and the CPU |
| L5 | all of the above | observed behaviour | `b2b bitexact` (fixed point) and `b2b within(..)` (floats) between the host image and the target (K19); the containment harness | finite test coverage |

L2 has one hard case, a **recurrent state** (a value fed back into itself, as in a filter or an
integrator): a per-step bound does not bound the trajectory, and K9 leaves that A6 term open
unless the author writes a band and a `twin` run supports it. For a *linear* stable recurrence
the bound is derivable: the accumulated error is at most the per-step error times the L1 norm of
the impulse response from each rounding point to the state (the same quantity 34.3 already
computes for overflow), or `e / (1 - rho)` in the Lyapunov `P` norm. Section 9 item 5 proposes
letting the kernel derive that band. Nonlinear recurrences (a saturating integrator) keep the
K9 rule.

### 6.4 Performance lives in the type system (N14-L344)

What the quartzite compiler specialises on, all known at compile time:

| Type fact | Specialisation |
|---|---|
| shape `N`, `R`, `C` | full unrolling below a profile threshold; fixed-trip loops above |
| structure (`diag`, `sym`, `spd`, `tri`; proposed `banded<N, k>`) | skip structural zeros; packed storage; Cholesky instead of LU |
| constant matrices and gains | drop zero terms, fold `+-1`, turn powers of two into shifts, share common subexpressions |
| representation (`q15`, `f32`, hard or soft float) | accumulator width from the interval of the dot product; one narrowing per assignment |
| target profile (multiplier, DSP extension, FPU) | instruction selection is the C compiler's; the emitter writes the idiom it recognises |
| everything constant | evaluated by R2 at build time; the device holds only the result |

The kernel side keeps the plain triple loop (unoptimised, exact). The two are the same law.
A report line per law instance (`qz explain kernel <name>`: operations, cycles from the cost
intervals, the specialisations taken) makes the result reviewable. Numeric targets are an owner
question (section 11).

### 6.5 Simulators (N14-L344, second half)

| Simulator path | Fast because |
|---|---|
| quartzite `host` backend | it runs the device law compiled natively; no interpretation of control code |
| plants and worlds in `lithos-sim` | linear parts are stepped by an exact discretization computed once per run; nonlinear parts by a fixed-step `F64` reading of the `Dynamics@1` expression compiled to a flat register program |
| galena `twin(model)` and the v0.5 IR backend | two-state, levelized evaluation of the IR; `Fix` arithmetic on machine words |
| cuprite inline solve | fraction-free elimination, one symbolic factorization reused over every case point, results cached by request hash |
| fluorite and hematite solves | small interval solves; case points evaluated in parallel with a fixed merge order |

Determinism rule for every `F64` reading: pure Rust, no FMA, no platform `libm`, fixed operation
order, parallelism only across runs or case points. Then a result is bit-identical on every
host, and the existing gates (double run, backend disagreement) keep working.

## 7. One harness checks a fast reading against a sound one

For every operation with more than one reading, one generic test (proposed as a dev-only module
of `regolith-structured`, or a `lithos-conformance` helper):

1. Inputs: the operation's corpus vectors, every vertex of the declared input box, and a pinned
   Philox sample of the interior (the scheme 4.4 already defines for bands).
2. Sound side: R1 at `Interval<Dyadic>` or `Exact`.
3. Fast side: the `F64` instance, the host-compiled law, or a producer's answer.
4. Pass: the fast value lies inside the sound enclosure widened by the law's own declared error
   bound (`.ferr`, or the pack's `repro_tol`). For fixed point the two must be bit-equal, since
   `Fix` in R1 is the device arithmetic.

This is the `containment` metric of lithos 11.12 turned inward. It is the only cross-check
needed between readings, and it is written once.

For producers the check is not sampling but proof, by one of three checker classes:

| Class | The checker does | Posture reached | Examples |
|---|---|---|---|
| certificate | re-derives the claim from the answer in exact or interval arithmetic | `proved` | Riccati residual, outward Cholesky, Krawczyk box, exact section product, dual certificate of a linear program, a SAT proof trace or a model |
| consistency | checks a necessary condition only | `model_derived`, graded `estimated` | reaction balance, mass and energy residual, the `2n` grid rerun, bracket containment |
| none | records tool, version, hashes | `attested(..)` | vendor timing, external reports |

## 8. Options considered

| Option | What it is | For | Against |
|---|---|---|---|
| A. per-consumer code | exact code in regolith, float code in each pack, hand-written quartzite std, a separate simulator model | no upfront design | four copies of each device operation; agreement only by corpus; already drifting (section 2) |
| B. third-party libraries per layer | `faer` or `nalgebra` on the host, CMSIS-DSP on the device | fastest start; tuned kernels | no sound reading, so nothing links proof to code; SIMD dispatch breaks bit identity; Apache-2.0 code in user firmware (owner question 1); the type system would wrap an opaque library instead of specialising (against N14-L344) |
| C. generic Rust only | section 5 for everything; device code from templates | shares proof, precompute and simulation | the device copy is still separate, and it is the copy that ships |
| D. law plus generic kernel (recommended) | sections 5, 6, 7 | one definition per operation; the proof reading models the device reading; no dependency in shipped firmware | needs the const evaluator to cover fixed point and floats bit-accurately; needs a disciplined emitter (order-preserving) |
| E. mechanised proof | a proof assistant model of floats and a verified compiler | strongest link L3 and L4 | cost out of proportion; the tools found are LGPL or not free for commercial use (section 12); not buildable by this project now |

Recommendation: **D**. It reuses what the spec already decided (4.2 rounding as a source, 4.12
the control package, K19 the manifest, 4.7 U+T, 10.5 producers) and removes the one duplication
the spec still has: 4.12 says the package is a specification and quartzite std is a separate
implementation "held against" it by corpus. Under D the package *is* the implementation.

Option B stays available in two fenced places: inside a feldspar pack (out of process, graded,
`repro_tol`), and as a test-only parity oracle (11.12).

## 9. Crate and module layout (consistent with ch14), and what would have to change

### 9.1 Layout

| Layer | Crate | Holds (math only) | Change |
|---|---|---|---|
| L0 | `regolith-num` | `Exact`, `Dyadic`, `Interval`, the scalar traits, `F64`, `F32`, `Fix`, `Cplx<T>` | add traits and instances |
| L1 | `regolith-elem` | correctly rounded elementary enclosures, quantiles, v1 constants | create (14.2 already lists it); move `regolith-uncertain/src/elem.rs` here and make it conform |
| L2 | `regolith-uncertain` | `Band` as a scalar instance | implement the traits |
| L3 | `regolith-structured` | `Mat<T>`, `Poly<T>`, structure lattice, generic dense algorithms, Lie groups | move `regolith-profile/src/mat.rs` here |
| L4 | `regolith-profile` | pinned members as calls of generic routines; `fp_env` | delete private `iv.rs`; keep constants |
| L4 | `regolith-sym` | expressions, calculus, the flat register program of an expression | add the `F64` evaluator |
| L4 | `regolith-tir` | the law IR and the R1/R2 evaluator | add the law subset and evaluator |
| L5 | `regolith-lti` | `Tf`, `Ss`, discretization, certificates, DFT, filter analyses | implement over `T: Field` |
| L6 | `regolith-network`, `regolith-checkers` | MNA, PWL, trapezoid; the checker classes of section 7 | as specified |
| L6 | `regolith-solve` (new) | deterministic `F64` cores shared by the simulator and the packs: `expm`, dense solve, fixed-step integrators, Newton skeleton, exact-discretization stepper | new crate, new contract `IC-SOLVE` |
| product | `quartzite-mid`, `quartzite-emit` | specialisation passes; order-preserving C emission; manifest | as specified, plus the report line |
| packages | `std.math`, `std.linalg`, `std.dsp`, `std.control` | the laws | `std.control` exists in 4.12; the others are named in the spec but not specified |
| sim | `lithos-sim` | event kernel; steps plants through `regolith-lti`, `regolith-network`, `regolith-solve` | fence edge |
| packs | `feldspar-*` | float solvers over `regolith-solve` and `regolith-structured` | proposed `feldspar-opt` |

Why `regolith-solve` is in regolith and not feldspar: the simulator may not link a pack (rule
R-e, 14.2) and the packs may link regolith. Code both need has only one legal home.

### 9.2 Proposed spec and model changes (none applied)

1. **Lithos 4.2, "The kernel does not compute in floats."** Narrow to: no kernel *value*
   (anything that reaches a proof, a const, a hash or a carry written by a compiler) is computed
   in floats. Admit `F64` readings in kernel crates for simulators and packs, in modules a lint
   keeps out of every proof path. Without this, row 26 and section 6.5 have no home.
2. **Lithos 14.1, 14.2.** Add `regolith-solve` (L6) and `IC-SOLVE`; add `regolith-structured`,
   `regolith-sym`, `regolith-profile` and `regolith-solve` to the `sim` group's dependencies
   (today it lists none of them, so it cannot evaluate a `Dynamics@1` expression).
3. **Lithos 4.7, elementary members.** `tan`, `atan`, `atan2` and a non-integer power are stated
   as not inline, yet `.tustin(prewarp: f)` needs `tan`, `.phase_at` and the margin views need
   `atan2`, and hematite 7.4 `transverse` needs `x^1.6`, all v0. Either add the members
   (`tan = sin / cos`, `x^y = exp(y * ln x)`, `atan` by the same ladder) with a profile bump, or
   state how v0 evaluates those three. This sweep did not find the answer.
4. **Lithos 4.12 and CANON K28.** State that `packages/std.control` (and the other `std`
   packages) is the single source that quartzite lowers, not a specification beside a second
   implementation; the conformance corpus then tests the lowering, not agreement of two texts.
5. **CANON K9, K19.** Allow a derived A6 band for a linear stable recurrent state (the bound of
   6.3), graded `proved(bound)`; keep the authored-band rule for nonlinear recurrences.
6. **Quartzite s14.** Add a `banded<N, k, T>` structure and state that constant structure
   (zeros, units, powers of two) is specialised; add the `qz explain kernel` report line; set
   numeric targets once the owner gives them.
7. **Lithos 10.3.** State how the simulator steps a nonlinear `Dynamics@1` (method, step, what
   the result's `time_granularity` and "not modelled" lines say about integration error). Today
   10.3 says the simulator "links no solver" and names exact discretization for linear-Gaussian
   latents only.
8. **Lithos 10.5.** Add the kernel contract of section 10 as the admission rule for a pack or a
   profile member; name the pack that owns linear, quadratic and semidefinite programs (rows 44,
   45, 92; proposed `feldspar-opt`).
9. **Quartzite s09, `fp_env.libm`.** Make first-party `std.math` laws with kernel-proved error
   bounds the default source of device elementary functions; a target `libm` becomes an opt-in
   with stated bounds.
10. **Spec inventory.** `std.math`, `std.linalg` and `std.dsp` are named but have no
    specification section like 4.12; each needs one (types, laws in order, numeric rules).
11. **Grimble (`design/`).** `model.grmb` is generated from the 14.2 fence, so item 2 changes it
    by regeneration. Add: bound items for `IC-STRUCT`, `IC-LTI`, `IC-NUM` traits and `IC-SOLVE`;
    a requirement per invariant of section 10.2 (single definition, containment, determinism,
    licence); use cases "add a law", "add a profile member", "add a producer" in
    `usecases/lithos.grmb`; a `noflow` claim from any `F64` module to `regolith-obligation`.

## 10. Strategy: adding any new math kernel or solver

### 10.1 Placement (four questions, in order)

1. **Does it run on the device (or on fabric)?** Then it is a *law* in a `std` package. Go to 3
   for its proof side.
2. **Does its specification fix one exact output with a bounded step count (U+T)?** Then it is
   an *inline routine*: generic Rust in the lowest kernel crate that has its types; if it must
   round, it becomes a *pinned profile member* (a profile bump).
3. **Otherwise it is a producer.** Does a cheap exact or interval check of its answer exist?
   Then *producer plus certificate checker* (`proved`). If only a necessary condition exists,
   *producer plus consistency check* (`model_derived`). If it is a closed external tool, an
   *adapter* (`attested`).
4. **Do the simulator and a pack both need its float core?** Put that core in `regolith-solve`.

Two languages needing one semantics always means regolith (10.5 placement test). A product
crate keeps only closed forms specific to its domain (row 66).

### 10.2 The contract every kernel meets

| Clause | Law (device) | Inline routine or profile member | Producer |
|---|---|---|---|
| interface | a const-language signature with units, shapes, ranges; state explicit | a Rust function over the scalar traits; an `IC-*` item | `Producer{request, checker, max_posture, repro_tol, predicts}`; canonical JSON request |
| totality | static loop bounds; cost interval per instance; no heap | step count bounded before evaluation; fuel where input-sized | time limit; failure is a `status: failed` carry |
| determinism | operation order is the text; no FMA; rounding words written | byte-identical on both gated hosts; loop order pinned | double run identical, or within declared `repro_tol` |
| error bound | every rounding is a source; `.ferr` or the fixed-point bound is derivable by R1; domain obligations on partial functions | exact, or an outward enclosure marked `conservative` | stated by its checker class (section 7); never self-declared |
| check | containment against R1; `b2b` host against target | golden vectors on two hosts; parity oracle | certificate, consistency, or attestation |
| failure mode | typed (`!NotSPD`, widened class, saturation) | refusal or `unknown`, with a registered code | typed diagnostics; `P00101 producer_input_unsupported` outside its envelope |
| licence | MIT source, no dependency at all | MIT; dependencies only from the 14.7.3 allow-list | MIT binary; anything less permissive only as a separate test-only oracle; an external engine only across a process boundary and never required for a shipped function (N14-L345) |
| versioning | package version in the manifest digest | profile version in every `request_hash` | exact version and `engine_hash` in the carry |

### 10.3 Obligations when adding one

Tests (written before the code, per the repo order):

- vectors: inputs and exact outputs under `conformance/` (for a profile member, under
  `conformance/profile/`, run on both hosts by the bit-identity gate);
- containment: registered in the harness of section 7 against its sound reading;
- property tests of its algebraic laws (for example `solve(A, A * x)` encloses `x`);
- a parity case against a pinned external oracle where one exists (11.12), test-only;
- for a law: one `b2b` case per target family, and a cost-interval check;
- for a producer: the double-run test, an out-of-envelope refusal case, and a mutated-answer
  case its checker must refute;
- for every refusal: a registered diagnostic code with a card.

Spec rows: a DECISIONS row; the 4.7 member row or the 10.5 pack row or the `std` package
section; codes in CODES.md; a CANON row only if a second product reads the result.

Grimble: the crate's node if new (regenerate `model.grmb` after the fence edit); the bound
`IC-*` contract item; a requirement in `requirements.grmb` naming the invariant; a use case
entry; for a producer, the capability grant in `caps/`.

### 10.4 Worked example A: adding `atan2` (a device law with a proved bound)

Need: field-oriented control computes an angle from two currents every 50 us; `.phase_at`
needs the same function at compile time. Today 4.7 lists `atan` as not inline.

1. **Placement.** Runs on the device: a law. Its proof side is an elementary enclosure, which
   passes U+T (the correctly rounded pair is unique; the precision ladder bounds the steps): a
   profile member.
2. **Kernel member** (`regolith-elem`). `atan(x)` of an exact `x` by argument reduction and a
   series on the 4.7 ladder; `atan2(y, x)` by quadrant from exact sign tests, with exact points
   on the axes. Vectors in `conformance/profile/`, both hosts. Profile bump (4.7 rule). The
   affine form for `Band` arguments is the min-range form already used for `ln`.
3. **Law** (`std.math.atan2<T>(y: T, x: T) -> rad<T>`). Octant reduction to `t` in `0..=1`
   (exact operations: compare, swap, negate, one division), then an odd polynomial in `t` of
   stated degree with authored constant coefficients, then the octant offset. For `rot2<u16>`
   output a fixed-point variant with a table. Domain obligation: `y` and `x` not both zero
   (s09 already states it).
4. **Proof of the bound** (R1). Approximation error: the kernel encloses `p(t) - atan(t)` over
   `0..=1` by splitting into sub-intervals and evaluating both sides with the enclosure of step
   2 (a finite, fixed split count: U+T). Rounding error: the affine engine adds one source per
   operation of the law. The sum is the law's `.ferr`, printed as an `ulp` bound and exported in
   the manifest in place of a `libm` entry. Coefficients that fail the declared bound are a
   compile error in the package, not in user code.
5. **Device** (R3). `quartzite-mid` inlines the law; a constant argument folds through R2 to one
   literal; `quartzite-emit` writes straight-line C in the law's order.
6. **Simulation** (R4). The host image runs the same C. A plant model that needs `atan2` in
   `F64` uses the `F64` instance of `Elem`, pure Rust.
7. **Tests.** Vectors (step 2); containment of the `f32` and `q15` law results in the enclosure
   over the octant boundaries, the axes, and a Philox sample; parity against a pinned
   arbitrary-precision oracle, test-only; `b2b` on one Cortex-M and one AVR target; a refusal
   card for the both-zero domain.
8. **Rows.** DECISIONS row; 4.7 member row and constants; `std.math` section entry; no new
   crate, so no fence edit; grimble requirement "`std.math.atan2` error bound is proved by the
   kernel" and the `IC-PROFILE` item.
9. **Licence.** No dependency. The oracle lives outside the root workspace.

Cost: one kernel routine, one law, zero new evaluator or emitter code. That is the point of the
design.

### 10.5 Worked example B: adding a linear-program solver (a producer with a certificate)

Need: polyhedral invariant sets (34.4 item 8, later) and allocation (hematite, v0.5).

1. **Placement.** Not on the device; fails U+T (iterative, tie-dependent): a producer.
2. **Checker first** (`regolith-checkers`). Given a primal point `x` and dual multipliers `y`
   from the carry, check in exact rationals: `A x <= b`, `y >= 0`, `A^T y = c`. Then
   `c^T x` and `b^T y` bracket the optimum, with no trust in the solver. Infeasibility is
   proved by a Farkas vector checked the same way. Class: certificate, so `max_posture` is
   `proved` for a bound read from the bracket.
3. **Pack** (`feldspar-opt`, MIT binary). Request: exact `A`, `b`, `c` as rational strings.
   Float simplex or interior point over `regolith-solve`; the answer is rounded to rationals
   and written with its dual. `repro_tol` declared; double-run test.
4. **Use.** `const s = derived std.opt.lp(..)`; the compiler reads the locked carry and runs the
   checker on every build. A stale or edited carry is refuted, never trusted.
5. **Tests.** Checker vectors including a wrong dual it must refute; an unbounded and an
   infeasible case; an out-of-envelope refusal; parity against a pinned oracle, test-only.
6. **Rows.** DECISIONS; 10.5 pack row; 14.1 producer id; 14.2 crate record; codes; grimble node,
   flows, capability grant, requirement "an LP result is used only through its certificate".
7. **Licence.** A pure-Rust MIT or allow-listed solver may be linked by the pack; an LGPL or GPL
   solver may only be a parity oracle.

## 11. Flow: s domain and z domain, from source to device and to obligations

```text
source          const h_s = tf<s>(num: [..], den: [..]);        coefficients: exact or Band, with units
   |
kernel (R1)     tf -> ss (canonical form)                       regolith-lti over Mat<Band>
   |
discretize      h_s.to(z, .tustin(prewarp: f), ts)              exact rational map; tan(..) enclosure for prewarp
                h_s.to(z, .zoh, ts)                             Van Loan expm, pinned member, interval result
   |
realize         realization(.sos) sections([..])                exact product compared with H (Q26416 filter_sections_mismatch)
   |
store (R2)      each coefficient rounded ONCE into q15 or f32   the stored value is an exact dyadic, kept for the proof
   |
obligations     stability on the stored values (34.4)           Q26004 filter_quantized_unstable
(R1)            overflow: L1 norm of each internal node         Q26009 filter_overflow, Q26010 filter_accumulator_width
                limit cycle, roundoff noise, .ferr, A6 band     Q26008 filter_deadband_above_tolerance
                margins with delay from the budget and RTA      certificate 7
   |
device (R3)     std.dsp sos step law, specialised:              straight-line C, order preserved, LoweringManifest@1
                coefficients as literals, shifts for 2^k
   |
simulate (R4)   same C on the host; plant = discrete_plant view Trace@1, TestResult@2
   |
close           b2b bitexact (fixed) or within(a6) (float)      K19; retires the A6 term at `twin`
```

Controllers follow the same path with `std.control.pid` as the law and `ts` from the run line.
Gains: authored constants in v0, checked by `closed_loop_cert`; from v0.5 a `feldspar-lti`
carry checked by the Riccati residual. Plants: `Dynamics@1` to `linearize` (residual proved)
to `Plant@1` to `discrete_plant`, read by galena (`lower plant`, the same mat-vec law in
fixed point on fabric) and by the simulator. One discretization routine serves the filter, the
controller, the galena view and the simulator stepper, at `Band`, `Interval` and `F64`.

## 12. Prior art worth copying

Licence column: `v` verified on 2026-12-12 from the repository licence file or the crates.io
record; `u` not verified (from memory, check before any use). Ideas may be copied from any of
them; code only from the allow-list of 14.7.3, and nothing into emitted firmware.

| Work | Idea to copy | Licence | |
|---|---|---|---|
| FPTaylor | rounding error as symbolic Taylor terms with a rigorous remainder (our L2) | MIT | v |
| Daisy | sound fixed-point and float error analysis for embedded kernels, mixed precision | Apache-2.0 | v |
| Herbie | rewriting an expression to reduce float error (a possible later `feldspar-sym` job) | MIT text (no SPDX id on the repo) | v |
| Gappa, Sollya | proving error bounds of elementary-function implementations; coefficient generation | CeCILL family | u |
| CORE-MATH | correctly rounded elementary functions with proofs of the worst cases | MIT | u |
| VCFloat, Flocq | a float functional model related to a real-number model (our L1 and L2 as theorems) | LGPL-3.0 (VCFloat v), Flocq u | idea only |
| CompCert | a verified compiler closing L4 | not free for commercial use | u, idea only |
| INTLAB, Rump's method | float solve followed by an interval residual check (our producer certificate) | proprietary | u, idea only |
| inari | interval arithmetic in Rust on `f64` with directed rounding | MIT | v |
| Arb / FLINT | ball arithmetic; elementary functions at arbitrary precision; a parity oracle | LGPL-3.0 | v, test-only |
| astro-float, dashu | pure-Rust arbitrary precision; cross-checks for `regolith-num` | MIT; MIT OR Apache-2.0 | v |
| rug (MPFR) | parity oracle for enclosures | LGPL-3.0+ | v, test-only |
| faer | fast dense and sparse factorizations in pure Rust | MIT | v (pack use only; SIMD dispatch is not bit-stable) |
| nalgebra | const-generic fixed-shape matrices: the shape-in-the-type model of s14 | Apache-2.0 on the repo, BSD-3-Clause on crates.io | v, records disagree |
| CMSIS-DSP | fixed-point kernel conventions (`postShift`, accumulator widths), biquad cascades | Apache-2.0 | v, reference and oracle only |
| idsp | embedded biquads, PLLs, trigonometry in fixed point | MIT OR Apache-2.0 | v |
| microfft, rustfft | embedded and host FFT structure | MIT | v |
| `fixed` crate | fixed-point types with the format in the type | MIT / Apache-2.0 | v |
| `libm` crate | pure-Rust `f64` elementary functions, the same on every host (our `F64` reading) | MIT OR Apache-2.0 | v |
| SciPy `signal`, python-control | reference behaviour of `c2d`, `tf2sos`, margins; parity oracles; s5 research lists their traps | BSD-3-Clause | v |
| ControlSystems.jl | one generic implementation over number types (our section 5) | MIT | v |
| SLICOT | Riccati and Lyapunov solver algorithms | BSD-3-Clause | v |
| Slycot | the Python wrapper of SLICOT | GPL-2.0 | u |
| Halide | algorithm separated from schedule: one definition, many lowerings | MIT | header seen only |
| Faust | one signal-processing definition compiled to many targets, with interval range inference | LGPL per file header (compiler) | v, idea only |
| acados | generated, allocation-free solver code for embedded control | BSD-2-Clause | v |
| CasADi | expression graph plus automatic differentiation plus C generation | LGPL-3.0 | v, idea only |
| SUNDIALS, diffsol | ODE and DAE integrator structure for packs | BSD-3-Clause; MIT | v |
| KLU (SuiteSparse) | sparse LU ordering for circuit matrices | LGPL-2.1+ | v, idea only |
| egg | equality saturation with explicit limits (s1 research: results depend on budget) | MIT | v |
| Cranelift | a just-in-time compiler for a later simulator backend | Apache-2.0 WITH LLVM-exception | v (needs `unsafe` to run its output) |
| Clarabel.rs | pure-Rust conic solver for the proposed `feldspar-opt` | Apache-2.0 | v |
| SymPy | parity oracle for the derivative rules (already named in 4.9) | BSD-3-Clause | header seen only |
| Simulink Fixed-Point, Embedded Coder | the workflow being replaced: range propagation, generated controllers | proprietary | u, idea only |
| JAX, Futhark | one program interpreted or compiled, with rejection of what cannot be compiled (s1 research) | Apache-2.0; ISC | u |

## 13. Phased plan

| Phase | Work | Exit test | Spec change needed first |
|---|---|---|---|
| 0 consolidate | scalar traits in `regolith-num`; one `Interval`; `Mat<T>` and `Poly<T>` in `regolith-structured`; create `regolith-elem` with conforming enclosures; `regolith-profile` calls the generic routines | profile vectors unchanged byte for byte; no private interval or matrix type left | none (14.2 already says so) |
| 1 harness | the containment harness; `F64` and `Fix` instances; register `expm`, solve, bisection | harness green on both hosts | item 1 (floats in kernel crates) |
| 2 laws | the law subset in `regolith-tir`; the R1/R2 evaluator with rounding sources; `std.control` laws and the `df1 df2t sos` step laws as source | 4.12 corpus passes through the evaluator; `.ferr` matches hand-derived bounds on the cards | items 4, 10 |
| 3 lowering | `quartzite-mid` specialisation; order-preserving C emission; manifest digest; host image | `b2b bitexact` host against one target for `q15` `pid` and one biquad | none |
| 4 LTI | `regolith-lti` generic: discretization, certificates 1-4, 6, 7, 9, filter analyses, radix-2 DFT | section 11 flow runs end to end on the 34.5 controller (v0 form) | item 3 (`tan`, `atan2`) |
| 5 simulation | `regolith-solve`; plant stepping in `lithos-sim`; first speed measurements | a closed-loop `sim` test; a benchmark number per path of 6.5 | items 2, 7; owner targets |
| 6 producers | `feldspar-lti`, `feldspar-linalg`, `feldspar-net` cores over `regolith-solve`; certificate checkers; proposed `feldspar-opt` | each pack refuted by a mutated answer | item 8; the feldspar question (N14-L343) |
| 7 device math | `std.math` laws with proved bounds; `std.linalg` factorizations; run-time FFT | worked example A complete | items 3, 9 |
| 8 later | galena `lower plant` on the same law; derived A6 bands; `banded`; a JIT backend; validated ODE | per item | items 5, 6 |

Phases 0 to 3 carry no new mathematics. They fix where code lives before volume arrives.

## 14. Open questions for the owner

1. **Licence of code inside user firmware.** Laws are MIT source compiled into the user's
   binary, which makes the MIT notice a condition on every device shipped. Do you want the
   `std` packages and emitted code under a no-notice licence (MIT-0 or 0BSD) or an explicit
   exception? Related: does "less permissive" in N14-L345 exclude Apache-2.0 (it is on the
   14.7.3 allow-list, but it adds notice and patent terms)? That decides CMSIS-DSP as an opt-in
   backend, `nalgebra`, Clarabel and Cranelift.
2. **Numeric targets** (left open by N14-L344). Proposed form: device kernels within a stated
   factor of CMSIS-DSP on one named Cortex-M4F and one AVR; simulators as simulated seconds per
   wall second on a named closed-loop example. Which numbers?
3. **Floats inside kernel crates.** May regolith hold `F64` readings that never reach a proof
   (section 9 item 1, the new `regolith-solve`)? The alternative is a second copy of each float
   core in `lithos-sim` and in the packs.
4. **Device elementary functions.** First-party `std.math` with kernel-proved bounds as the
   default (recommended), or the target's `libm` with vendor-stated bounds?
5. **Recurrent numerics.** Accept a kernel-derived A6 band for linear stable recurrences as
   `proved(bound)` (section 9 item 5), or keep authored band plus `twin` for all?
6. **The feldspar packs.** N14-L343 left open whether the cut covers them. This design needs an
   out-of-process home for float solvers; if the packs are cut, where do rows marked X go?
7. **Missing elementary members.** Add `tan`, `atan2` and non-integer power to profile v1 now
   (before vectors freeze), or defer the three v0 features that need them?
8. **Simulator speed versus `forbid(unsafe_code)`.** A JIT needs `unsafe` to run its output. Is
   the register-program interpreter plus the native host image enough, or is a decision row for
   a fenced JIT crate acceptable later?
9. **Host C compiler.** The `host` backend and every device build need a C compiler (GCC is
   GPL with a runtime exception). Is an external, pinned compiler process acceptable under
   N14-L345 item 4, as Verilator is being questioned?
10. **Optimization pack.** Agree to a `feldspar-opt` pack for linear, quadratic and semidefinite
    programs, or fold them into `feldspar-lti`?

## 15. Not verified

- The gate scripts of the handoff (`_work/`) were not run; nothing here claims a gate passed.
- No code was written or measured; every performance statement is a design expectation.
- Licences marked `u` or "header seen only" in section 12.
- Rows marked `nf` in section 3, and the galena, cuprite and hematite sections listed as not
  read in full at the top.
- Whether `regolith-tir` as specified (IC-TIR) can carry the law subset without a contract
  change was judged from its one-line description only.
