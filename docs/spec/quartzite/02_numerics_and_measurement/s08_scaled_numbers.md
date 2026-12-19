# 8. Scaled numbers

## 8.1 Rules

- `sq<m, n>` and `uq<m, n>` have scale 2^-n (the retired binary spellings map by `m = N - f`: `fixed<iN, f>` is `sq<N-f, f>`, `fixed<uN, f>` is `uq<N-f, f>`, `q15` is `sq<1,15>`; decision N14-L766); `fixed<iN | uN, dec: k>` has scale 10^-k. `q15`, `q31` aliases. These are the scales a type can name. An intermediate has any exact positive rational scale (decision N14-Q295): the unit of a quantity type is part of it (`mV<i16>` has scale 1/1000 in `V`); multiplying by an exact constant `p/q` in lowest terms multiplies the mantissa by `p` and divides the scale by `q`, and dividing by it does the reverse (`x / 24V` keeps the mantissa of `x` and has the scale of `x` over 24); such a value reaches a type by `.to(T, <rounding>)`: with the scale of `x` over the scale of `T` equal to `a/b` in lowest terms, the stored mantissa is `m * a` divided by `b` under the rounding word (`b = 1`: exact, no word; `b` a power of two: a rounding shift; else one division by the constant `b`).
- Same-scale add and subtract: exact (interval widens). Multiply: exact; mantissas multiply, scales multiply (`q15 * q15` is `sq<2, 30>`).
- Coarser scale needs a rounding word `.floor .ceil .trunc .round .round_even` (`R25009 fixed_precision_lost`; `.round` is nearest with ties away from zero, as `/~` is, and `.round_even` ties to even; `.round_half_up` is removed (its tie rule was never stated), `Q20309 spelling_round_half_up`, with `.round` as a suggestion that `lithos fmt` never applies, since a negative tie changes), then a range word if the interval does not fit: `.to(q15, .round, .sat)`. Finer scale (`.to(scale)`) is exact.
- Mixed runtime scales in one operation: `Q25505 fixed_scales_mixed`. A literal into fixed that is not exact is `R25009 fixed_precision_lost` (2.3); the rounding is written, `0.1.to(q15, .round)`. The same holds for a constant that is not exact (7.1): `sqrt(3)` and `1 / sqrt(3)` enter runtime arithmetic only through `.to(T, <rounding>)`, which stores the correctly rounded value (decided by integer comparison for a rational times the square root of a rational), and are `R25009 fixed_precision_lost` as a bare operand (decision N14-Q295).
- Division: `a.div(b, .round, to: T)`; or `/_ /^ /~` when the target scale is the dividend's. A bare `/` by an exact constant is neither: it is exact and changes only the scale (3.1). A bare `/` by a runtime divisor is `Q25304 int_runtime_slash` for an integer, `sq`, `uq` or `fixed` dividend; a `pct` dividend by a divisor that is not a compile-time constant is `Q25517 pct_form_not_built` (decision N14-L786).
- Accumulation: `sum` over `sq<m, n>` is an unnamed intermediate of scale `2^-n` wide enough for `len` terms. A sum or difference of products of `fixed` values is the same accumulation (14.5): each product and the sum are exact in a type as wide as the interval needs, and the one narrowing the expression writes rounds and ranges it, `(a * c + b * s).to(A<sq<5, 11>>, .round, .sat)` (decision N14-Q297).
- `pct<uN>` is an alias over this family, not a second arithmetic (N14-L491, N14-L492): scale 10^-(k+2) of one with `100% = 100*10^k` counts (`pct<u16>`: `100% = 10000`), valid only where `100%` fits the width (`Q25511 pct_width_invalid`); the scale of every width is the one formula of 8.1.1 (decision N14-L758).
  - Distinct type: `pct<uN>` is a distinct type from every `fixed` of any scale, `fixed<uN, dec: k>` of equal scale included: the two never mix without `.to(T)` (`Q25516 pct_beside_fixed`), because a bare fixed number beside a percent is what `Q25512 pct_literal_unitless` refuses; `.to` between them is exact at equal scale (no rounding word), and follows the scale rules between unequal scales (N14-L572).
  - Built: every other rule above applies to it unchanged, beside `q15` and `q31` too; in this edition `pct<u8>` and `pct<u16>` are built; `.trunc` is a rounding word between decimal scales for a source whose mantissa interval is non-negative (there it is `.floor`: the same value and the same result interval; decisions N14-L584, N14-L642), and a source interval with a negative mantissa stored into a decimal scale with `.trunc` is refused `Q25517 pct_form_not_built` naming `.trunc` of a possibly negative value.
  - Not built: the forms not built (`pct<u32>`, `pct<u64>`, signed `pct<iN>`, a `Duty3` of `pct` fields, `pid` over `pct`, `.wrap` on or from a decimal scale, on either side and at any scale pair, a `%` literal of more than 4 written places) are refused `Q25517 pct_form_not_built` (decisions N14-L583, N14-L584, N14-L642), and an argument that is no standard integer width (`pct<u7>`, an odd width, a width that can never hold `100%`) is `Q25511 pct_width_invalid`.
  - Also not built: sqrt, sin, cos, quotient and remainder on a decimal scale are refused `Q25517 pct_form_not_built` (N14-L429, N14-L767).
  - Differences from a plain fixed number: the `%` literal (its written places are its type: `69%`, `69.0%`, `69.00%` are one value at three scales; a bare number beside a `pct` is `Q25512 pct_literal_unitless`), the percent diagnostics, and the width-derived default scale.
  - The `let` trap: a `%` literal bound by `let` has its written scale as a run-time scale: storing it into another scale follows the scale rules, not the constant rule (`let a = 69%;` into `pct<u16>` is `Q25505 fixed_scales_mixed`, and `let a = 69.00%;` into `pct<u8>` is `Q25505 fixed_scales_mixed` too: a store never changes a scale, and a `let` fixes the scale written, here 10^-4; decision N14-L770).
- `pct<u16, lo%..=hi%>` is `pct<u16>` with the interval `lo..=hi` (N14-L498), and `pct<u8, lo%..=hi%>` is `pct<u8>` (one count is 1%, `100% = 100`, range `0%..=255%`; N14-L506) with its own: the bounds are percent literals on the step of the width (0.01% for `u16`, 1% for `u8`) inside the width's range, else `Q25514 pct_range_invalid`; `Duty` is the std alias of `pct<u16, 0%..=100%>`. Equal scales store by interval (accepted, or `R25001 narrowing_without_mode`); a store never changes a scale, so a stored value of the other scale, finer or coarser, is `Q25505 fixed_scales_mixed` (decision N14-L770); `R25009 fixed_precision_lost` at a store is only for a `%` literal (or a literal alias) with more written places than the target (the literal table below); every result interval is computed. A plain `Pwm` takes a run-time decimal or binary fixed duty only when its exact interval is inside `0%..=max` (`Q25513 duty_out_of_range`; decisions N14-L580, N14-L582); `.to(Duty, .round, .sat)` clamps by construction, and for a binary fixed duty `.to(uq<1, f, 0..=1>, .round, .sat)` does (a target may carry an interval, `sq<m, n, lo..=hi>` or `uq<m, n, lo..=hi>`, bounds exact multiples of `2^-n` inside the range, else `Q25521 fixed_range_invalid`; decision N14-L764). A shared-object field of type `pct<u8>`, `pct<u16>` or ranged takes a constant initial value (a literal or a `const`, no arithmetic), exact at the field's scale: `R25009 fixed_precision_lost` off the step, `R25001 narrowing_without_mode` outside the interval, `Q25512 pct_literal_unitless` for a bare number (decision N14-L585); a `pct` `const` used as that initial value follows the store rule of this section: a literal states its value and a typed `const` states its scale, so a typed `const` of the other scale, finer or coarser, is `Q25505 fixed_scales_mixed` (an untyped literal alias with more places than the target is `R25009 fixed_precision_lost`) and a `fixed` one `Q25516 pct_beside_fixed` (decision N14-L643).
- Products and sums of the `pct<u8>` family (N14-L506; decision N14-L576). (a) `pct<u8> * pct<u8>` has scale 10^-4 and interval `0..65025` (`0%..=650.25%`), which fits the scale and the width of `pct<u16>`, so `a * b` into `pct<u16>` is exact. (b) `pct<u8> * pct<u16>` has scale 10^-6 and interval `0..16_711_425`, which fits `u32`; it is built. (c) `pct<u8> + pct<u8>` has interval `0%..=510%`: stored into `pct<u8>` it is `R25001 narrowing_without_mode`, into `pct<u16>` it is `Q25505 fixed_scales_mixed`. (d) A difference intermediate (an interval with `lo < 0`) stored into `pct<u8>` with `.sat` clamps to `0%..=255%`, not to `0%..=100%`: the clamp to `Duty` needs a second `.to(Duty, ..)`.
- Fixed-point storage: `sq<m, n>` and `uq<m, n>` (lithos 3.5; width `w = m + n <= 64`) have a value-level meaning independent of storage: the integer of `w` bits, two's complement for `sq`, scaled by `2^-n`. An unpacked slot (a local that spills, a shared-object field, an array element, a task argument, an ABI argument or result) is the smallest of 8, 16, 32, 64 bits that holds `w`, right-aligned, with size and alignment equal to that container, in the architecture's `byte_order`. The bits above `w` are the sign bit copied for `sq` and zero for `uq` in every stored value (canonical form), so `sq<3, 12>` is a 16-bit slot whose bit 15 equals bit 14, range `-4..=4-2^-12`. A packed layout field or a register field is exactly `w` bits and is extended on read by the declared type (sign for `sq`, zero for `uq`); a write truncates nothing, since the value already fits. Register or memory bits entering as `bits<k>`, an integer or a byte array become an `sq` or `uq` only by `T.from_bits(x)` with `k == w` (or the container width, whose upper bits are then checked canonical, else a run-time `.check` failure), never by a bare store, which is refused. Fabric (galena) has no container; see galena 6.2.
- Part profiles declare register fields as `sq<N-f, f>` or `uq<N-f, f>`; the conversion rule is what makes `imu.gyro.read()` return a typed quantity (section 12.3).
- Rounding mode is part of the type's store: `.trunc` (toward zero) and `.floor` (toward -inf) are different words because they are different filters: two's-complement floor truncation adds a DC bias and sustains limit cycles where magnitude truncation does not (section 34.4).

### 8.1.1 Width, pairing and literal tables

Policy (decisions N14-L760, N14-L762): a store, compare, sum or `min`/`max` never changes a scale; widen with `.to` (exact in that direction, no rounding word). Integer widening is silent only because every integer has scale 1. A message that refuses a mixed scale names the `.to` that aligns it.

**Check order at one site (decisions N14-L770, N14-L781, N14-L783, N14-L786).** One diagnostic per site, every site checked. A site is one operator, store, constructor (`Duty3(..)` and `duty([x, y, z])` are one site), `.to`, call (including a call argument and an n-ary `min` or `max`), port write, written type or literal; it reports the first code of the table below that it violates and no other. An n-ary `min` or `max` is an anchored left fold, `min(min(a, b), c)`, each fold step a site; a `Duty3` constructor names the first faulty field in channel order a, b, c. The sites of a file are visited in evaluation order (inner before outer, left to right), so each faulty site reports once and the report order is fixed. A refused sub-expression has the error type: an O, S, W or X step, W0 and X3 included, at an enclosing site absorbs it (the operand is not checked against codes that depend on it, no cascade code is added, and the build is refused through the sub-site); a T step never absorbs it, since a T step judges only what is written at its own site. Every stage-2 code that can fire at one site has a step in the table, so no site is accepted for want of a row.

| Phase | Step | Code | Fault |
|---|---|---|---|
| type formation | T0 | `Q25517 pct_form_not_built` | a `%` literal of more than 4 written places (before any other fault) |
| type formation | T1 | `Q25511 pct_width_invalid` | a `pct` width that is no standard width (`pct<u5>`, `pct<u7>`, `pct<i7>`, `pct<f32>`) |
| type formation | T2 | `Q25517 pct_form_not_built` | a valid `pct` form that is not built (`pct<u32>`, signed `pct`); a `Duty3` with any `pct` field, judged at the constructor site once its field types are known |
| type formation | T3 | `Q25514 pct_range_invalid` | an empty, off-step or past-the-width `pct` interval |
| type formation | T4 | `R10201 syntax_unexpected` | a fixed type written with no `sq` or `uq` spelling: `m < 1` (`sq`), `m < 0` (`uq`), `n < 0`, `w < 1`, `fixed<iN, f>` with `f >= N` |
| type formation | T5 | `R25223 fixed_width_over_64` | `sq` or `uq` wider than 64 bits |
| type formation | T6 | `Q25521 fixed_range_invalid` | a ranged `sq` or `uq` target that is empty, past the width or off the step |
| type formation | T7 | `Q25522 duty3_field_invalid` | a `Duty3` constructor with a field missing, repeated or unknown, judged once its field types are known |
| type formation | T8 | `Q20309 spelling_round_half_up` | a written `.round_half_up` token (lexical; a T1 to T7 fault at the same site is reported first) |
| operand class | O1 | `Q25517 pct_form_not_built` | every `Q25517` operator or method form of the pct table and of CODES (`/` by a divisor that is not a compile-time constant, `/` by a `pct`, `%`, unary minus, `abs`, wrapping or saturating, `.to` between a `pct` and an integer, float or quantity, `.wrap`, `.trap`, `.check`, `.trunc` of a possibly negative source, sqrt, sin, cos, quotient and remainder on a decimal scale, `pid` over `pct`) |
| operand class | O2 | `Q25523 fixed_form_not_built` | an `sq` or `uq` operator form that is not built, or a decimal or non-fixed `Duty3` field (decision N14-L785) |
| operand class | O3 | `Q25520 pct_beside_quantity` | `pct` beside a `Band`, a quantity or a ratio constant |
| operand class | O4 | `Q25516 pct_beside_fixed` | `pct` beside a typed fixed value |
| operand class | O5 | `Q25512 pct_literal_unitless` | `pct` beside a bare integer, an untyped literal, constant or place, or such a number stored into a `pct` place (a lone bare number written to a port is X2) |
| operand class | O6 | `Q25502 implicit_int_float_conversion` | an integer beside `f32` |
| operand class | O7 | `Q25304 int_runtime_slash` | a bare `/` by a divisor that is not a compile-time constant, for an integer, `sq`, `uq` or `fixed` dividend |
| scale and sign | S1 | `Q25505 fixed_scales_mixed` | mixed fixed scales, including the store of a `P16` value into a `P8` place; operators, compare and stores, not `.to` |
| scale and sign | S2 | `Q25518 duty3_scale_out_of_range` | a `Duty3` of binary fields at one scale outside `2^-1..2^-30` (integer fields included) |
| scale and sign | S3 | `Q25519 fixed_sign_mixed` | an `sq` with a `uq`, also across `Duty3` fields |
| width and store | W0 | `Q27202 decision_compound_assign_mode_missing` | a compound assignment with no store mode and no `policy.int.compound_assign` |
| width and store | W1 | `R25222 fixed_raw_container` | a raw bits, integer or byte value stored into `sq` or `uq` without `from_bits` |
| width and store | W2 | `R25101 intermediate_over_64` | an exact intermediate wider than 64 bits |
| width and store | W3 | `R25009 fixed_precision_lost` | precision lost with no rounding word |
| width and store | W4 | `R25001 narrowing_without_mode` | narrowing with no range word |
| outcome | X1 | `Q25513 duty_out_of_range` | a duty not proven inside `0%..=max` |
| outcome | X2 | `R25218 bare_int_to_port` | a lone bare number written to a port, to `duty(..)` or as a `Duty3` field |
| outcome | X3 | `Q25003 store_trap_under_zero_panic_budget` | a store in `trap` mode counted against a `panic_sites: 0` budget |

O1 to O7 are checked pair by pair, left to right, and the first refused pair wins; for one pair O3 to O6 are exclusive (a quantity with a fixed first slot is `Q25520`, never `Q25516`), so their order matters only for `min`, `max` and a pair that carries both an operator-form fault and an operand fault (O1 and O2 win). O1 precedes O2: `.trunc` of a possibly negative `sq` source into a decimal scale and `.wrap` from a decimal scale carry `sq` or `uq`, so both codes can be earned by one site and O1 is reported. O7 follows O6 and precedes S1: a divide with a non-constant divisor has no value to mismatch, so the operator fault wins over a scale fault. W0 precedes W1: a store with no mode has no value to narrow. X3 follows X2: it needs the policy and the `panic_sites` budget, so it follows every value fault. `Q45301 divisor_may_be_zero` is a stage-4 rule, reported only for a file with no stage-2 refusal; a constant `/ 0` is `Q45301`. `T0` to `T8` apply to a type, token or literal written at the site, operand types being checked at their own declaration (a `Duty3` constructor judges T2 and T7 once its field types are known); T8 is lexical, and a T1 to T7 fault at the same `.to` site is reported first. The type-formation phase precedes `Q25505`. A lone bare number written to a port, `duty(..)` or a `Duty3` field is `R25218` at X2 and no earlier step fires for it (an untyped number has no scale and no interval, so S1 to S3, W and X1 skip it); O5 fires only with a `pct` operand in the pair or a `pct` target of the store, so `duty(0.375)` is `R25218`, `d + 5` and `duty(d + 5)` are `Q25512` at the `+` (decision N14-L787). The store of a `P16` value into a `P8` place is `Q25505` everywhere; `.to` from `P16` to `P8` keeps its `R25009` rounding-word requirement.

**Duty3 fields (decisions N14-L754, N14-L785).** The fields of a `Duty3` are checked at the constructor site in the order below, and the first faulty field in channel order a, b, c is named; one diagnostic.

| step | field fault | code |
|---|---|---|
| T2 | any `pct` field | `Q25517 pct_form_not_built` |
| T7 | a missing, repeated or unknown field | `Q25522 duty3_field_invalid` |
| field type | a decimal `fixed<iN, dec: k>` or `fixed<uN, dec: k>`, a quantity, a `Band`, a `bool` or any other type that is not an integer, `sq`, `uq` or legacy binary `fixed` | `Q25523 fixed_form_not_built` (the message says a decimal or non-fixed duty field is not built and names `.to` to a binary fixed) |
| field type | an `f32` field | `Q25502 implicit_int_float_conversion` |
| S1 | binary fields (an integer is scale `2^0`, `q15` is `2^-15`) at several scales | `Q25505 fixed_scales_mixed` (the message names the aligning `.to`) |
| S2 | fields at one scale `2^-f` with `f < 1` or `f > 30`, every integer field included | `Q25518 duty3_scale_out_of_range` (the message names `2^-1..2^-30` and the scale found, never a `.to`) |
| S3 | an `sq` field beside a `uq` field (legacy `fixed<iN, f>` is `sq`, `fixed<uN, f>` is `uq`) | `Q25519 fixed_sign_mixed` (the message names the `.to`) |
| X1 | a field whose exact interval is not inside `0%..=max` (exact rational compare, no rounded bound) | `Q25513 duty_out_of_range` |
| X2 | a bare number field | `R25218 bare_int_to_port` |

A bare number field skips S1 to X1.

**pct width and default scale (decision N14-L758).** Counts `M = 2^N - 1`; `k` is the largest integer with `100 * 10^k <= M`; the scale is `10^-(k+2)` and `100%` is `100 * 10^k` counts. A width with `M < 100` (`N <= 6`) cannot hold `100%`. Only `u8` and `u16` are built.

| N (bits) | k | scale | counts for 100% | verdict |
|---|---|---|---|---|
| 1..6 | none | none | cannot hold | `Q25511 pct_width_invalid` |
| 7 | 0 | 10^-2 | 100 | `Q25511 pct_width_invalid` |
| 8 (u8) | 0 | 10^-2 | 100 | **built** |
| 9 | 0 | 10^-2 | 100 | `Q25511 pct_width_invalid` |
| 10..13 | 1 | 10^-3 | 100*10^1 | `Q25511 pct_width_invalid` |
| 14..15 | 2 | 10^-4 | 100*10^2 | `Q25511 pct_width_invalid` |
| 16 (u16) | 2 | 10^-4 | 100*10^2 | **built** |
| 17..19 | 3 | 10^-5 | 100*10^3 | `Q25511 pct_width_invalid` |
| 20..23 | 4 | 10^-6 | 100*10^4 | `Q25511 pct_width_invalid` |
| 24..26 | 5 | 10^-7 | 100*10^5 | `Q25511 pct_width_invalid` |
| 27..29 | 6 | 10^-8 | 100*10^6 | `Q25511 pct_width_invalid` |
| 30..31 | 7 | 10^-9 | 100*10^7 | `Q25511 pct_width_invalid` |
| 32 (u32) | 7 | 10^-9 | 100*10^7 | `Q25517 pct_form_not_built` |
| 33 | 7 | 10^-9 | 100*10^7 | `Q25511 pct_width_invalid` |
| 34..36 | 8 | 10^-10 | 100*10^8 | `Q25511 pct_width_invalid` |
| 37..39 | 9 | 10^-11 | 100*10^9 | `Q25511 pct_width_invalid` |
| 40..43 | 10 | 10^-12 | 100*10^10 | `Q25511 pct_width_invalid` |
| 44..46 | 11 | 10^-13 | 100*10^11 | `Q25511 pct_width_invalid` |
| 47..49 | 12 | 10^-14 | 100*10^12 | `Q25511 pct_width_invalid` |
| 50..53 | 13 | 10^-15 | 100*10^13 | `Q25511 pct_width_invalid` |
| 54..56 | 14 | 10^-16 | 100*10^14 | `Q25511 pct_width_invalid` |
| 57..59 | 15 | 10^-17 | 100*10^15 | `Q25511 pct_width_invalid` |
| 60..63 | 16 | 10^-18 | 100*10^16 | `Q25511 pct_width_invalid` |
| 64 (u64) | 17 | 10^-19 | 100*10^17 | `Q25517 pct_form_not_built` |
| signed `i8 i16 i32 i64` (standard) | | | | `Q25517 pct_form_not_built` |
| non-standard signed (`i7`, `i24`), bare `pct`, `pct<>`, float, bool, a non-type, zero, N > 64 | | | | `Q25511 pct_width_invalid` |

**pct x pct.** Operand classes: P8 (`pct<u8>`, ranged `u8`, scale 10^-2) and P16 (`pct<u16>`, ranged `u16`, `Duty`, scale 10^-4); every cell holds for every kind of the class. A ranged operand contributes its own declared interval to a result, not the width's (`Duty` is `0..=10_000` counts); a plain `pct<u8>` or `pct<u16>` contributes the width's.

| op | P8 with P8 | P16 with P16 | P8 with P16 |
|---|---|---|---|
| `a + b` | intermediate at 10^-2, interval the sum (`pct<u8> + pct<u8>`: `0..=510`) | at 10^-4 (`pct<u16> + pct<u16>`: `0..=131_070`; `Duty + Duty`: `0..=20_000`) | `Q25505 fixed_scales_mixed` |
| `a - b` | intermediate, interval `lo_a-hi_b ..= hi_a-lo_b` (`-255..=255`), may be negative | same form (`-65_535..=65_535`) | `Q25505 fixed_scales_mixed` |
| `a * b` | at 10^-4, interval the corner products (`0..=65_025`) | at 10^-8 (`0..=4_294_836_225`; `Duty * Duty`: `0..=100_000_000`) | at 10^-6 (`pct<u8> * pct<u16>`: `0..=16_711_425`) |
| `a / b` (`b` a `pct` or not a compile-time constant), `a % b`, `+a`, `-a`, `abs(a)`, `+% -% +\| -\| *\|`, shifts, bitwise | `Q25517 pct_form_not_built` | `Q25517 pct_form_not_built` | `Q25517 pct_form_not_built` |
| compare | built, gives `bool` | built, gives `bool` | `Q25505 fixed_scales_mixed` |
| `min`, `max` | built; `min` has interval `min(lo_a, lo_b) ..= min(hi_a, hi_b)` and `max` has `max(lo_a, lo_b) ..= max(hi_a, hi_b)` | same | `Q25505 fixed_scales_mixed` |
| store without `.to` | by interval: accepted inside the target, else `R25001 narrowing_without_mode` | same | `Q25505 fixed_scales_mixed` either way (a store never changes a scale) |
| `.to` P8 to P16 | scale exact, no rounding word; a range word unless the rescaled source interval is inside the target interval, else `R25001 narrowing_without_mode` (plain `pct<u8>` into plain `pct<u16>` fits; `pct<u8>` into `Duty` needs one; `.exact` is accepted only when proved; decision N14-L769) | | |
| `.to` P8 to P8 or P16 to P16 (a ranged type from or to a plain one) | same scale: no rounding word; a range word unless the source interval is inside the target interval (`R25001 narrowing_without_mode`); `.sat` clamps | same | |
| `.to` P16 to P8 | rounding word required (`R25009 fixed_precision_lost`), range word required unless inside (`R25001 narrowing_without_mode`); `.sat` is the only range word built; `.wrap`, `.trap` and `.check` on a `pct` are `Q25517 pct_form_not_built` (decision N14-L771) | | |

A ratio constant (decision N14-L775) is a `const` whose initializer is a `%` literal or an arithmetic expression of `%` literals and exact integer constants (`const k = 2%;`, `const k = 2% + 3%;`); it is a pct literal alias, so beside a pct operand it follows the literal table, in a ratio position it keeps its exact rational value, and beside a quantity outside a ratio position it is `Q25520 pct_beside_quantity`. An untyped `const` whose initializer is a bare number is not one: `Q25512 pct_literal_unitless`.

Against other operands, one code per operand type (decisions N14-L761, N14-L768): a `pct` with a bare integer, an untyped number literal, or an untyped `const` or place (`const k = 0.5;`) is `Q25512 pct_literal_unitless`; with a typed `fixed` of any kind, binary or decimal, `Q25516 pct_beside_fixed`; with an `f32`, `Q25502 implicit_int_float_conversion`; with a `Band`, a quantity, a ratio constant or a typed dimensionless band outside a ratio position, `Q25520 pct_beside_quantity`. A quantity whose first slot is a `sq`, `uq` or `fixed` (`V<sq<3, 12>>`) is a quantity first: `Q25520 pct_beside_quantity`, never `Q25516 pct_beside_fixed`. A ratio position is one of: the tolerance after `+/-`, a `policy` field, a `window` field, `kill_min`, and the two arguments of `.rise(a%, b%)`; any other place whose declared type is a dimensionless band or rational is also one, and a place of any other type is not. `.to` between a `pct` and an integer, a float or a quantity is `Q25517 pct_form_not_built`. A `pct` times or divided by an exact integer constant is exact (scale unchanged or divided); divided by a constant zero `Q45301 divisor_may_be_zero` (stage 4); divided by a divisor that is not a compile-time constant, of any type, `Q25517 pct_form_not_built` (the message names `.to` a binary fixed, the division words there, and `.to` back), never `Q25304`; divided by a `pct` constant (`x / 2%`) `Q25517`. The `Pwm` duty admission by exact interval (`Q25513 duty_out_of_range`) is an interval admission performed by the port, not an operation that mixes two scales, so no scale code applies.

**sq and uq (decision N14-L762).** `n` is the fraction width. A sum, difference, compare, `min` or `max` needs one scale (equal `n`; widths may differ, `sq<3,12> + sq<8,12>` is an interval sum, no code); unequal `n` is `Q25505 fixed_scales_mixed`, whose message names, for each operand, the aligning type `.to(sq<m_a, max_n>)` (the integer bits `m` stay, only the fraction widens to `max_n`); when `m_a + max_n` is over 64 the message omits the `.to` and says to narrow the finer operand with a rounding word, and the aligned operation is never suggested over 64 bits (decision N14-L774). `*` is exact at any scales (scale `2^-(na+nb)`). A constant `/` is exact and changes only the scale; a runtime `/` is `Q25304 int_runtime_slash`. An `sq` with a `uq`, in any binary operation or a store with no `.to`, and unary minus or `abs` of a `uq`, is `Q25519 fixed_sign_mixed`; `.to(T)` is the crossing (`uq` to `sq` needs `m' >= m+1` or a range word; `sq` to `uq` needs a range word unless the interval is proved non-negative, else `R25001 narrowing_without_mode`). An unnamed `sq` or `uq` intermediate is an interval at a scale and is signed iff `lo < 0`; `uq - uq` is a signed interval (decision N14-L772). It keeps the sign origin of its leaves (`sq`-origin or `uq`-origin), and `Q25519` is decided on origin mismatch between named leaves and intermediates, so `(a - b) + c` and `a + c - b` agree and have the same interval. A `uq`-origin interval with `lo < 0` stored into a `uq` is `R25001 narrowing_without_mode`, and stored into an `sq` without `.to` is `Q25519 fixed_sign_mixed`; `.to` from an intermediate checks the interval, never the bounds of the origin type. `abs` of a `uq` is the identity and stays refused as a sign confusion (delete the call); unary minus of a `uq` needs `.to(sq)` first (decision N14-L773). `sq` or `uq` with a `pct` is `Q25516 pct_beside_fixed`. A result past 64 bits is `R25101 intermediate_over_64`. Unary plus is the identity; unary minus of an `sq` is an exact intermediate with the interval `-hi ..= -lo` (`-(-4..=3)` is `-3..=4`, which needs `sq<4, n>` to store: an intermediate is an interval, not a type), `abs` of an `sq` has the interval `0 ..= max(abs(lo), abs(hi))` when it spans zero and the folded interval otherwise; `min` and `max` of equal-scale operands take the interval forms of the pct table above. `*` of an `sq` or `uq` by a compile-time constant integer `c` is exact: the interval is `[lo*c, hi*c]` (reordered when `c < 0`) at the same scale `2^-n`; a constant has no sign kind, so no `Q25519` applies (decision N14-L768 amended by N14-L778). A run-time integer operand of `*` is `Q25523 fixed_form_not_built` (it would need a sign-kind ruling); a quantity with an `sq` or `uq` slot follows the same rule. `+`, `-`, compare, `min` and `max` of an `sq` or `uq` with an integer stay `Q25523 fixed_form_not_built` (the fix is a typed store of the constant, or `.to`). Refused in v0, and re-opened only by a new numbered decision: shifts, bitwise operators, the wrapping and saturating operators `+%`, `-%`, `+|`, `-|`, `*|`, remainder, and an `sq` or `uq` beside a `Band` or a quantity (other than the `*` above) are `Q25523 fixed_form_not_built`, and beside an `f32` `Q25502 implicit_int_float_conversion`; the message names the `.to` that states the intent. Galena aligns binary points silently and keeps `G22102 sign_mismatch` for sign (galena `uq - uq` gives an `sq`, `uq + uq` a `uq`, and `sq * int` is allowed for any integer; quartzite allows only a constant integer there); the porting rule: galena `a + b` with `na != nb` is quartzite `a.to(sq<ma, n>) + b.to(sq<mb, n>)` with `n = max(na, nb)` (galena 6.2). A rational-scale intermediate or stored value combines under `+ - compare min max` only with an operand of an equal exact scale in lowest terms, else `Q25505 fixed_scales_mixed` (decision N14-L763).

**Storage of `sq` and `uq` (decision N14-L764).** A width `w = m + n` over 64 is `R25223 fixed_width_over_64` (the lower bounds are those of lithos 3.5 and are unchanged: `m < 1` for an `sq`, `m < 0` for a `uq`, `n < 0` and `w < 1` are `R10201 syntax_unexpected`; `sq<1, 0>` is legal, 1 bit, `-1..=0`, and `uq<0, 16>` is legal, `0..=1-2^-16`; with more than one fault the order is `R10201 syntax_unexpected`, then `R25223 fixed_width_over_64`, then `Q25521 fixed_range_invalid`; decision N14-L768). The retired `fixed<iN, f>` with `f >= N` has no `sq` spelling (`m = N - f < 1` is `R10201 syntax_unexpected`); `fixed<uN, N>` is `uq<0, N>` and legal. Container slots are 8, 16, 32 and 64 bits, never 24, 40, 48 or 56. A raw byte array enters `from_bits` only at length 1, 2, 4 or 8, in the profile `byte_order`. `T.from_bits(x)` returns `T` when `k == w`, returns `?T` when `k` is the container width (empty if the upper bits are not canonical), and any other `k`, or a bare store of bits, an integer or bytes, is `R25222 fixed_raw_container`. `.wrap` is modulo `2^w`, then canonical extension to the container (a 15-bit wrap into a 16-bit slot wraps at 15). Worked pair: `sq<3, 12>` has `w = 15` in a 16-bit slot, bit 15 a copy of bit 14; `sq<4, 12>` has `w = 16`, no spare bit.

**The `%` literal (decision N14-L759).** A `%` literal with `p` written decimals has scale `10^-(p+2)` and is a point interval; it is the one literal that carries its written scale (a plain `0.25` into `q15` and `0.250` into `q15` are both silent). At a store, an initial value, an argument, or beside a pct operand, it is read at the target scale: `p` at most the places of the target (`pct<u8>` 0, `pct<u16>` 0..=2, a ranged one as its base) is exact and accepted, more written places is `R25009 fixed_precision_lost` whatever the value. In the table, R25009 fixed_precision_lost has two messages: `12.5%` into `pct<u8>` says it is not a multiple of 1%; `69.00%` into `pct<u8>` says the written scale 10^-4 is finer than 10^-2, the value is exact, write `69%`.

| literal | `pct<u8>` | `pct<u16>` | `Duty` | ranged | binary or decimal `fixed` | `f32` | integer |
|---|---|---|---|---|---|---|---|
| `69%` | accept | accept | accept | accept inside, else `R25001 narrowing_without_mode` | `Q25516 pct_beside_fixed` | `Q25502 implicit_int_float_conversion` | `Q25512 pct_literal_unitless` |
| `69.0%`, `69.00%` | `R25009 fixed_precision_lost` | accept | accept | as the base | `Q25516 pct_beside_fixed` | `Q25502 implicit_int_float_conversion` | `Q25512 pct_literal_unitless` |
| `0.5%` | `R25009 fixed_precision_lost` | accept (50 counts) | accept | as the base | | | |
| `2.005%` (3 places) | `R25009 fixed_precision_lost` | `R25009 fixed_precision_lost` | `R25009 fixed_precision_lost` | `R25009 fixed_precision_lost` | | | |
| `100%` | accept | accept | accept | per range | | | |
| `100.01%` | `R25009 fixed_precision_lost` | accept (10_001 counts) | `R25001 narrowing_without_mode` | `R25001 narrowing_without_mode` | | | |
| `-1%` | `R25001 narrowing_without_mode` | `R25001 narrowing_without_mode` | `R25001 narrowing_without_mode` | `R25001 narrowing_without_mode` | | | |
| `69` or `0.69` bare (beside or stored into a `pct`; a lone port-write argument is `R25218`) | `Q25512 pct_literal_unitless` | `Q25512 pct_literal_unitless` | `Q25512 pct_literal_unitless` | `Q25512 pct_literal_unitless` | | | |
| more than 4 places | `Q25517 pct_form_not_built` | `Q25517 pct_form_not_built` | `Q25517 pct_form_not_built` | `Q25517 pct_form_not_built` | | | |

`const x = 69%;` is a literal alias and each use follows the table; `const a: pct<u8> = 69%;` states its scale and stored into `pct<u16>` is `Q25505 fixed_scales_mixed`. `let a = 69%;` binds a run-time `pct<u8>` point value, `let a = 69.00%;` a `pct<u16>` point value; `let a = 69.0%;` (1, 3 or 4 places) has no pct width and is `Q25517 pct_form_not_built`, annotate it (`let a: pct<u16> = 69.0%;` is a store and accepted). `let a = 69%;` stored into `pct<u16>` is `Q25505 fixed_scales_mixed`, and `a.to(pct<u16>)` is exact.

Fault order for one `%` literal (decision N14-L776): more than 4 places is `Q25517 pct_form_not_built` before anything else; then precision, `R25009 fixed_precision_lost`, before range, `R25001 narrowing_without_mode` (so `100.01%` into `pct<u8>` is R25009, into `Duty` R25001). A value position off the step is `R25009`; a bound position (`pct<u8, lo%..=hi%>`, `Duty`-style ranges) off the step is `Q25514 pct_range_invalid` only, never R25009. Type formation reports `Q25511`, then `Q25517`, then `Q25514`; an empty or inverted range is `Q25514` (it is not an `R25001`).

**`%` by position.** In a place typed `pct`, or beside a pct operand, a `%` literal is a pct literal. After `+/-`, in a `policy`, `window`, `kill_min`, `.rise(a%, b%)` or another ratio position it is an exact dimensionless rational (`2% = 1/50`) of any decimals, never a width (decision N14-L672). Beside an `f32` it is `Q25502 implicit_int_float_conversion`, beside an integer `Q25512 pct_literal_unitless`, beside a `Band`, a quantity or a typed dimensionless band outside a ratio position `Q25520 pct_beside_quantity`; an untyped non-pct `const` or place is `Q25512 pct_literal_unitless` (the operand-type rule of the paragraph under the pct table).

## 8.2 Cards

**B8.1 -- the accumulator in the element width.** ARM-software/CMSIS-DSP@d2b8728b (2022), FastLED@15393b83.

C:
```c
q15_t sum = 0;
for (i = 0; i < n; i++) sum += src[i];       // wraps after a few hundred samples
```
Quartzite, naive: `var sum: q15 = 0; for s in src { sum += s; }` -- `Q27202 decision_compound_assign_mode_missing: sum += s: sum has no store mode and policy.int.compound_assign is unset`; a program that writes `int.compound_assign: trap` gets a counted trap site that panics at the first overflow, and under `budget { panic_sites: 0 }` (the `release` variant) that is `Q25003 store_trap_under_zero_panic_budget: store of sum + s: an intermediate of mantissa -65_536..=65_534 at 2^-15 into q15 without mode (stage 2)`.

Quartzite, correct:
```quartzite
let sum = src.sum();                          // intermediate at 2^-15, exact; width from len
let avg = sum.div(src.len, .round, to: q15);
```
C, correct (shipped): `q63_t sum = 0; ...`

Why: C picks a width by hand (`q63_t` is overkill for 16 elements and wrong for 2^48). The width is computed from `len`'s interval; a too-long array gives `R25101 intermediate_over_64` instead of a wrap.

**B8.2 -- the shift that is the format.** zephyr@fdd6b088 (2026-08-20): a Q31 encoded with `value << shift` instead of `<< (31 - shift)`.

C: `val->val1 = raw << shift;`
Quartzite, naive: `let q: q31 = raw << shift;` -- `Q25505 fixed_scales_mixed: raw: sq<9, 7> and q31 have different scales; shifting does not change scale. Write raw.to(q31) (stage 2)`.
Quartzite, correct: `let q = raw.to(q31);`
C, correct: `val->val1 = (int32_t)raw << (31 - 7);`
Why: the scale is a comment in C and the shift is derived by hand. The part profile declares the field `sq<9, 7>`; the conversion is `.to`.

**B8.3 -- `(int16_t)(x * 32700 / 2048 + 0.5)`.** ArduPilot@e293c65e (2016), Smoothieware@338beb48, Marlin@d5bc5547.

C: `out.x = (int16_t)(in.x * 32700 / 2048 + 0.5f);`
Quartzite, naive: `let out_x: i16 = in_x * 32_700 / 2048 + 0.5;` -- `Q25502 implicit_int_float_conversion: implicit float -> int (stage 2)`.
Quartzite, correct: `let out_x = (in_x * 32_700 / 2048).to(i16, .round, .sat);`
C, correct: `out.x = constrain_int16(roundf(in.x * 32700.0f / 2048.0f), INT16_MIN, INT16_MAX);`
Why: `.round, .sat` replace `roundf` and `constrain` and cannot be omitted. The naive version is three characters shorter than the correct one and does not compile.

**B8.4 -- the Patriot clock.** [I-4] GAO IMTEC-92-26: time in tenths of a second stored in a 24-bit fixed-point register; 0.1 is not representable in binary; the truncation accumulated to 0.34 s after 100 hours and the range gate missed.

C: `float t = ticks * 0.1f;   /* 0.1 truncated to 24 bits */`
Quartzite, naive: `let t: s<sq<4, 20>> = ticks.to(s<sq<4, 20>>, .trunc);` -- the tick period 0.1 s is not exact in the target format: `R25009 fixed_precision_lost: 0.1 is not exact in sq<4, 20>; write .round or change the format`, and the resulting `.ferr` is a static bound the engine carries into every equality and `require`.
Quartzite, correct: time stays in ticks; the conversion to seconds happens once at the display, with its error bound printed.
C, correct: integer ticks everywhere, convert at the edge.
Why: the bug is a type confusion (time as a decimal float) plus an unbounded accumulation of a bounded error; the type forbids the first and the engine bounds the second.

---

**B8.5 -- a pct duty, stored and clamped.** A percent is a typed value, not a ratio; the scale is in the type.

```quartzite
let d: pct<u16> = 69%;                          // a store: 69% states 0 decimals, read at 10^-4, exact
let e = (d + d).to(pct<u16>, .sat);             // d + d is 0..=20_000 counts; .sat clamps to the u16 range, no rounding word (same scale)
let f = (d * d).to(pct<u16>, .round, .sat);     // d * d is at 10^-8; a coarser target needs .round, then .sat
```
Two traps, each one code. `let a = 69%;` binds a run-time `pct<u8>` (0 written places), and storing `a` into `pct<u16>` is `Q25505 fixed_scales_mixed`; write `a.to(pct<u16>)`, which is exact, or annotate `let a: pct<u16> = 69%;`. A bare number beside a percent (`d + 5`) is `Q25512 pct_literal_unitless`; write `d + 5%`.

Why: the same `69%` is accepted as a store, an initial value or an argument and refused after a bare `let`, because `let` fixes a scale at run time and a literal does not.
