Up: [4. regolith](README.md) | Prev: [4.11 The diagnostic registry](4_11_diagnostic_registry.md) | Next: [10. Tools](../10_tools/README.md)

## 4.12 `std.control` specification

CANON K28 places the specification of the control primitives here; galena ships none (galena 6.4 rule R5). The specification is the package `packages/std.control`: regolith-checked source holding the types, the update laws below as total functions over exact values, and their lifecycle defaults. **The package is the single source (decision N14-L364).** Quartzite does not keep a second implementation beside it: the device code is the lowering of this package's laws (quartzite s34.0), the kernel evaluates the same law text for proofs and constants, and the conformance corpus tests the lowering against the kernel evaluation of the law by the CANON K19 compare modes (fixed point `bitexact`; `f32` as below), not the agreement of two hand-written texts. A lowering conforms when, on every step, it computes the law below in the order stated.

### Types

```text
type PidCfg<Q, U> = {
    kp: U/Q,                     // proportional gain
    ki: U/(Q*s),                 // integral gain
    kd: U*s/Q,                   // derivative gain
    ts: derived,                 // the run-line period of the calling context; never a measured dt
    d_filter: tf<z, ts: ts>,     // derivative filter, unit gain at DC; .identity for none
    setpoint_weight: SetpointWeight = SetpointWeight(b: 1, c: 1),   // weights on the reference in P and D; the default is the plain error form
    aw: clamp | back_calc(kb),   // anti-windup kind; kb in 1/s, written with its unit (`back_calc(0.5Hz)`; a bare number is `R25201 dimensionless_literal`)
    limits: Band<U>,             // the output and integrator bound
};
type SetpointWeight = { b: ratio, c: ratio };   // dimensionless weights, each in 0..=1
type PidState<U> lifecycle { init = .zero; on_nonfinite to init; } = {
    i: U,                        // integrator
    e_d_prev: Q,                 // previous derivative error
    d_state: filter state of d_filter,
};
type SatFace = { saturated_pos: bool, saturated_neg: bool };   // the face of a Saturating<T> output
```

`Saturating<T>` is an output port type whose face is a `SatFace`, one pair of bools per axis, produced by whatever clamps downstream (an allocator, a PWM limit, a current limit). Every integrating state downstream-connected to a `Saturating` output consumes the face through an anti-windup kind, or the program is refused by the language (quartzite `Q26502 saturation_unobserved`). Anti-windup kinds in v0 are `clamp` and `back_calc(kb)`; `conditional` is reserved, and writing it is quartzite `Q26503 aw_kind_reserved` (CANON K28).

### `pid(e, cfg, st, sat [, r: <reference>]) -> U`

Inputs per step `k`: the error `e = r - y`, the configuration `cfg`, the state `st`, the face `sat`, and, only when `setpoint_weight` is not its default `SetpointWeight(b: 1, c: 1)`, the reference `r` (then `y = r - e`). The error form without `r:` is the law with `b = c = 1`; a `PidCfg` whose `setpoint_weight` is not the default called without `r:` is refused by the language at compile time. The law, in this order:

1. `e_p = b * r - y`; `e_d = c * r - y`, with `b = cfg.setpoint_weight.b` and `c = cfg.setpoint_weight.c`.
2. `p = kp * e_p`.
3. `d = kd * d_filter.step((e_d - st.e_d_prev) / ts)`; on the first step after `init` or a reset, `st.e_d_prev` is taken equal to `e_d` (no derivative kick).
4. `u_raw = p + st.i + d`.
5. `u = clamp(u_raw, limits.wc.lo, limits.wc.hi)`.
6. `u_applied = limits.wc.hi` when `sat.saturated_pos`, `limits.wc.lo` when `sat.saturated_neg`, otherwise `u`.
7. Integrator update:
   - `clamp`: `st.i = clamp(st.i + ki * ts * e, limits.wc.lo, limits.wc.hi)`. `clamp` bounds the integrator to `limits`, not only the output: public stacks differ on which one a clamp means, so the meaning is stated here.
   - `back_calc(kb)`: `st.i = st.i + ki * ts * e + kb * ts * (u_applied - u_raw)` ([C] K. J. Astrom and R. M. Murray, Feedback Systems, 2nd ed., Princeton University Press, chapter 11, section on integrator windup; vetting: standard control textbook, the back-calculation form is the one taught there).
8. `st.e_d_prev = e_d`; return `u`.

`pi_aw` is `pid` with `kd = 0` and `aw: back_calc(kb)`.

### `rate_limit(x, up, down) -> U`

State `y_prev` (lifecycle as `PidState`). `y = y_prev + clamp(x - y_prev, -down * ts, up * ts)`, with `up` and `down` in `U/s`, both positive; return `y` and store it.

### `limiter(x, max, rate, override) -> U`

`max: Band<U>` (the allowed range), `rate: U/s`, `override: optional U` (a driver command; an omitted argument is absent). When `override` is present, `y = clamp(override, max.wc.lo, max.wc.hi)` and the rate state is set to `y` (the driver's command wins at once, still inside `max`); otherwise `y = rate_limit(clamp(x, max.wc.lo, max.wc.hi), rate, rate)`. The limiter's rate state starts at `clamp(0, max.wc.lo, max.wc.hi)`, not at `0`: its `init` (and a reset or a non-finite value) sets `y_prev` to that value. Every step then moves `y` from a value inside `max` toward a target inside `max`, so `y` never leaves `max` (decision N14-L296).

### Numeric rules for implementations

- Every product in the laws is computed exactly in a widened type, and each assignment narrows once, rounding to nearest with ties to even and saturating at the target type's range; an implementation whose types cannot hold an intermediate is refused by its language at compile time, never wrapped.
- A `f32` implementation compares `within n ulp` on non-recurrent observables only, and the integrator, a recurrent state, compares `within(<term>)` against an authored A6 band (CANON K9, K19).
- `ts` is the period of the run line that calls the primitive, read as an exact rational; a primitive called from a context with no period is refused by its language.
- Lifecycle defaults are part of the specification: `init` zeroes every state; the program names its resets (`reset_on [..]`, quartzite 10.2); a non-finite value entering a state returns it to `init` (`on_nonfinite`). Fixed point cannot hold a non-finite value, so a fixed-point state has no non-finite obligation.

### Tier

v0: every type and law above, in quartzite std. Producers that compute gains (`lqr`, `lqe`, `invariant_set`) are the `feldspar-lti` pack, v0.5 (quartzite s34.0); in v0 gains are authored consts checked by the total certificates of 4.9.

**Saturation face (decision N14-L342).** `SatFace` carries `applied: U`, the value the actuator took after its own limit; `u_applied` reads it, and the back-calculation term is `k_aw * (applied - u)`, so its sign is right when a stage after the controller saturates. `clamp` freezes the integrator in the saturating direction and needs no `sat` store mode on the same binding.

### The other law packages: `std.math`, `std.linalg`, `std.dsp` (decision N14-L364)

The same rule holds for the three other law packages the product specifications name: each is one package of law source under `packages/`, the single source its users lower, with no second implementation. This section fixes what every law in them must be and what each package holds. Their member-by-member law listings (the counterpart of the `pid` listing above) are not written in this edition; until they are, a member is specified by the product section cited for it, and the absence is an open item, not a licence to implement from memory.

**What a law is.** A function in the const language this package is written in, restricted so that the kernel can evaluate it and a product can lower it: total (every loop bound is a shape or a constant; no recursion; no allocation); pure, or with its state passed explicitly (as `PidState` is); generic over its element type; and with a rounding word and a range word on every narrowing, so the law text fixes each rounding. The numeric rules above (exact products in a widened type, one narrowing per assignment, the `f32` compare modes, `ts` from the run line) bind every law of every package.

| Package | Types | Holds | Specified today in |
|---|---|---|---|
| `std.math` | scalars: `fixed`, `f32`, `f64` | the device elementary functions, each with a domain obligation proved at the call (quartzite s09). Because no library that requires a notice may be linked into user firmware (lithos 14.7.1 item 3), these laws, not a target `libm`, are where device elementary functions come from; how each law's error bound is established against the 4.7 member of the same name is not written yet (open) | quartzite s09 |
| `std.linalg` | `vec<N, T>`, `mat<R, C, T>` and the structure words of quartzite s14 | products, solves and decompositions over fixed shapes; the shape and structure are what the compiler specialises (decision N14-L344) | quartzite s14 |
| `std.dsp` | `tf<z, ..>`, section lists | filter realisations and the functions over them (`pair_sections`, the frequency transforms) | quartzite s34.3, s34.7 |

Tier: as the citing quartzite sections state. A law added to any of the four packages meets the kernel contract of [lithos 10.5](../10_tools/10_5_feldspar.md) (Admission rule).
