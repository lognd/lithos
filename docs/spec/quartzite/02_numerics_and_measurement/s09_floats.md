# 9. Floats

Status: current

Since 1.0: [3b. Numbers that round: `f32`](../1.0/03b_f32.md) goes before this text.

## 9.1 Rules

- Format family: `float<exp: E, man: M, sub: keep | flush, inf: yes | no, nan: yes | no | one>`. `f32 f64 f16 bf16 e4m3` are instances. The profile marks each `hard | soft | none`; hard lowers to the FPU, soft to one generic routine monomorphized per format. A `soft` format's routines have no data-dependent loop, and the architecture profile states each one's cycle interval; the RTA charges the interval's upper end per call and the report prints `softfloat: n calls x <op> at <hi>`. The rounding mode is not global state: a directed-rounding word lowers to a soft routine or to a save, set and restore of the mode inside one masked step, charged like an `atomic` body.
- **Value classes**: normal, subnormal, zero(signed), inf(signed), nan. `f32` means *finite* and is restricted and totally ordered. `f32 | inf`, `f32 | nan` widen it. `ieee f32` is every class and plain-bit; raw bytes, DMA and C interop use it. Out of `ieee f32`: `try raw.to(f32, .check)` or `match raw { .finite(v) => .., .inf(s) => .., .nan => .. }`.
- **Ranges.** A float or fixed type may carry a range, written `T in a..=b` on a parameter, field, `var`, `static` or calibration entry (`x: f32 in 0..=1e6`); it is the float form of `int<lo..=hi>`: the engine uses it for the class and domain rules below, a store into it is checked like any narrowing (`.to(T in a..=b, .sat)` or `try .. .check`), and a bare `f32` is `f32 in -max..=max`.
- The result class is computed from operand ranges: possible overflow gives `| inf`; `sqrt` of a possibly-negative gives `| nan`; a float divisor whose range contains 0 widens the result (`| inf`, and `| nan` when the dividend's range also contains 0; the domain rule below); `Q45301 divisor_may_be_zero` is the integer and fixed-point rule only (3.1). Storing a widened class into `f32` requires `.to(f32, inf: .sat, nan: v)`, `try .check`, or a refining `match`.
- **Partial-math domains.** Every partial function of `std.math` carries a domain obligation, proved by the interval engine (section 11) at the call; where it is not proved, the call returns the widened class (`| nan`, or `| inf` for a pole) instead: `sqrt(x)` needs `x >= 0`; `acos(x)` and `asin(x)` need `x in -1..=1`; `log(x)` needs `x > 0`; `atan2(y, x)` needs `y` and `x` not both 0; `x / y` needs `y != 0`; `normalize(v)` needs `norm(v) >= eps`; `pinv(A)` needs `cond(A) <= k`. In v0 `pinv` always returns the widened class: the regolith producer that proves `cond(A) <= k` is v0.5. Evidence: [A] PX4@c2f785d2c (a dot product rounded above 1 and `acosf` gave NaN), [A] ArduPilot@058ac03c (`asin` out of range from a non-orthonormal matrix), [A] ArduPilot@99619ec9 (division by a near-zero norm), [A] PX4@9a0e5ab7f (`geninv` of a near-singular matrix gave gains about 2000x).
- `clamp(x, lo, hi)` requires `lo <= hi` proved; otherwise it is `Q25409 clamp_bounds_unproved`. Evidence: [A] PX4@f63f2343f.
- **Trust boundary.** Every `ieee f32` entering from a port, a bus or a DMA buffer passes `.to(f32, .check)` (or a refining `match`) before it reaches a `static` update (10.2); a path that carries an unchecked value into a `static` is `Q25508 nonfinite_into_state`. Rationale: a stateful filter turns one transient NaN into a latched one ([A] PX4@7902349f7). A `static` declares the value it takes if it would become non-finite with the reaction `on .nonfinite -> ..` on its declaration (10.2).
- **Range checks on a NaN-carrying class.** A range check written `not (x in lo..=hi)` on `f32 | nan` is `Q25509 nan_passes_range`: NaN fails every comparison, so the negated range test lets it through; write a `match` with an explicit `.nan` arm. Evidence: [A] ArduPilot@e08bc399 (a NaN heading passed the range check).
- **Non-finite as a `refines` obligation.** That no `state` becomes non-finite is an obligation of the release relation (qz s35, CANON K34). Fixed point meets it by type. For `f32` it is a monitor obligation closed at `sim`: the `host` backend arms the FE_INVALID trap, as ArduPilot SITL does ([A] ArduPilot@058ac03c), and the residual `num` term is retired at `twin`.
- **Rounding**: `+ - * /` round to nearest-even (overflow to inf, class widened unless provably finite); `+| -| *| /|` saturate to max finite; `+! -! *! /!` are exact (compile error unless provably exact). Directed rounding and widening are words: `a.add(b, .toward_pos)`, `.toward_neg`, `.widen` (compute in the next format). `fma(a, b, c)`. Compound `+|=` etc. **(The symbols `+^ +_ +:` are removed: rare, and `+_` collided with identifiers.)**
- No implicit int/float or float/float conversion (`Q25502 implicit_int_float_conversion` and `R25503 float_class_crossing`). `int.to(f32)` needs a rounding word unless the interval fits the mantissa. Float to int: `x.to(T, rounding, range)`, only from a *finite* class.
- `== !=` on floats is `R25506 float_equality`. Comparison spellings in section 10.
- **Error tracking**: every float value carries a static rounding-error bound `x.ferr` from the affine engine (section 11); `require ferr_ok: x.ferr <= 4ulp;`; `qz explain ferr x` names the dominant operation. `.ferr` is an analysis annotation, not part of the type: it does not make a comparison three-valued (10.1); it is used by the `==` family (`x in y +/- auto`), by `const assert`, and by stores that bound it (`rot3`'s orthonormality, 14.3). A measurement or tolerance bound is the type-level `+/- e` (10.1), spelled `.err`.
- Subnormals: on `sub: flush` formats a range reaching below min-normal that feeds a divisor or comparison is an error. On FPUs where subnormal arithmetic is slow (a profile fact), a loop body whose range reaches subnormals is `Q25501 float_subnormal_in_budgeted_loop` under a budget unless `flush` is chosen.
- Library: `sum.kahan()`, exact accumulator, `posit<n, es>` as library formats.
- Strict IEEE; no contraction unless `#[fast_math]`. `fpu` and `softfloat` are effects.
- **Elementary functions on the target (decision N14-Q216).** Membership, typing and the compile-time enclosures of `sqrt exp ln sin cos tan atan atan2 asin acos`, `pow(x, p/q)` and `root(x, n)` are lithos 4.3 and 4.7; this item is their device form. A power is the call `pow(x, e)`; `^` is bitwise xor (lithos 3.2, decision N14-L400). Domain obligations added to the list above, same rule: `tan(a)` needs no pole in `a`'s range (else `| inf`); `pow(x, p/q)` with a non-integer exponent needs `x >= 0`, and `x > 0` when the exponent is negative (else `| nan`); the odd root of a negative is `root(x, n)`, `n` an odd integer literal. On a compile-time value the unproved case is `R25414 operand_outside_domain`.
  - *Default.* Every device elementary function is a first-party `std.math` kernel whose error bound the regolith kernel proves. The same C runs on `host`, so its observables may stay lowering-invariant (28.1). No target `libm` is linked (27.1).
  - *Intrinsic.* On a `hard` format `sqrt` lowers to the FPU instruction only where the architecture profile states `fpu.sqrt: ieee` with a `source`; its 0.5 ulp bound is then a sourced A1b fact, not a kernel proof. Without the fact the std kernel is used. No other function has an intrinsic form in v0. A peripheral or ROM implementation is v0.5 and opt-in (14.5); `periph` and `rom` are reserved in the `elem` row only.
  - *Record.* `fp_env` carries, in place of the single `libm`, `elem: [{ fn, impl: law(<pkg@hash>) | intrinsic(<arch fact>) | libm(<id@hash>), bound: <ulp or absolute>, domain, basis: proved | sourced | measured | estimated | assumed }]`, one row per elementary function the image calls (lithos 4.2, CANON K19; `law` is the std kernel). A called function with no row is `T50805 lowering_field_missing`. `.ferr` reads `bound`. The row is a leaf of every claim that reads the result, so no such claim is graded above the row's `basis`. `impl: libm` occurs only for a function of a foreign object linked under 41.10a, and its `basis` is `assumed` unless a sourced or measured row states the bound.
  - *Measured basis.* An exhaustive on-target sweep (every input; the test image keeps the largest difference from the std kernel, its argument and the largest cycle count) gives a `.shop_measured` package row keyed to part, silicon revision and ROM revision, inside `expires:`. Its `basis` is `measured`, never `proved`; it rests on A1b and the report says so. A sampled sweep is `estimated`; an authored number is `assumed`. What a `measured` leaf may close is lithos 2.4.3, unchanged.

## 9.2 Cards

**B9.1 -- `x == NAN`.** MarlinFirmware/Marlin@2031fb91 (2017): `measured_z == NAN` always false, failed probes treated as valid. [I-9]

C: `if (measured_z == NAN) { probe_failed(); }`
Quartzite, naive: `if measured_z == nan { }` -- `R25506 float_equality: float '==' (stage 2)`; and `measured_z: f32` has no NaN class, so the failure is a typed outcome at the probe:
```quartzite
let z = probe.measure() catch { probe_failed(); return; };      // f32!ProbeFailed
mesh[i] = z;                                                     // a NaN cannot get here
```
C, correct: `if (isnan(measured_z)) { probe_failed(); }`
Why: the C fix holds only if every consumer remembers `isnan`; Marlin's mesh had several. A NaN in the mesh is unrepresentable; the comparison that was the bug cannot be written.

**B9.2 -- hardware float in an ISR.** MarlinFirmware/Marlin@b0d621d8 (2022, ESP32), zephyr@cbb7ef55 (2019).

C: `void IRAM_ATTR adc_isr() { mv = raw * 1023.0f / VREF / 1000.0f; }`
Quartzite, naive: `fn adc_done(..) inside interrupt { mv = raw * 1023.0 / vref / 1000.0; }` -- `Q34005 effect_fpu_in_interrupt_unsaved: effect 'fpu' in interrupt context; runtime declares fpu: save_in_isr(false) (stage 3)`.
Quartzite, correct: integer only in the handler, float in a task; or the sensor `map` in `counts` with a fixed-point divider, which section 12 does by default.
C, correct (Marlin): `typedef double isr_float_t;` and a comment.
Why: `fpu` is inferred two functions deep; the policy is in the `runtime` block, not folklore.

**B9.3 -- float to int with a NaN or an overflow in it.** iNavFlight/inav@69f65706 (2026), ArduPilot@749a817e, PX4@61f7470e.

C: `gps.hdop = (uint16_t)(aux->hdop * 100.0f);     // NaN -> 0 on ARM, UB per C; > 655.35 wraps`
Quartzite, naive: `gps.hdop = aux.hdop * 100;` with `aux.hdop: ieee f32` -- `Q25502 implicit_int_float_conversion`, then `R25502 float_class_implicit: ieee f32 has classes inf|nan; .check or match; range not proven: add .sat`.
Quartzite, correct:
```quartzite
gps.hdop = match aux.hdop {
    .finite(h)  => (h * 100).to(u16, .round, .sat),
    .inf | .nan => .unknown,                   // hdop: ?u16 or an enum with an unknown variant
}
```
C, correct (shipped): `if (!isnan(aux->hdop)) gps.hdop = constrain(aux->hdop * 100.0f, 0, UINT16_MAX); else gps.hdop = HDOP_UNKNOWN;`
Why: equal length; the Quartzite version is the only one that compiles, and "unknown" is a typed outcome the consumer must handle.

**B9.4 -- `abs()` on a float.** PX4@b21ad6af, @c9de2151, betaflight@c3fff1a5, ArduPilot@0612b9d1.

C: `if (abs(get_pitch_rad()) < radians(5)) ...    // abs(int): truncated to 0 or 1`
Quartzite: `if abs(pitch) < 5deg { }` -- one generic `abs`; `5deg` converts to `rad<f32>` at compile time.
Why: the `abs/fabs/fabsf/labs` dispatch is done by hand in C; four projects got it wrong tree-wide.

**B9.5 -- the double promotion that doubled the ISR.** *(Jones, Beningo on `-Wdouble-promotion`; keywords: double, 0.5 literal, softfloat, promotion.)*

C: `float y = x * 0.5;    // 0.5 is double: x promoted, computed in software double on a Cortex-M4F`
Quartzite: `let y = x * 0.5;` -- the literal is an untyped rational and takes `x`'s format; no promotion exists. A `budget { softfloat: 0 }` program cannot acquire a softfloat call by writing a literal.
Why: the class is removed by the literal rule rather than by a warning flag that must be turned on.

---
