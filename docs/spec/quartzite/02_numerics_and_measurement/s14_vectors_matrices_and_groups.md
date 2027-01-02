# 14. Vectors, matrices and groups

Status: current

## 14.0 Arrays

Since 1.0: [5. Enums, layouts and arrays](../1.0/05_enums_layouts_arrays.md) goes before this text.

`[N]T` is the fixed-length array (`[64]u8`, `[4]Output`, `[N](u29, u29)`). It is plain-bit iff `T` is; a literal is `[a, b, c]`; `a.len` is `int<N..=N>`; `a[i]` needs `i` proven in `0..N` (3.1), else `Q45302 index_may_be_out_of_range`; a constant index is proved or refused at once and selects the element with no run-time check (decision N14-Q300); `for x in a` and `for (i, x) in a.enumerate()` are the proven iteration forms; `a[lo..hi]` is a slice. An array of linear handles is linear element-wise. `vec<T, N>` (14.1) is the algebraic type; `[N]T` is storage.

## 14.1 Types

Since 1.0: [21b. The library: angles and rotations](../1.0/21b_library.md) goes before this text.

Four families of fixed-shape aggregates. Shapes are compile-time; nothing is heap-allocated; an aggregate is plain-bit iff its element type is.

**Dense.** `vec<T, N>` (column), `rowvec<T, N>`, `mat<T, R, C>`. `T` is any scalar: interval ints, `fixed`, floats, quantities. Row-major, contiguous. `A.T`, `A[i, :]`, `A[:, j]`, `A[0..3, 0..3]` are views; a view is immutable unless taken `&mut` (exclusive).

The element type comes first, then the sizes, rows before columns; labelled arguments (`units:`, `lower:`, `upper:`) follow. A size where the element type goes (`vec<3, f32>`) is `Q25715 element_type_not_first`: the reader does not guess which was meant.

**Structured.** `diag<T, N>`, `sym<T, N>`, `spd<T, N>`, `tri_lo<T, N>`, `tri_up<T, N>`, `orth<T, N>`. Structure narrows storage (`diag` N, `sym` N(N+1)/2) and carries closure rules:

| Op | Result |
| --- | --- |
| `sym + sym`, `sym * scalar` | `sym` |
| `spd + spd`, `spd * positive scalar` (positivity by interval) | `spd` |
| `A.T * A` | `sym`; `spd` only via `try (A.T * A).to_spd()` (full column rank is a value property) |
| `A.T * A + eps * I` with `eps` provably `> 0` | `spd` |
| `L * L.T` with `L: chol<T, N>` | `spd` |
| `A * S * A.T` with `S: sym` or `spd` (a congruence) | `sym`; `spd` only via `try (..).to_spd()` unless `A` is square and `orth` |
| `diag * diag` | `diag` |
| `orth * orth` | `orth` up to `.ferr` |
| else | `mat` |

Going up the lattice is never implicit. `A.sym()` averages `A` and `A.T` and is a **structure word** (names the information thrown away). `try A.to_spd()` is a value check (`! NotSPD`). Storing a `mat` into a `var P: spd<T, N>` without a word is `Q25708 matrix_structure_word_missing`.

**Factorizations.** `chol<T, N>`, `ldl<T, N>`, `lu<T, N>`, `qr<T, R, C>`. From `try A.cholesky()` (a `!NotSPD`), `try A.lu()` (a `!Singular`), `A.qr()`. The only way to divide by a matrix: `F.solve(b)`, `F.solve_mat(B)`, `B.solve_right(F)`, `F.det()`, `F.inverse()` (exists, is a cost under `budget`, and is the only spelling of an inverse). No `A.inverse()` on a `mat`.

**Groups and tangents** (14.3). **LTI systems** (`tf`, `ss`) are section 34; they are kernel value types like these.

## 14.2 Operations and typing

Since 1.0: [21b. The library: angles and rotations](../1.0/21b_library.md) goes before this text.

- `+ -` same shape, element-wise with scalar rules. `*` is the matrix product with shape check (`R25705 array_length_differs: shape (3,4) * (3,1)`). `.*` and `./` element-wise. Scalar `*`, `dot`, `cross` (`vec3`), `outer`, `norm`, `norm_sq`, `trace`. **No broadcasting**: `vec3 + scalar` is `Q25706 shape_broadcast`.
- Element typing composes: a `q15` dot product of length `N` is exact in a wide fixed; an `f32` product carries `.ferr` per element; an interval-int product has the interval of the sum. Narrowing the aggregate takes the scalar words once: `(A * x).to(vec<q15, 3>, .round, .sat)`.
- Indexing needs proven-in-range indices. Literals `[1, 2, 3]`, `[[1, 2], [3, 4]]`, `mat<f32,3,3>.identity()`, `mat<f32,3,4>.zero()`, `diag([a, b, c])`.
- **Units** follow Hart: element unit `rows[i] / cols[j]`. `mat<f32, 2, 2, rows: [m, m/s], cols: [m, m/s]>`; `vec<f32, 2, units: [m, m/s]>`; `A * x` typechecks iff `cols(A) == units(x)`. Uniform matrices `units: m`. Declare on public signatures, infer on locals. Entries may be named (section 40.1, in that section's release), `units: [theta: rad, omega: rad/s]`, and the type operator `d_dt(T)` divides each entry's unit by `s`. A covariance of `x` is `spd` with `rows: units(x), cols: units(x)`; a Kalman gain `K = P * H.T * S^-1` types as `rows: units(x), cols: units(z)`, which catches degrees against radians.
- Views do not copy; the emitter unrolls below a profile threshold and loops above; cost under `budget`.

## 14.3 Lie groups and tangents

Since 1.0: [21b. The library: angles and rotations](../1.0/21b_library.md) goes before this text.

Following Sola, Deray and Atchuthan: a group element is an *absolute*, its tangent a *delta*, with `exp`, `log`, right-plus and right-minus. Same symbols as `Instant`/`Ticks`:

| Group | Algebra | `exp`/`log` | `+`/`-` |
| --- | --- | --- | --- |
| `rot2<T>` (`T` written; `rot2<u16>` is `wrapping u16` in `rev`, exact; no `T` is `R20103 angle_untyped`) | `so2<T>` = `rad<T>` | identity | wrapping add |
| `rot3<T, repr: quat \| mat>` (`repr` written; none is `R20104 rotation_representation_missing: rot3<f32> has no repr; write rot3<f32, repr: quat> or repr: mat`) | `so3<T>` = `vec<rad<T>, 3>` | Rodrigues / quaternion | `R + w = R * exp(w)`; `R2 - R1 = log(R1.inv() * R2)` |
| `pose2<T>` | `se2<T>` = `vec<[m, m, rad], 3>` | | same |
| `pose3<T>` | `se3<T>` = `vec<[m, m, m, rad, rad, rad], 6>` | | same |
| `sphere<T, N>` | `vec<N-1>` tangent plane | | same |

- Group ops: `*` composition, `.inv()`, `g * v` / `g.apply(v)`, `.adj()`, `.log()`. Tangent ops: everything a `vec` can do plus `.exp()`, `.jr()`, `.jl()`.
- `g + g` and `g * scalar` are `Q25702 group_add_group` and `Q25703 group_times_scalar`; `g + v` (matching tangent) is right-plus; `g - g` is right-minus; `v +> g` is left-plus (the right-plus is the common form in estimators and keeps the plain `+`; the left form has its own symbol so neither reads as the other). `r.wind(k: int)` on `rot2` only is the exact `k`-fold cover of the circle (one multiply in `wrapping u16`) and yields `rot2<electrical>`, a kind that is refused where a mechanical angle is expected (`Q25204 angle_electrical_as_mechanical`): a mechanical angle is a `rot2` with no kind argument, the type of an encoder reading, so passing or assigning a `rot2<electrical>` to a parameter, field or binding typed `rot2` is that code (decision N14-Q168); `so2 * scalar` remains tangent scaling (B14.4). `sin(r)` and `cos(r)` of `r: rot2<u16>` are `std.math` kernels (9) of type `fixed<int<-32768..=32768>, frac: 15>`, dimensionless, each within `2^-14` of the exact function at every one of the 65536 angles; that error is the value's `.ferr` (10.1; decision N14-Q301).
- `rot3<T>` carries an orthonormality bound (`policy.rot3.err_bound`, a program value: std carries none, and a `rot3` store checked against an unset entry is `Q27203 decision_rot3_err_bound_missing: rot3 err_bound unspecified and policy.rot3.err_bound is unset; write rot3.err_bound: 8ulp in the policy`); composition accumulates it; exceeding the bound on a store is `Q25701 store_orthonormality_bound_exceeded: .. write .renormalize() or widen the bound`. `.renormalize()` is a structure word (one normalize for `quat`, one Gram-Schmidt for `mat`).
- Covariances on a group live on the tangent: `P: spd<f32, 3, units: rad^2>`; the error-state Kalman filter is ordinary matrix code over tangent vectors with the update written as `+`.

## 14.4 Cards

**B14.1 -- a gain matrix with mixed units.** *(no mined evidence; motivated by an LQR for a VTOL drone where `K` multiplies `[rad, rad/s, m, m/s]`.)*

C: `u[i] += K[i][j] * x[j];   // x[3] is degrees in this file, radians in the estimator`
Quartzite, naive: `let u = K * x;` -- `R25301 kind_mismatch: K[:, 3] expects rad, x[3] is deg (stage 2)`.
Quartzite, correct: `let u = K * x.to(units_of(K.cols), .round);` -- or fix the producer.
Why: one unit vector per side instead of one per element, and every product is checked.

**B14.2 -- `R = R + dR` on a rotation matrix.** ArduPilot@6ff4c5fcf (2026-04-06: one EKF3 fusion path lacked the quaternion normalization "all other fusion functions" do), ArduPilot@cd7f32556 (2024-05-23) *(verified)*.

C: `for (i..9) R[i] += dR[i];`
Quartzite, naive: `R = R + dR;` with `dR: mat3<f32>` -- `Q25704 rotation_plus_non_tangent: rot3 + mat<3,3>: a rotation adds only a tangent (so3<f32>); did you mean R + (omega * dt)?`.
Quartzite, correct: `R = R + omega * dt;` -- after enough loop iterations: `Q25701 store_orthonormality_bound_exceeded: R.ferr = 12ulp exceeds rot3 bound 8ulp; write (R + omega * dt).renormalize()`.
C, correct: `R = R * expm(skew(omega * dt)); orthonormalize(R);`
Why: the correct spelling is shorter and reads like the physics; the renormalize is not "every 100 iterations" but where the error engine says.

**B14.3 -- the covariance that stopped being a covariance.** ArduPilot@4fb7beba4 (2015-07-02: a badly conditioned covariance gave negative innovation variances and the filter diverged), PX4@5693a9d3 [title], PX4@dc7f29e2 [title] *(verified)*.

C: `P = (I - K*H) * P;   // asymmetric after a few steps; eventually not PD`
Quartzite, naive: same -- `Q25708 matrix_structure_word_missing: store mat<f32,6,6> into spd<f32,6>: product is not known symmetric; write .sym() or use the Joseph form`.
Quartzite, correct:
```quartzite
P = ((I - K * H) * P).sym();                                                            // or the Joseph form:
P = ((I - K * H) * P * (I - K * H).T + K * R * K.T).to_spd() catch { reset_filter(); return; };    // both terms are congruences, so the sum is sym (14.1); to_spd is the value check
```
C, correct: `P = A*P*A' + K*R*K'; P = 0.5*(P + P');`
Why: `spd` is what the next `cholesky` requires; the store demands a word that says how the property is kept; loss of PD is a typed outcome with a recovery path, not a NaN three thousand iterations later.

**B14.4 -- electrical angle from mechanical angle.** *(the first line of every FOC loop; mechanism card, no mined commit.)*

C: `uint16_t theta_e = theta_m * POLE_PAIRS;   // binary angle: the wrap is the cover map, exact`

Quartzite: `let theta_e = theta_m * pole_pairs;` -- `Q25703 group_times_scalar: rot2 * scalar`; the detour `rot2.zero + (theta_m - rot2.zero) * 7` round-trips through the tangent.

Quartzite: `let theta_e = theta_m.wind(pole_pairs);` -- `rot2 -> rot2<electrical>`, one multiply.

Why: the operation is exact on the representation and has a name; the kind change means an electrical angle cannot be compared with the encoder's mechanical one, which is the pole-pair slip 7.1 exists for.

## 14.5 Optimisation is typed: the kernel table (owner decision N14-L344; decision N14-Q204)

Matrix and linear-algebra optimisation lives in the type system and nowhere else. The compiler has no linear-algebra optimiser pass and never recognises a pattern in value code: the lowering of every `vec`, `mat` and factorization operation is a function of the operand **types** alone (shape, element type, structure, representation), fixed by the table below. So the same types give the same code on every build, the cost under `budget` is a number before code generation, and a program that wants the faster kernel says so with a type, never with a flag.

| Operand types | Kernel | Work (multiplies) | Temporaries |
| --- | --- | --- | --- |
| `mat<T, R, K> * mat<T, K, C>` | dense product; unrolled when `R * K * C` is at or below the architecture profile's `unroll` threshold, loops above | `R * K * C` | none when the store target does not alias an operand |
| `diag * mat`, `mat * diag`, `diag * vec` | row, column or element scaling | `R * C` or `N` | none |
| `sym * vec`, `spd * vec` | packed symmetric multiply, reads `N(N+1)/2` stored elements | `N^2` | none |
| `tri_lo * vec`, `tri_up * vec`; `F.solve(b)` with `F: tri_*` | triangular multiply; substitution | `N(N+1)/2` | none |
| `A.T * A` | rank-k update of one triangle; result `sym` | `C(C+1)/2 * R` | none |
| `A * S * A.T`, `S: sym \| spd` | congruence, one triangle computed; result `sym` | about half the two dense products | one `R x N` |
| `A.cholesky()`, `A: spd`; `F.solve(b)`, `F: chol` | Cholesky without pivoting; two substitutions | `N^3/6`; `N^2` | in place in `F` |
| `A.ldl()`, `A: sym`; `A.lu()`, `A: mat`; `A.qr()` | LDL; partial-pivot LU; Householder QR | profile formula, printed | in place in the factor |
| `Q.inv()`, `Q: orth`; `r.inv()`, `r: rot3<T, repr: mat>` | the transpose view | 0 | none |
| `r.inv()`, `r: rot3<T, repr: quat>`; `rot2` composition | conjugate; one wrapping add | 0; 0 | none |
| a product-sum `a * B + c` over views and scalars with one store | fused: evaluated element by element into the target | as its terms | none when the target aliases no operand (the borrow rule decides statically) |
| element type `fixed<..>` or interval int | exact wide accumulation, then the one narrowing the expression writes (14.2) | as above | the wide accumulator |
| element type `f32` | the kernel's fixed evaluation order; no contraction unless `policy.fp.contract` allows it (CANON K19); `.ferr` by the kernel's own formula | as above | none |

Rules:
- **Structure is stated, never discovered.** Going up the lattice is never implicit (14.1), so no optimisation depends on a value: a diagonal gain is fast because it is typed `diag<T, N>`, and a `mat` that happens to be diagonal gets the dense kernel. `lithos explain linalg <expr>` prints the row chosen, and a lint (`policy.lint.dense_structure`, std `report`) names a `mat` const whose literal has a structure a narrower type would state.
- **The table is the whole optimiser.** An operation with no narrower row takes the dense row. A new kernel is a new row here with its work formula and a conformance case; nothing is selected by a heuristic, a size probe at run time or a profile-guided step.
- **One reference, many kernels.** The regolith kernel keeps exact, unoptimised matrix code. Each row above is specified against it: equal on exact element types, and for floats within the row's `.ferr` formula, which is the kernel's own (a reordered sum rounds differently, so each row carries its bound and the bound travels in the result's type). A kernel implementation, std's or a profile's, is admitted only against that specification.
- **Cost is printed.** The build report has a `linalg:` table: site, operand types, row, multiplies, adds, temporaries in bytes (counted in the frame bound, 24.3) and, under a static timing posture, the cycles. A temporary the fused row cannot avoid (an aliasing store, `P = A * P * A.T`) is printed with the alias that forces it.
- **Accelerators implement rows; they are never named** (v0.5; 31.1.50). A part or architecture profile may supply the implementation of a row or of a `std.math` kernel on a peripheral or an instruction-set extension (a CORDIC block for `sin_cos` on `rot2<u16>`, a filter accelerator for `filter(H)` in `.sos`, DSP-extension multiplies for a `fixed` dot product). It is admitted when its result is bit-equal to the reference on the type's whole domain, or else as an approximation whose stated error is added to the result's bound (`.ferr` for floats, `+/- e` for fixed); an approximation with no stated error class is `Q25714 kernel_approx_unbounded`. The peripheral is a claim of the runtime's (a ledger row, Rule T), its latency is in the caller's budget, and a context class it cannot serve (a CORDIC shared between a handler and a task) is the ordinary shared-resource rule (21.1). A kernel row never names an intrinsic or an instruction (31.2.32); `std.intrinsics` (41.10a) is a separate, counted, `assumed` path. The one v0 case of this item is `sqrt` on a `hard` format under `fpu.sqrt: ieee` (9).
- **Tiers.** v0: every row above for fixed shapes. v0.5: `banded<T, N, lower: l, upper: u>` (stored bands only; `banded * vec` in `N * (l + u + 1)` multiplies; closure `banded + banded`, and `banded * banded` widening the bands) and profile-supplied implementations. v1: shapes that are not compile-time constants. No numeric speed target is set by this section; lithos 14 sets them against named parts.

---
