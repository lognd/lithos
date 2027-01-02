Up: [4. regolith](README.md) | Prev: [4.11 The diagnostic registry](4_11_diagnostic_registry.md) | Next: [10. Tools](../10_tools/README.md)

# 4.12 `std.control` specification

Status: current

Since 1.0: [21. The library: control](../../quartzite/1.0/21_library.md) goes before this text.

CANON K28 places the specification of the control primitives here; galena ships none (galena 6.4 rule R5). The specification is the package `packages/std.control`: regolith-checked source holding the types, the update laws below as total functions over exact values, and their lifecycle defaults. **The package is the single source (decision N14-L364).** Quartzite does not keep a second implementation beside it: the device code is the lowering of this package's laws (quartzite s34.0), the kernel evaluates the same law text for proofs and constants, and the conformance corpus tests the lowering against the kernel evaluation of the law by the CANON K19 compare modes (fixed point `bitexact`; `f32` as below), not the agreement of two hand-written texts. A lowering conforms when, on every step, it computes the law below in the order stated.

## Types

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
    e_d_prev: error word of Q,   // previous derivative error; Q one bit wider (decision N14-L446), never saturates
    d_state: filter state of d_filter,
    primed: bool,                // false at init; true after the first step
};
type SatFace = { saturated_pos: bool, saturated_neg: bool };   // the face of a Saturating<T> output
```

`back_calc(kb)` requires `0 < kb * ts <= 1`, compared exactly with `ts` the period of the run line at the call; outside it the call is refused `Q26504 aw_gain_out_of_range` ([N14-L603](../../DECISIONS.md#n14-l603)). With `kb * ts = 1` the integrator lands on `L - p - d` in one step. Under `back_calc`, `st.i` is bounded only by the range of `U` (numeric rules); for a constant error `e` its fixed point has `u_raw - u = ki * e / kb`, so the excess over `limits` is `ki |e| / kb`, not a bound by `limits`.

`limits` has exact ends (no tolerance sources), each a whole number of the least step of `U`, with `lo <= hi`, proved at the call; otherwise the call is refused `Q26505 pid_limits_invalid` (the law clamps to the ends as written, so no end is rounded; [N14-L604](../../DECISIONS.md#n14-l604)). `0` may lie outside `limits`: `st.i` starts at `0`, `u` is clamped by step 5 and the first update of kind `clamp` moves `st.i` inside. The same holds for `max` of `limiter`.

**Storage.** A `PidState<U>` is three fields in `.bss`, 12 bytes: `i` at +0 and `e_d_prev` at +4, each a sign-extended mantissa in a 32-bit word, and `primed` at +8, one byte; `d_state` of the identity filter takes no storage ([N14-L458](../../DECISIONS.md#n14-l458), amended by [N14-L606](../../DECISIONS.md#n14-l606)). v0 allocates the 12 bytes although no v0 law reads `primed` (`kd = 0`), so v0.5 changes no layout. The quartzite lowering of `pid` (kd 0, identity filter, `.identity` only) keeps every intermediate in one 32-bit word, proved on intervals, and states its integers in [N14-L459](../../DECISIONS.md#n14-l459).

`Saturating<T>` is an output port type whose face is a `SatFace`, one pair of bools per axis, produced by whatever clamps downstream (an allocator, a PWM limit, a current limit). An integrating state is a `static` whose next value is its own value plus a term of the error or of a signal derived from it. A state is downstream of a `Saturating<T>` output when a dataflow path inside one task, through `fn` calls, joins the state to the write of that output. Such a state consumes the face when the `.sat` of that same port binding reaches its update (as the `sat` argument of `pid`, or read in an expression whose value reaches the next state); a read whose value is unused, a literal face, `SatFace { false, false }`, or the face of another binding is not consuming and is refused `Q26502 saturation_unobserved`. A `pid` whose result reaches no `Saturating` output is not downstream of one and takes a constant face. v0 checks the form of the corpus refuse (a `static` updated in the task that writes a `Saturating` output, with no `.sat` of that binding in the update); the dataflow walk and the case of a face that is present but not consumed are v0.5, and what v0 does not check is listed in the build report (`saturation_walk: not checked`; decision N14-L607). Anti-windup kinds in v0 are `clamp` and `back_calc(kb)`; `conditional` is reserved, and writing it is quartzite `Q26503 aw_kind_reserved` (CANON K28).

## `pid(e, cfg, st, sat [, r: <reference>]) -> U`

Inputs per step `k`: the error `e = r - y`, the configuration `cfg`, the state `st`, the face `sat`, and, only when `setpoint_weight` is not its default `SetpointWeight(b: 1, c: 1)`, the reference `r` (then `y = r - e`). The error form without `r:` is the law with `b = c = 1`; a `PidCfg` whose `setpoint_weight` is not the default called without `r:` is refused by the language at compile time. The law, in this order:

1. `e_p = b * r - y`; `e_d = c * r - y`, with `b = cfg.setpoint_weight.b` and `c = cfg.setpoint_weight.c`.
2. `p = kp * e_p`.
3. `d = kd * d_filter.step((e_d - st.e_d_prev) / ts)`; on the first step (`st.primed` is false) `st.e_d_prev` is taken equal to `e_d` (no derivative kick); every step sets `st.primed`; the events that return the state to `init` (`reset_on`, `on_nonfinite`) clear `st.primed` and reset `d_state` (decision N14-L606).
4. `u_raw = p + st.i + d`.
5. `u = clamp(u_raw, limits.wc.lo, limits.wc.hi)`.
6. `di = ki * ts * e`, and for `back_calc(kb)` `di = ki * ts * e + kb * ts * (u - u_raw)`.
7. Integrator update. `di` is the exact value of step 6, back-calculation term included. The hold: `di` is taken as 0, the whole `di`, term included, when (a) `sat.saturated_pos` is set, `sat.saturated_neg` is not and `di > 0`; or (b) `sat.saturated_neg` is set, `sat.saturated_pos` is not and `di < 0`; or (c) both are set and `di * st.i >= 0` (decisions N14-L445, N14-L601). `di = 0` is held in no direction (a no-op). A single bool therefore holds one direction; the opposite sign integrates at once. Then:
   - `clamp`: `st.i = clamp(st.i + di, limits.wc.lo, limits.wc.hi)`. `clamp` bounds the integrator to `limits`, not only the output: public stacks differ on which one a clamp means, so the meaning is stated here.
   - `back_calc(kb)`: `st.i = st.i + di`, saturating at the range of `U` ([C] K. J. Astrom and R. M. Murray, Feedback Systems, 2nd ed., Princeton University Press, chapter 11, section on integrator windup; vetting: standard control textbook, the back-calculation form is the one taught there).
   - Narrowing: `st.i` takes the value `round_even(st.i + di)` (after the bound of the kind); `di` is not rounded before the sum (decision N14-L600).
8. `st.e_d_prev = e_d`; return `u`.

`pi_aw` is `pid` with `kd = 0` and `aw: back_calc(kb)`.

## `rate_limit(x, up, down) -> U`

State `y_prev` (lifecycle as `PidState`). `y = y_prev + clamp(x - y_prev, -dn, up)`, with `up = floor(up_rate * ts / lsb) * lsb` and `dn = floor(down_rate * ts / lsb) * lsb`, `lsb` the least step of `U`; `up_rate` and `down_rate` (in `U/s`) are positive and each `up` and `dn` is at least one `lsb`, else `Q26506 rate_step_below_grid`. `y` is on the grid of `U`, so no narrowing rounds a step past its limit; return `y` and store it. The bounds round toward the inside, as those of decision N14-L461 do: `|y - y_prev|` never exceeds the authored rate. The build report prints `up` and `dn` beside the authored rates (decision N14-L609).

## `limiter(x, max, rate, override) -> U`

`max: Band<U>` (the allowed range; a compile-time constant read as `limits` of the Types section, `Q26505 pid_limits_invalid`), `rate: U/s` (the bounds of `rate_limit`, `Q26506 rate_step_below_grid`), `override: optional U` (a driver command; an omitted argument is absent: its presence is static, its value run-time, and an override outside `max` is clamped and reported once as a live `.sat`). When `override` is present, `y = clamp(override, max.wc.lo, max.wc.hi)` and the rate state is set to `y` (the driver's command wins at once, still inside `max`); otherwise `y = rate_limit(clamp(x, max.wc.lo, max.wc.hi), rate, rate)`. The limiter's rate state starts at `clamp(0, max.wc.lo, max.wc.hi)`, not at `0`: its `init` (and a reset or a non-finite value) sets `y_prev` to that value. Every step then moves `y` from a value inside `max` toward a target inside `max`, so `y` never leaves `max` (decision N14-L296).

## Numeric rules for implementations

- Every product in the laws is computed exactly in a widened type. The quantities `e_p`, `e_d`, `p`, `d`, `u_raw`, `u` before its return narrowing, and `di` are exact values of the law, never stored and never narrowed. Only four things narrow, each once and at its own assignment, rounding to nearest with ties to even: the returned `u`; `st.i`, which narrows the exact sum `st.i + di` (after the clamp or hold of step 7), not `di` and then the sum; `st.e_d_prev`; and `d_state`. A narrowing that must saturate is named in the decision of its step (step 7). An implementation whose types cannot hold an intermediate is refused by its language at compile time, never wrapped (decision N14-L600). The error input `e` is the difference of two `Q` values: it is taken at `Q`'s scale in a type one bit wider than `Q`, the call does not narrow it, and `pid(r - y, ..)` needs no range word (decision N14-L446).
- The saturations of the laws are these and no others: `u` is clamped by step 5 (to `limits`); `st.i` is clamped to `limits` for `clamp` and saturates at the range of `U` for `back_calc` (step 7); the result of `rate_limit` is clamped by its own step. `st.e_d_prev` is the error word of the call (one bit wider than `Q`, decision N14-L446), which the check of N14-L464 proves holds every error; it never saturates. Each of these is a live `.sat` line of the build report, printed beside the `limits` of the `pid` (decision N14-Q298), with the words `bound of the kind` or `range of U`; the report does not say whether the line can fire (decision N14-L605).
- The build report prints for each `pid` the integral dead band `|e| < LSB(U) / (2 ki ts)` as an exact rational in the unit of `Q`: below it `st.i` does not move (at the bound the tie of the narrowing decides). No claim of zero steady-state error is made by the build (decision N14-L609).
- A `f32` implementation compares `within n ulp` on non-recurrent observables only, and the integrator, a recurrent state, compares `within(<term>)` against an authored A6 band (CANON K9, K19; the derived band of N14-L393, below, replaces the authored one when it ships). A branch (the clamp of step 5, the hold of step 7, the bound of step 7) that the `f32` evaluation takes differently from the exact law is outside the `within n ulp` claim; conformance vectors for `f32` avoid inputs within `n ulp` of a branch edge, and branch-edge vectors are fixed point only (`bitexact`; decision N14-L608).
- `ts` is the period of the run line that calls the primitive, read as an exact rational; a primitive called from a context with no period is refused by its language. `ts` is nominal: a late or skipped release is not modelled, and the deadline and miss claims of quartzite cover it. For an event run `ts` is the period of its trigger route (decision N14-L459).
- Lifecycle defaults are part of the specification: `init` zeroes every state; the program names its resets (`reset_on [..]`, quartzite 10.2); a non-finite value entering a state returns it to `init` (`on_nonfinite`). Fixed point cannot hold a non-finite value, so a fixed-point state has no non-finite obligation.

## Tier

v0: the types and laws above are specified in quartzite std. The v0 lowering of `pid` builds `kd = 0`, `d_filter: .identity`, the default setpoint weights, no `r:` argument, and a `Saturating` face parameter, and refuses the rest by name (decision N14-L459). `rate_limit` and `limiter` are specified and not lowered in v0: a call is refused by name (decision N14-L610). Producers that compute gains (`lqr`, `lqe`, `invariant_set`) are the `feldspar-lti` pack, v0.5 (quartzite s34.0); in v0 gains are authored consts checked by the total certificates of 4.9.

**Saturation face (decisions N14-L342, N14-L445, N14-L601).** `SatFace` is the two bools of the listing and carries no value (decision N14-L445, amending N14-L342): a port that clamps holds its own quantity (a duty, a current), not the controller's `U`, and the map between them is the program's. The sign under a stage that saturates after the controller is kept right by the hold of step 7, for both kinds, with no magnitude: the back-calculation term acts on the controller's own `limits` only, and is part of the `di` the hold tests. With neither bool set the law is the one without a face. The face a `pid` call reads is the port's state after its last write, so it is one release old where the call precedes the write (quartzite 5.1a rule 11). `clamp` needs no `sat` store mode on the same binding. Cost of the hold (owner ruling 2026-12-17, decision N14-L496, amended by decision N14-L601): with one bool set only an increment of that sign is held. With both set (a PWM port whose last write clamped any channel) the face has lost the direction, so an increment that grows `|st.i|` (or any increment when `st.i = 0`) is held and an increment that shrinks `|st.i|` is not: an error that reverses against `st.i` is seen at once, and a program whose `limits` reach beyond what its port takes cannot latch on a frozen `st.i`. The step that crosses zero may overshoot by less than `|di|`; the next step is held. With `back_calc`, a held step also drops the back-calculation term, so the controller's own `limits` unwinding is switched off for that step; a net `di` of the opposite sign (term larger than the error term) is not held. The alternative of integrating back out through the face by magnitude was not adopted. Report line (v0, decision N14-Q298): the build report lists each live `.sat` store with its bound beside the `limits` of the `pid` it follows. Planned v0.5 only, not checked in v0: a `.sat` strictly tighter than the `limits` of the pid on its dataflow gives that pid a `Saturating` port, so no face is consumed silently; a `.sat` proved to contain the `limits` is exempt.

## The other law packages: `std.math`, `std.linalg`, `std.dsp` (decisions N14-L364, N14-L391)

The same rule holds for the three other law packages the product specifications name: each is one package of law source under `packages/`, the single source its users lower, with no second implementation. This section fixes what every law in them must be and what each package holds (decision N14-L391). The member tables below go only as far as the product sections and decisions they cite; the law texts (the counterpart of the `pid` listing above) are not written in this edition, and a member with no text is an open item, not a licence to implement from memory.

**What a law is.** A function in the const language this package is written in, restricted so that the kernel can evaluate it and a product can lower it: total (every loop bound is a shape or a constant; no recursion; no allocation; fixed iteration counts with no early exit, so its cost interval is narrow); pure, or with its state passed explicitly (as `PidState` is); generic over its element type; and with a rounding word and a range word on every narrowing, so the law text fixes each rounding. The numeric rules above (exact products in a widened type, one narrowing per assignment, the `f32` compare modes, `ts` from the run line) bind every law of every package.

**Rules for every law (decisions N14-L390, N14-L391, N14-L393).**
- **First-party only.** A `std` package holds no third-party source. Coefficients and tables are generated by lithos tools and then proved by the kernel, never copied from another library; a third-party math library is a test-only parity oracle outside the root workspace (14.7.1 item 2). Law text is MIT-0 (14.7.1), so a lowered law puts no condition on the image.
- **One implementation, two evaluators.** The kernel evaluates the law over exact values, bands and intervals (proofs, folded constants and tables); the product lowers the law to `LIR@1` in the law's operation order (quartzite 29.5; decision N14-Q221), the same for the target and for the `host` backend. Adding a law adds no evaluator code.
- **The bound is proved.** For a law that approximates a 4.7 member `f` by `p`: the kernel encloses `p(t) - f(t)` over the reduced argument range on a fixed split into subintervals (the split count is pinned in the law's package entry), evaluating `f` with the 4.7 member, and adds one rounding source per operation of the law (4.2). The sum is the law's bound: `.ferr` reads it, and it is the `bound` of the law's `fp_env.elem` row with `basis: proved` (4.2). Coefficients that miss the declared bound are a compile error in the package, never in user code.
- **Domain obligations** are those of quartzite s09: proved by the interval engine at the call, else the call returns the widened class.
- **Cost.** Each law instance has a cycle interval from the architecture profile's cost intervals; quartzite prints it per instance (`qz explain kernel <name>`, v0) at grade `estimated`.
- **Recurrent states (decision N14-L393).** For a linear stable recurrence the kernel derives the A6 band: the per-step rounding bound times the L1 norm of the impulse response from each rounding point to the state (the quantity quartzite s34.3 computes for overflow), accepted as `proved(bound)`. A nonlinear recurrence (a saturating integrator) keeps the authored band and its `twin` run (CANON K9). Not in v0 or v0.5: until the derivation ships every recurrent state keeps the authored band.

| Package | Types | Members | Specified in |
|---|---|---|---|
| `std.math` | scalars: `fixed`, `f32`, `f64` | the device elementary functions (table below). These laws, not a target `libm`, are where device elementary functions come from; a target `libm` enters only by the foreign-code path, `assumed` (4.2, `impl: libm`) | quartzite s09; lithos 4.3, 4.7 |
| `std.linalg` | `vec<T, N>`, `mat<T, R, C>` and the structure words of quartzite s14 | product, transpose, views, units per row and column; the factorizations `chol`, `ldl`, `lu`, `qr`, the solves, `det`, `inverse`, each failure typed (`!NotSPD`); `normalize(v)` (`norm(v) >= eps`); the Lie-group maps of `rot2`, `rot3`, `pose`, `sphere` (`exp`, `log`, Jacobians, renormalize). v0.5: `pinv` (`cond(A) <= k`; in v0 it always returns the widened class). The kernel evaluates the plain loops; shape and structure are what the compiler specialises (decision N14-L344) | quartzite s14, s09 |
| `std.dsp` | `tf<z, ..>`, section lists | the filter step laws `df1`, `df2t`, `sos`, `ema` and the FIR step (the `filter` store mode); run-time FFT, windows, FIR and decimation; `pair_sections` and the frequency transforms | quartzite s34.3, s34.7 |

**`std.math` members.** Signatures are shapes; `T` is the element type. Angle results have two representations: `rad<T>` and the binary angle `rot2<u16>` (no multiply by `pi`; wraps on the branch cut).

| Member | Argument -> result (4.3) | Domain obligation (device result when unproved) | Kernel member (4.7) |
|---|---|---|---|
| `sin`, `cos` | angle -> dimensionless | none | `sin`, `cos` |
| `tan` | angle -> dimensionless | no pole in the argument range (`\| inf`) | `tan` |
| `atan` | dimensionless -> angle | none | `atan` |
| `atan2(y: T, x: T)` | one dimension and kind -> angle | not both 0 | `atan2` |
| `asin`, `acos` | dimensionless -> angle | argument in `-1..=1` (`\| nan`) | `asin`, `acos` |
| `sqrt` | `pow(x, 1/2)` | `x >= 0` (`\| nan`) | `pow(x, 1/2)` |
| `exp` | dimensionless -> dimensionless | none | `exp` |
| `log` | dimensionless -> dimensionless | `x > 0` | `ln` |
| `pow(x, p/q)`, `pow(x, g)`, `root(x, n)` | as 4.3 | `x >= 0` (`x > 0` for a negative or non-constant exponent) (`\| nan`); `root`: none | `pow(x, p/q)`, `root` |

The one law shape written down so far is `atan2`: octant reduction to `t` in `0..=1` by exact operations (compare, swap, negate, one division), an odd polynomial in `t` of a stated degree, then the octant offset; the `rot2<u16>` variant is fixed point with a table. `sqrt` on a `hard` format may instead be the IEEE intrinsic under the sourced profile fact of 4.2. Peripheral (CORDIC) and ROM implementations are v0.5 and opt-in (4.2).

**Sweeping a non-law implementation on the target (decision N14-L392).** An `elem` row whose `impl` is not a law may take `basis: measured` from an exhaustive sweep: the test image runs every input through the implementation and through the proved law and keeps the largest difference `d_max`, its argument and the largest cycle count; the row's bound is the law's bound plus `d_max`. The result is a `.shop_measured` package row keyed to part, silicon revision and ROM revision, valid inside its `expires:`, grade `measured` and never `proved`; it rests on quartzite assumption A1b and the report says so. A `2^16` input space is swept at every bring-up; a `2^32` space on an AVR part and every `2^64` space is sampled (`estimated`) or `assumed`. What `measured` may close is as 2.4.3 states.

Tier: as the citing quartzite sections state. A law added to any of the four packages meets the kernel contract of [lithos 10.5](../10_tools/10_5_feldspar.md) (Admission rule).
