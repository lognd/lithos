Up: [4. regolith](README.md) | Prev: [4.1 Role and limits](4_1_role_and_limits.md) | Next: [4.3 Units, dimensions and the kind lattice](4_3_units_dimensions_and_kinds.md)

## 4.2 Number model

Every exact magnitude is a rational times a power of pi: `p/q * pi^k` with `p, q` arbitrary-precision integers, `q > 0`, lowest terms, and `k` a small integer. pi is carried symbolically so that `deg`, `rev` and `rad` interconvert exactly, and so do `Hz` and `rad/s`. The integers are a pure-Rust bigint (no GMP, no C), so limb width never changes a result across hosts (crate `regolith-num`, 4.10).

| Class | Representation | Where it appears | Equality |
|---|---|---|---|
| Exact | `p/q * pi^k` | every literal, every const, every checker, every hash input | `==` legal |
| Interval | `lo..=hi` with exact ends (CANON K15 spelling) | enclosures, `.wc`, carry `enclosure` records | no `==`; `.contains`, `.within`, `.overlaps` |
| Band | affine form over named sources (4.4) | every toleranced or computed-from-tolerance value | no `==`; bound accessors only |
| Outward f64 | IEEE binary64 interval rounded outward | producers only | never reaches a kernel value |
| Target float | `f32`, `f64` as representations on the spine | quartzite and galena storage types | `==` is `R25506 float_equality` |

Rules:

- **Literals are exact.** `3.3V`, `0.1`, `1e-9` parse to rationals. A decimal is never a binary float at any stage.
- **The kernel does not compute in floats.** A pinned routine that must bound denominator growth (an iterated solve, a series remainder) rounds its rational enclosure outward to a dyadic rational (a fraction whose denominator is a power of two, such as 3/8; a binary computer holds it exactly) at the precision its profile entry pins (4.7). The result is exact, bit identical everywhere, and marked `conservative`. No kernel enclosure calls a platform `libm`.
- **Producers may use floats.** A producer writes the shortest round-trip decimal of its binary64 result. The consumer parses that decimal back to an exact rational, so every consumer reads the same bits regardless of how the producer computed them. `from_decimal` and `to_shortest_decimal` round-trip byte for byte (a golden test of `regolith-num`).
- **Mixed pi powers are not exact.** `1rad + 1deg` is `1 + pi/180`, a sum of two pi powers, and `sin(15deg)` is irrational. Each becomes the profile's elementary enclosure (4.7), two adjacent dyadics. Where an exact magnitude is required (a `box` bound, an `at:` time, a `const assert` equality, a hash input) any magnitude outside rational times pi^k is `R25220 pi_powers_inexact`; a comparison in a `require` reads the interval and is never this code, and the fix-it suggests a single unit or a written tolerance (quartzite s07 7.1 states the same rule from the language side).
- **Bit patterns are not numbers.** `0x0F` is an 8-bit pattern with a width, has no magnitude until typed, and carries no unit.
- **Comparing an interval with a number reads every point** (decision Q204). In a claim, `x <= c` with `c` exact and `x` a band or an interval has one outcome, decided in this order (4.4, The two bounds, gives the other operators): (1) `proved` when `x.wc.hi <= c`; (2) `refuted(witness)` when `V.lo > c`, where `V` is the claim expression re-evaluated at the witness point of 4.4 (every design source at one fixed point of its domain, every enclosure source left at its full range), the witness being that point with the value `V.lo`; (3) otherwise `unproved` with the straddling interval `x.wc` printed. A band over design box sources with no conservative step has `V = x.wc.hi`, so it is `proved` or `refuted`, never `unproved`; an interval with no design source (an `enclosure`, a measured reading, a rounded result) has `V = x`, so it is `refuted` only when `x.lo > c`, witness `x.lo`. In a language's const context no witness point is taken: the comparison is true when `x.hi <= c`, false when `x.lo > c`, and otherwise the language's indeterminate-comparison code applies (quartzite `Q25402 interval_compare_indeterminate`). `R25403 interval_as_number` is reserved for an interval or band in a position that needs one number (an arithmetic operand of a point type, a store into a scalar, an index), never for a comparison. So `uart.baud_error.wc <= 2%` and `require i_max: i_led <= 20mA;` are legal comparisons.
- **Target float error is a source.** Each rounding step of a target `f32` operation enters the engine (4.4) as a fresh source bounded by half an ulp. That bound holds under round-to-nearest-even, no contraction of separate operations into one fused multiply-add, and gradual underflow (no flush-to-zero) (decision Q452). These are not assumed silently: they are the `fp_env { contract: off, ftz: off, rounding: nearest_even, libm: <id@hash> }` record that the emitting compiler writes into its `LoweringManifest@1` and that `regolith-profile` validates (CANON K19); a missing field is `T50805 lowering_field_missing`; the `std.policy` defaults are `fp.contract: off` and `fp.ftz: off`, and relaxing either is quartzite `Q17203 policy_relaxation_unwaived` and moves the A6 term to `retire: twin` (CANON K19). `.ferr` reads the total static bound.

In the example below, "exact" means the compiler keeps the value with no rounding, and "interval" means it keeps a lower and an upper bound that contain the value.

```quartzite
const ts = 1ms;                       // exact 1/1000 s
const w = 2 * pi * 50Hz;              // exact 100*pi rad/s, pi^1
const a = 15deg;                      // exact pi/12 rad
const s = sin(a);                     // interval, not exact
require gain_ok: k_amp == 3.3V / 4096count;   // legal: both sides exact
```

Expected diagnostics: none. `s` used where an exact magnitude is required (a `box`, an `at:`, a `const assert`) would be `R25220 pi_powers_inexact`.
