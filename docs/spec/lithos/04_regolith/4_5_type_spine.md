Up: [4. regolith](README.md) | Prev: [4.4 The affine engine and the two bounds](4_4_affine_engine_and_two_bounds.md) | Next: [4.6 The obligation spine](4_6_obligation_spine.md)

# 4.5 The type spine, kernel-enforced

Status: current

The spine is the shared core of checks every front end applies, not a data structure. Every value carries **representation x dimension x kind x domain x frame x band**, plus a static **shape** for vectors and matrices. The checks run in regolith (crate `regolith-tir`, IC-TIR, 4.10), so every front end refuses the same programs with the same codes. A product's stage-2 typing calls `resolve_and_type` and adds only its own domain rules.

| Level | Kernel encoding | Check | Refusal |
|---|---|---|---|
| Representation | type parameter `<u16>`, `<f32>`, `<fixed<i16, frac: 4>>`, or exact | at a store, the source type must equal the slot type; otherwise `.to(T, method)` is required, and `.exact` asks the engine to prove the value is representable | the language's narrowing code (quartzite `R25001 narrowing_without_mode`). No operand is coerced to another width or class; the product's operator table decides, and a pair with no entry is refused (`R25503 float_class_crossing` for float classes, the product's sign or width code otherwise; decision N14-L690) |
| Dimension | exponent vector per value | vector equality for `+`, `-`, comparison; vector add and subtract for `*`, `/` | `R25301 kind_mismatch` with both exponent vectors printed (every kind fixes its dimension, decision Q286); a bare literal where a unit is required is `R25201 dimensionless_literal` |
| Kind | tag in the lattice, attached by the unit symbol or a kind word | tags equal, or the pair (delta, absolute) of one family; conversion only through a registered one-to-one map | `R25301 kind_mismatch`, `R25302 gauge_absolute_mixed`, `R25303 point_and_difference_mixed`, `R25304 angle_exponent_lost`, `R25309 db_ratio_mixed`, `R25310 rms_peak_mismatch`, `R25311 voltage_kind_mismatch`, `R25312 impedance_band_mismatch`, `R25314 angle_unit_mismatch` |
| Domain | the transform domain (time signal, sampled sequence, transfer function, spectrum; galena's clock domain, `T at d`, fills the same spine position, [galena 6.2](../../galena/6_2_type_spine.md)): a phantom parameter (a type parameter the checker compares that stores no data) on `signal`, `sampled<ts>`, `tf`, `ss`, `spectrum`, `phasor<f0>`, `window` | parameters equal, `ts` compared as exact rationals; only named transforms return a different domain | `R25305 tf_domain_mismatch`, `R25306 signal_domain_mismatch`, `R25307 sample_period_mismatch` |
| Frame | frame tag on `vec`, `pose`, moment, load, geometry | tags equal for binary operators; `.to(frame.x)` resolves the unique path in the frame forest and composes the poses | `R25308 frame_mismatch` |
| Band | `Band<Q>` vs plain `Q` vs `Interval<Q>` | a `Band` or interval in a point position is refused (comparisons read every point, 4.2); `Stat` in a bound position is refused | `R25403 range_as_number`, `R25407 rss_on_hard_limit`, `R25410 stat_mixed_with_wc` |
| Shape | static vector and matrix dimensions with per-row and per-column units | conformance for every operator; division only through a factorization | `R25705 array_length_differs` |

Implementation notes:

- **Kinds compose by table.** Each registered kind declares its dimension, its family, and its legal operations. The checker looks up the operator in that table, and a missing entry is the refusal. Products add rows; they never add rules.
- **Angle is a dimension, not a kind.** The angle exponent rides in the dimension vector, so `rpm * m` loses an exponent and fails dimension equality against `m/s` (`R25304 angle_exponent_lost`). The fix-it names `.tangential(r)`, which consumes one radian explicitly.
- **Frames are a forest.** Each `frame a from b by pose;` adds an edge, and a second parent for one frame is an error. A conversion walks to the common ancestor and composes poses in the `structured` Lie group types (the mathematics of rotations and rigid moves, where two moves combine into one move; exact where the pose is exact, affine where it is toleranced). Two frames in different trees are `R25308 frame_mismatch`.
- **Domains change only through transforms.** `.fft(window:)`, `.to(z, ts:, .tustin(prewarp:))`, `.to(z, ts:, .zoh)`, `.laplace()`, `.bode()`, `.phasor(at:)` and `.db(ref:)` are the only functions whose result domain differs from their argument domain. Each requires its method argument (4.9, Transforms).
- **Shapes are types.** Matrix and vector shapes are checked statically (`R25705 array_length_differs`), with per-row and per-column units (Hart's dimensioned matrices: each row and each column of a matrix whose entries have different units keeps its own unit). Division is only through a factorization: `A.lu().solve(b)`, `P.cholesky()`.
- **Forward only.** The typed IR is built once; a later stage never retypes a value. Every authored number carries `source` (CANON K3 provenance) or is refused at stage 2.
- **Noise symbols.** `resolve_and_type` creates one band source per toleranced literal and per imported source (4.4), so the claim IR of 4.6 receives affine forms over identified sources.

```hematite
frame base;
frame tool from base by pose(t: [0mm, 0mm, 120mm], r: rot3.z(90deg));
const f: vec<N, 3> in frame.tool = [0N, 0N, -40N];
const arm: vec<mm, 3> in frame.base = [80mm, 0mm, 0mm];
const m = std.mech.moment(arm, f.to(frame.base));   // without .to: R25308 frame_mismatch
```

Expected diagnostics: none. Writing `std.mech.moment(arm, f)` would be `R25308 frame_mismatch` (`tool` and `base` are one tree, so the fix-it offers `f.to(frame.base)`).
