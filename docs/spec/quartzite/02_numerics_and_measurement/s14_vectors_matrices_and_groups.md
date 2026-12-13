## 14. Vectors, matrices and groups

### 14.0 Arrays

`[N]T` is the fixed-length array (`[64]u8`, `[4]Output`, `[N](u29, u29)`). It is plain-bit iff `T` is; a literal is `[a, b, c]`; `a.len` is `int<N..=N>`; `a[i]` needs `i` proven in `0..N` (3.1); `for x in a` and `for (i, x) in a.enumerate()` are the proven iteration forms; `a[lo..hi]` is a slice. An array of linear handles is linear element-wise. `vec<N, T>` (14.1) is the algebraic type; `[N]T` is storage.

### 14.1 Types

Four families of fixed-shape aggregates. Shapes are compile-time; nothing is heap-allocated; an aggregate is plain-bit iff its element type is.

**Dense.** `vec<N, T>` (column), `rowvec<N, T>`, `mat<R, C, T>`. `T` is any scalar: interval ints, `fixed`, floats, quantities. Row-major, contiguous. `A.T`, `A[i, :]`, `A[:, j]`, `A[0..3, 0..3]` are views; a view is immutable unless taken `&mut` (exclusive).

**Structured.** `diag<N, T>`, `sym<N, T>`, `spd<N, T>`, `tri_lo<N, T>`, `tri_up<N, T>`, `orth<N, T>`. Structure narrows storage (`diag` N, `sym` N(N+1)/2) and carries closure rules:

| Op | Result |
| --- | --- |
| `sym + sym`, `sym * scalar` | `sym` |
| `spd + spd`, `spd * positive scalar` (positivity by interval) | `spd` |
| `A.T * A` | `sym`; `spd` only via `try (A.T * A).to_spd()` (full column rank is a value property) |
| `A.T * A + eps * I` with `eps` provably `> 0` | `spd` |
| `L * L.T` with `L: chol<N>` | `spd` |
| `diag * diag` | `diag` |
| `orth * orth` | `orth` up to `.ferr` |
| else | `mat` |

Going up the lattice is never implicit. `A.sym()` averages `A` and `A.T` and is a **structure word** (names the information thrown away). `try A.to_spd()` is a value check (`! NotSPD`). Storing a `mat` into a `var P: spd<N>` without a word is `Q25708 matrix_structure_word_missing`.

**Factorizations.** `chol<N, T>`, `ldl`, `lu`, `qr`. From `try A.cholesky()` (a `!NotSPD`), `try A.lu()` (a `!Singular`), `A.qr()`. The only way to divide by a matrix: `F.solve(b)`, `F.solve_mat(B)`, `B.solve_right(F)`, `F.det()`, `F.inverse()` (exists, is a cost under `budget`, and is the only spelling of an inverse). No `A.inverse()` on a `mat`.

**Groups and tangents** (14.3). **LTI systems** (`tf`, `ss`) are section 34; they are kernel value types like these.

### 14.2 Operations and typing

- `+ -` same shape, element-wise with scalar rules. `*` is the matrix product with shape check (`R25705 shape_mismatch: shape (3,4) * (3,1)`). `.*` and `./` element-wise. Scalar `*`, `dot`, `cross` (`vec3`), `outer`, `norm`, `norm_sq`, `trace`. **No broadcasting**: `vec3 + scalar` is `Q25706 shape_broadcast`.
- Element typing composes: a `q15` dot product of length `N` is exact in a wide fixed; an `f32` product carries `.ferr` per element; an interval-int product has the interval of the sum. Narrowing the aggregate takes the scalar words once: `(A * x).to(vec<3, q15>, .round, .sat)`.
- Indexing needs proven-in-range indices. Literals `[1, 2, 3]`, `[[1, 2], [3, 4]]`, `mat<3,3,f32>.identity()`, `mat<3,4,f32>.zero()`, `diag([a, b, c])`.
- **Units** follow Hart: element unit `rows[i] / cols[j]`. `mat<2, 2, f32, rows: [m, m/s], cols: [m, m/s]>`; `vec<2, f32, units: [m, m/s]>`; `A * x` typechecks iff `cols(A) == units(x)`. Uniform matrices `units: m`. Declare on public signatures, infer on locals. Entries may be named (section 40.1, in that section's release), `units: [theta: rad, omega: rad/s]`, and the type operator `d_dt(T)` divides each entry's unit by `s`. A covariance of `x` is `spd` with `rows: units(x), cols: units(x)`; a Kalman gain `K = P * H.T * S^-1` types as `rows: units(x), cols: units(z)`, which catches degrees against radians.
- Views do not copy; the emitter unrolls below a profile threshold and loops above; cost under `budget`.

### 14.3 Lie groups and tangents

Following Sola, Deray and Atchuthan: a group element is an *absolute*, its tangent a *delta*, with `exp`, `log`, right-plus and right-minus. Same symbols as `Instant`/`Ticks`:

| Group | Algebra | `exp`/`log` | `+`/`-` |
| --- | --- | --- | --- |
| `rot2<T>` (`T` written; `rot2<u16>` is `wrapping u16` in `rev`, exact; no `T` is `R20103 angle_untyped`) | `so2<T>` = `rad<T>` | identity | wrapping add |
| `rot3<T, repr: quat \| mat>` (`repr` written; none is `R20104 rotation_representation_missing: rot3<f32> has no repr; write rot3<f32, repr: quat> or repr: mat`) | `so3<T>` = `vec<3, rad<T>>` | Rodrigues / quaternion | `R + w = R * exp(w)`; `R2 - R1 = log(R1.inv() * R2)` |
| `pose2<T>` | `se2<T>` = `vec<3, [m, m, rad]>` | | same |
| `pose3<T>` | `se3<T>` = `vec<6, [m, m, m, rad, rad, rad]>` | | same |
| `sphere<N, T>` | `vec<N-1>` tangent plane | | same |

- Group ops: `*` composition, `.inv()`, `g * v` / `g.apply(v)`, `.adj()`, `.log()`. Tangent ops: everything a `vec` can do plus `.exp()`, `.jr()`, `.jl()`.
- `g + g` and `g * scalar` are `Q25702 group_add_group` and `Q25703 group_times_scalar`; `g + v` (matching tangent) is right-plus; `g - g` is right-minus; `v +> g` is left-plus (the right-plus is the common form in estimators and keeps the plain `+`; the left form has its own symbol so neither reads as the other). `r.wind(k: int)` on `rot2` only is the exact `k`-fold cover of the circle (one multiply in `wrapping u16`) and yields `rot2<electrical>`, a kind that is refused where a mechanical angle is expected (`Q25204 angle_electrical_as_mechanical`): a mechanical angle is a `rot2` with no kind argument, the type of an encoder reading, so passing or assigning a `rot2<electrical>` to a parameter, field or binding typed `rot2` is that code (decision N14-Q168); `so2 * scalar` remains tangent scaling (B14.4).
- `rot3<T>` carries an orthonormality bound (`policy.rot3.err_bound`, a program value: std carries none, and a `rot3` store checked against an unset entry is `Q27203 decision_rot3_err_bound_missing: rot3 err_bound unspecified and policy.rot3.err_bound is unset; write rot3.err_bound: 8ulp in the policy`); composition accumulates it; exceeding the bound on a store is `Q25701 store_orthonormality_bound_exceeded: .. write .renormalize() or widen the bound`. `.renormalize()` is a structure word (one normalize for `quat`, one Gram-Schmidt for `mat`).
- Covariances on a group live on the tangent: `P: spd<3, f32, units: rad^2>`; the error-state Kalman filter is ordinary matrix code over tangent vectors with the update written as `+`.

### 14.4 Cards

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
Quartzite, naive: same -- `Q25708 matrix_structure_word_missing: store mat<6,6> into spd<6>: product is not known symmetric; write .sym() or use the Joseph form`.
Quartzite, correct:
```quartzite
P = ((I - K * H) * P).sym();
P = ((I - K*H) * P * (I - K*H).T + K * R * K.T) |> $.to_spd() orelse { reset_filter(); return; };
```
C, correct: `P = A*P*A' + K*R*K'; P = 0.5*(P + P');`
Why: `spd` is what the next `cholesky` requires; the store demands a word that says how the property is kept; loss of PD is a typed outcome with a recovery path, not a NaN three thousand iterations later.

**B14.4 -- electrical angle from mechanical angle.** *(the first line of every FOC loop; mechanism card, no mined commit.)*

C: `uint16_t theta_e = theta_m * POLE_PAIRS;   // binary angle: the wrap is the cover map, exact`

Quartzite: `let theta_e = theta_m * pole_pairs;` -- `Q25703 group_times_scalar: rot2 * scalar`; the detour `rot2.zero + (theta_m - rot2.zero) * 7` round-trips through the tangent.

Quartzite: `let theta_e = theta_m.wind(pole_pairs);` -- `rot2 -> rot2<electrical>`, one multiply.

Why: the operation is exact on the representation and has a name; the kind change means an electrical angle cannot be compared with the encoder's mechanical one, which is the pole-pair slip 7.1 exists for.

**Performance home (owner decision N14-L344).** Optimised matrix mathematics belongs here: the shape, storage and representation a `vec` or `mat` type states are what the compiler specialises (fixed sizes, structure such as symmetric or banded, the fixed-point format). The kernel keeps exact, unoptimised matrix code for proofs. No numeric target is set yet.

---
