# 8. Scaled numbers

## 8.1 Rules

- `fixed<iN, f>` and `fixed<uN, f>` have scale 2^-f; `fixed<iN | uN, dec: k>` has scale 10^-k. `q15`, `q31` aliases. These are the scales a type can name. An intermediate has any exact positive rational scale (decision N14-Q295): the unit of a quantity type is part of it (`mV<i16>` has scale 1/1000 in `V`); multiplying by an exact constant `p/q` in lowest terms multiplies the mantissa by `p` and divides the scale by `q`, and dividing by it does the reverse (`x / 24V` keeps the mantissa of `x` and has the scale of `x` over 24); such a value reaches a type by `.to(T, <rounding>)`: with the scale of `x` over the scale of `T` equal to `a/b` in lowest terms, the stored mantissa is `m * a` divided by `b` under the rounding word (`b = 1`: exact, no word; `b` a power of two: a rounding shift; else one division by the constant `b`).
- Same-scale add and subtract: exact (interval widens). Multiply: exact; mantissas multiply, scales multiply (`q15 * q15` is `fixed<i32, 30>`).
- Coarser scale needs a rounding word `.floor .ceil .trunc .round .round_even` (`R25009 fixed_precision_lost`; `.round` is nearest with ties away from zero, as `/~` is, and `.round_even` ties to even; `.round_half_up` is removed (its tie rule was never stated), `Q20309 spelling_round_half_up`, with `.round` as a suggestion that `lithos fmt` never applies, since a negative tie changes), then a range word if the interval does not fit: `.to(q15, .round, .sat)`. Finer scale (`.to(scale)`) is exact.
- Mixed runtime scales in one operation: `Q25505 fixed_scales_mixed`. A literal into fixed that is not exact is `R25009 fixed_precision_lost` (2.3); the rounding is written, `0.1.to(q15, .round)`. The same holds for a constant that is not exact (7.1): `sqrt(3)` and `1 / sqrt(3)` enter runtime arithmetic only through `.to(T, <rounding>)`, which stores the correctly rounded value (decided by integer comparison for a rational times the square root of a rational), and are `R25009 fixed_precision_lost` as a bare operand (decision N14-Q295).
- Division: `a.div(b, .round, to: T)`; or `/_ /^ /~` when the target scale is the dividend's. A bare `/` by an exact constant is neither: it is exact and changes only the scale (3.1). A bare `/` by a runtime divisor is `Q25304 int_runtime_slash`.
- Accumulation: `sum` over `fixed<iN, f>` has type `fixed<int<..>, f>` wide enough for `len` terms. A sum or difference of products of `fixed` values is the same accumulation (14.5): each product and the sum are exact in a type as wide as the interval needs, and the one narrowing the expression writes rounds and ranges it, `(a * c + b * s).to(A<fixed<i16, 11>>, .round, .sat)` (decision N14-Q297).
- `pct<uN>` is an alias over this family, not a second arithmetic (N14-L491, N14-L492): scale 10^-(k+2) of one with `100% = 100*10^k` counts (`pct<u16>`: `100% = 10000`), valid only where `100%` fits the width (`Q25511 pct_width_invalid`). `pct<uN>` is a distinct type from every `fixed` of any scale, `fixed<uN, dec: k>` of equal scale included: the two never mix without `.to(T)` (`Q25516 pct_beside_fixed`), because a bare fixed number beside a percent is what `Q25512` refuses; `.to` between them is exact at equal scale (no rounding word), and follows the scale rules between unequal scales (N14-L572). Every other rule above applies to it unchanged, beside `q15` and `q31` too; in this edition `pct<u8>` and `pct<u16>` are built; `.trunc` is a rounding word between decimal scales for a source whose mantissa interval is non-negative (there it is `.floor`: the same value and the same result interval; decisions N14-L584, N14-L642), and a source interval with a negative mantissa stored into a decimal scale with `.trunc` is refused `Q25517 pct_form_not_built` naming `.trunc` of a possibly negative value; the forms not built (`pct<u32>`, `pct<u64>`, signed `pct<iN>`, a `Duty3` of `pct` fields, `pid` over `pct`, `.wrap` on or from a decimal scale, on either side and at any scale pair) are refused `Q25517 pct_form_not_built` (decisions N14-L583, N14-L584, N14-L642), and an argument that is no standard integer width (`pct<u7>`, an odd width, a width that can never hold `100%`) is `Q25511 pct_width_invalid`; sqrt, sin, cos, quotient and remainder on a decimal scale are refused `not built` (N14-L429); the differences are the `%` literal (its written places are its type: `69%`, `69.0%`, `69.00%` are one value at three scales; a bare number beside a `pct` is `Q25512 pct_literal_unitless`), the percent diagnostics, and the width-derived default scale. A `%` literal bound by `let` has its written scale as a run-time scale: storing it into another scale follows the scale rules, not the constant rule (`let a = 69%;` into `pct<u16>` is `Q25505`, and `let a = 69.00%;` into `pct<u8>` is `R25009`, although 69 is exactly representable).
- `pct<u16, lo%..=hi%>` is `pct<u16>` with the interval `lo..=hi` (N14-L498), and `pct<u8, lo%..=hi%>` is `pct<u8>` (one count is 1%, `100% = 100`, range `0%..=255%`; N14-L506) with its own: the bounds are percent literals on the step of the width (0.01% for `u16`, 1% for `u8`) inside the width's range, else `Q25514 pct_range_invalid`; `Duty` is the std alias of `pct<u16, 0%..=100%>`. Equal scales store by interval (accepted, or `R25001 narrowing_without_mode`); a finer source is `R25009 fixed_precision_lost`, a coarser one `Q25505 fixed_scales_mixed`; every result interval is computed. A plain `Pwm` takes a run-time decimal or binary fixed duty only when its exact interval is inside `0%..=max` (`Q25513 duty_out_of_range`; decisions N14-L580, N14-L582); `.to(Duty, .round, .sat)` clamps by construction, and for a binary fixed duty `.to(fixed<int<0..=2^f>, f>, .round, .sat)` does (`fixed<int<0..=8192>, 13>` is `0..=1`). A shared-object field of type `pct<u8>`, `pct<u16>` or ranged takes a constant initial value (a literal or a `const`, no arithmetic), exact at the field's scale: `R25009 fixed_precision_lost` off the step, `R25001 narrowing_without_mode` outside the interval, `Q25512 pct_literal_unitless` for a bare number (decision N14-L585); a `pct` `const` used as that initial value follows the store rule of this section: a literal states its value and a typed `const` states its scale, so a finer source is `R25009 fixed_precision_lost`, a coarser one `Q25505 fixed_scales_mixed` and a `fixed` one `Q25516 pct_beside_fixed` (decision N14-L643).
- Products and sums of the `pct<u8>` family (N14-L506; decision N14-L576). (a) `pct<u8> * pct<u8>` has scale 10^-4 and interval `0..65025` (`0%..=650.25%`), which fits the scale and the width of `pct<u16>`, so `a * b` into `pct<u16>` is exact. (b) `pct<u8> * pct<u16>` has scale 10^-6 and interval `0..16_711_425`, which fits `u32`; it is built. (c) `pct<u8> + pct<u8>` has interval `0%..=510%`: stored into `pct<u8>` it is `R25001 narrowing_without_mode`, into `pct<u16>` it is `Q25505`. (d) A signed source stored into `pct<u8>` with `.sat` clamps to `0%..=255%`, not to `0%..=100%`: the clamp to `Duty` needs a second `.to(Duty, ..)`.
- Fixed-point storage: `sq<m, n>` and `uq<m, n>` (lithos 3.5; width `w = m + n <= 64`) have a value-level meaning independent of storage: the integer of `w` bits, two's complement for `sq`, scaled by `2^-n`. An unpacked slot (a local that spills, a shared-object field, an array element, a task argument, an ABI argument or result) is the smallest of 8, 16, 32, 64 bits that holds `w`, right-aligned, with size and alignment equal to that container, in the architecture's `byte_order`. The bits above `w` are the sign bit copied for `sq` and zero for `uq` in every stored value (canonical form), so `sq<3, 12>` is a 16-bit slot whose bit 15 equals bit 14, range `-4..=4-2^-12`. A packed layout field or a register field is exactly `w` bits and is extended on read by the declared type (sign for `sq`, zero for `uq`); a write truncates nothing, since the value already fits. Register or memory bits entering as `bits<k>`, an integer or a byte array become an `sq` or `uq` only by `T.from_bits(x)` with `k == w` (or the container width, whose upper bits are then checked canonical, else a run-time `.check` failure), never by a bare store, which is refused. Fabric (galena) has no container; see galena 6.2.
- Part profiles declare register fields as `fixed<iN, f>`; the conversion rule is what makes `imu.gyro.read()` return a typed quantity (section 12.3).
- Rounding mode is part of the type's store: `.trunc` (toward zero) and `.floor` (toward -inf) are different words because they are different filters: two's-complement floor truncation adds a DC bias and sustains limit cycles where magnitude truncation does not (section 34.4).

## 8.2 Cards

**B8.1 -- the accumulator in the element width.** ARM-software/CMSIS-DSP@d2b8728b (2022), FastLED@15393b83.

C:
```c
q15_t sum = 0;
for (i = 0; i < n; i++) sum += src[i];       // wraps after a few hundred samples
```
Quartzite, naive: `var sum: q15 = 0; for s in src { sum += s; }` -- `Q27202 decision_compound_assign_mode_missing: sum += s: sum has no store mode and policy.int.compound_assign is unset`; a program that writes `int.compound_assign: trap` gets a counted trap site that panics at the first overflow, and under `budget { panic_sites: 0 }` (the `release` variant) that is `Q25003 store_trap_under_zero_panic_budget: store of sum + s: fixed<int<-65_536..=65_534>, 15> into q15 without mode (stage 2)`.

Quartzite, correct:
```quartzite
let sum = src.sum();                          // fixed<int<..>, 15>, exact; width from len
let avg = sum.div(src.len, .round, to: q15);
```
C, correct (shipped): `q63_t sum = 0; ...`

Why: C picks a width by hand (`q63_t` is overkill for 16 elements and wrong for 2^48). The width is computed from `len`'s interval; a too-long array gives `R25101 intermediate_over_64` instead of a wrap.

**B8.2 -- the shift that is the format.** zephyr@fdd6b088 (2026-08-20): a Q31 encoded with `value << shift` instead of `<< (31 - shift)`.

C: `val->val1 = raw << shift;`
Quartzite, naive: `let q: q31 = raw << shift;` -- `Q25505 fixed_scales_mixed: raw: fixed<i16, 7> and q31 have different scales; shifting does not change scale. Write raw.to(q31) (stage 2)`.
Quartzite, correct: `let q = raw.to(q31);`
C, correct: `val->val1 = (int32_t)raw << (31 - 7);`
Why: the scale is a comment in C and the shift is derived by hand. The part profile declares the field `fixed<i16, 7>`; the conversion is `.to`.

**B8.3 -- `(int16_t)(x * 32700 / 2048 + 0.5)`.** ArduPilot@e293c65e (2016), Smoothieware@338beb48, Marlin@d5bc5547.

C: `out.x = (int16_t)(in.x * 32700 / 2048 + 0.5f);`
Quartzite, naive: `let out_x: i16 = in_x * 32_700 / 2048 + 0.5;` -- `Q25502 implicit_int_float_conversion: implicit float -> int (stage 2)`.
Quartzite, correct: `let out_x = (in_x * 32_700 / 2048).to(i16, .round, .sat);`
C, correct: `out.x = constrain_int16(roundf(in.x * 32700.0f / 2048.0f), INT16_MIN, INT16_MAX);`
Why: `.round, .sat` replace `roundf` and `constrain` and cannot be omitted. The naive version is three characters shorter than the correct one and does not compile.

**B8.4 -- the Patriot clock.** [I-4] GAO IMTEC-92-26: time in tenths of a second stored in a 24-bit fixed-point register; 0.1 is not representable in binary; the truncation accumulated to 0.34 s after 100 hours and the range gate missed.

C: `float t = ticks * 0.1f;   /* 0.1 truncated to 24 bits */`
Quartzite, naive: `let t: s<fixed<i24, 20>> = ticks.to(s<fixed<i24, 20>>, .trunc);` -- the tick period 0.1 s is not exact in the target format: `R25009 fixed_precision_lost: 0.1 is not exact in fixed<i24, 20>; write .round or change the format`, and the resulting `.ferr` is a static bound the engine carries into every equality and `require`.
Quartzite, correct: time stays in ticks; the conversion to seconds happens once at the display, with its error bound printed.
C, correct: integer ticks everywhere, convert at the edge.
Why: the bug is a type confusion (time as a decimal float) plus an unbounded accumulation of a bounded error; the type forbids the first and the engine bounds the second.

---

