# 3. Numbers

Status: current | checked

A number in quartzite is a whole count of steps: `mV<u16>` counts millivolts, `fixed<i16, frac: 11>` counts 1/2048. Sums, products and comparisons of such numbers are exact, whatever their types. Nothing rounds, wraps or stops at an end unless the program says so with a word; only a reading is rounded by the place that takes it (4a.3). This page says what an operator makes of its operands and when a place takes the result.

## 3.1 What you write and what you read

```quartzite
fn middle(a: V<fixed<i16, frac: 2>>, b: mV<u16>) -> mV<u16> {
    let s = a + b;                              // 0.75V + 400mV is 1.15V
    return (s / 2).to(mV<u16>, .round, .sat);   // 575mV
}
```

`a` counts quarters of a volt and `b` thousandths. The sum counts thousandths, because both fit into them: 0.75 V are 750. Nobody adds the raw counts 3 and 400. A multiplication that the program did not write is a line of the report:

```text
scale    a * 250    middle, line 2: `a` counts 1/4 V, the sum counts 1/1000 V
```

The commonest mistake is a place that cannot hold the result:

```text
R25009 fixed_precision_lost: `raw / 2` counts halves, `half: u16` counts ones
  = note: `raw /_ 2` rounds down, `(raw / 2).to(u16, .round)` rounds to nearest
```

## 3.2 What a number is

A number has a range of counts, a step and a kind. Its value is the count times the step. The kind says what it measures: volts, seconds, or nothing (chapter 4).

| Type | Counts | Step |
| --- | --- | --- |
| `uN`, `iN`, N from 1 to 64 | those of N bits | 1 |
| `int<a..=b>` | `a` to `b` | 1 |
| `fixed<T, frac: n>`, `T` one of these | those of `T` | 1 over the n-th power of 2 |
| `pct<u8>`, `pct<u16>` | those of `u8`, `u16` | 1%, 0.01% |
| `mV<T>`, `[m/s^2]<T>` | those of `T` | the step of `T` times the unit |

1. Types with the same range, step and kind are one type: `u8` is `int<0..=255>`. `Duty` is `pct<u16, 0%..=100%>`. A stored integer is 1 to 64 bits wide: `fixed<i70, frac: 30>` is `R25223 int_width_invalid`. The old spellings `sq<3, 12>`, `uq<0, 16>` and `fixed<i16, 2>` are `R25224 fixed_point_spelling`: the message says what each reading is and asks which is meant, and offers no edit.
2. A range has its lesser end first, wherever it stands: else `Q25514 range_invalid`. In a type its ends are whole counts too, and the integer below it holds them. `pct` of another integer is `Q25511 pct_width_invalid`, an integer of 0 or over 64 bits `R25223 int_width_invalid`.
3. A constant is exact: `1/3`, `3.3V`, `0x1F`, `sqrt(2)`, and what is computed from constants alone. What the digits of a root do not decide is `R25009`: `sqrt(2) * sqrt(2) == 2`. A root that is no fraction makes no step, so `a * sqrt(2)` is `R25009` too: write a fraction that is near enough, `a * 1.4142`.
4. Beside a quantity a constant has its unit, also a zero: `v > 0V`, not `v > 0` (`R25201 dimensionless_literal`).
5. **5 is no 5%.** A percentage has the sign %, any other plain number has none, and the two are not added, compared or stored into each other: `Q25512 percent_sign_missing`. For a `u8` `n > 50%` would mean `n > 0.5`, so it is refused, and `n * 1% > 50%` accepted. `n * 1%` and, for a ratio, `r * 100%` put the sign on, `d / 1%` and `d / 100%` take it off. Products and quotients take it along like a unit: `4[%/K] * e` has it, the quotient of two percentages has not. The sign has a power, like a unit: `d * e` has it twice, `1 / d` once below the line, and only a power above zero is a percentage. A quantity keeps it until a type without % takes it: `24V * d` enters a place in volts, and `24V * d / 24V` is a percentage.

## 3.3 Operators

1. The two sides of a sum, a difference or a comparison, the values of `min`, `max` and `clamp`, and the two branches of a value (`if`, `match`, `orelse`, `catch`) are of one kind: else `R25301 kind_mismatch`. They count in the coarsest step that goes into the step of each a whole number of times; a constant is one step of its own size. For two steps `p1/q1` and `p2/q2` in lowest terms it is `gcd(p1, p2) / lcm(q1, q2)`.
2. `*` multiplies counts, steps and kinds. `/` by a constant is `*` by its inverse: `raw / 4` counts quarters. Both are exact, so `a / 4 * 4` is `a`; what C makes of it is `a /_ 4 * 4`. For `/` by anything but a constant see 3.5.
3. A name has the range of its type, or a smaller one that a test has proved (chapter 3a); a smaller range never makes a line refused. The range of a result goes from the least to the greatest of the values at the ends of the operands; that of a value with two branches covers both. If the operand of `abs`, or `x` in `x * x`, can be zero, zero counts as an end too. In a divisor with both signs the two values nearest to zero do; in a product of divisors that is the product of the nearest ones. So `-x` and `abs(x)` of an `i8` reach 128, and the difference of two `u8` can be negative. `x * x` is the same name, field or element twice.
4. An untyped `let` or `var` keeps the range and step of its value, and its written type if it has one. `let k = 1/3;` is the constant; `var k = 0;` is `Q20332 type_argument_missing`. Signed beside unsigned needs no care: `-1 < 1` holds for all types.
5. Every count fits `i64` or `u64`, also that of one side in the common step: else `R25101 intermediate_over_64`.
6. In `clamp(x, lo, hi)` no value of `lo` is above one of `hi`: else `Q25409 clamp_bounds_unproved`.
7. Operands are computed from left to right, each once; for `and` and `or` see 6.3.

## 3.4 What a place takes

A place is a `let` with a type, a name or an element that is assigned, a parameter, a field, a result. It takes a value when nothing is lost:

- of one kind, else `R25301 kind_mismatch`: a number out of a quantity is `v / 1mV` (4.3);
- every value a whole number of its steps, else `R25009 fixed_precision_lost`;
- the range inside its range, else `R25001 narrowing_without_mode`, for a constant `Q25102 const_not_fit_destination`.

```quartzite
task tally(raw: shared u8) {
    static n: u8 = 0;
    static total: u8 sat = 0;
    let r = raw.get();
    let a: u8 = r / 2;          // refused, R25009: 0.5 is no whole number
    let b: u8 = r /_ 2;         // taken: the quotient is rounded down
    n += 1;                     // refused, R25001: 255 + 1
    n +|= 1;                    // taken: 255 stays 255
    n +%= 1;                    // taken: 0 follows 255
    total += 1;                 // taken: a `sat` place stays at its end
}
```

1. `x += e` is `x = x + e`, with the place looked up once. There are eight: `+=`, `-=`, `*=`, and with `|` or `%` behind the sign `+|=`, `-|=`, `*|=`, `+%=`, `-%=`. The others are written out: `x = x | 1;`.
2. A place declared `sat` brings a value beyond its range to the nearer end. Kind and step count as everywhere.
3. A test does not make a difference fit: after `if a > b` the line `let y: u8 = a - b;` is refused, for a fact is about one name (3a). Write `a -| b`.
4. Behind `&` and `&mut` stands the same type, for a slice an array of its elements: else `Q25205 quantity_type_mismatch`. Nothing is converted there.

## 3.5 Conversion and division

`x.to(T, rounding, range)` gives a value of the type `T`. It rounds the exact value once and then looks at the range. A word is needed where something can be lost, with the codes of 3.4; one more does no harm. Another word, or two of a sort, is `Q20327 arguments_mismatch`.

| Rounding | the step it takes | as an operator |
| --- | --- | --- |
| `.round` | the nearest; of two equally near the one farther from zero | `a /~ b` |
| `.floor` | the one below | `a /_ b`, and `a % b` is the rest |
| `.ceil` | the one above | `a /^ b` |
| `.trunc` | the one nearer to zero | none |

| Range | a value outside `T` |
| --- | --- |
| `.sat` | becomes the nearer end |
| `.wrap` | goes round, by as many counts as `T` has |
| `.trap` | ends in the panic path (chapter 14), which no `catch` stops |
| `.check` | makes the outcome `error.RangeError` |

The result has the range of the rounded value, cut to `T`; behind `.wrap` it has all of `T` if the value can lie outside. `.trap` and `.check` of a type that never fits are `R25001`.

1. A quotient by anything but a constant has no step. Only `.to` takes it: `(a / b).to(mV<u16>, .round)`. Anywhere else it is `Q25304 int_runtime_slash`.
2. What `*`, `/` and a minus sign make of a quotient is a quotient again: `a / b * c` is `(a * c) / b`, rounded once, at the end. For `a / b + 1` write `(a + b) / b`.
3. Each factor of a divisor is not zero, by its range or by a test `!= 0`: else `Q45301 divisor_may_be_zero`.
4. `a /_ b`, `a /^ b` and `a /~ b` say how often `b` goes into `a`: a plain whole number, from two numbers of one kind. `2.5s /_ 500ms` is 5.
5. `a % b` lies from 0 to below `b`, for a negative `a` too: `-7 % 3` is 2, where C has -1. If `a` is never negative the rest is not above `a`. A `b` that can be negative is `R25414 operand_outside_domain`.
6. `.to` divides one whole number by another. Let the step of the value be `m/k` steps of `T`, in lowest terms: `count * m` is divided by `k`, and for `a / b` the count of `a` times `m` by the count of `b` times `k`. Both fit 64 bits, else `R25101`.

## 3.6 Comparison

1. A comparison with a constant multiplies nothing and needs no common step. The compiler takes the constant terms and factors of the other side over to the constant, which gives a number `t` of steps. A negative factor turns the comparison round. With `x` the count that is left:

| written | computed |
| --- | --- |
| `x < t`, `x >= t` | `x < ceil(t)`, `x >= ceil(t)` |
| `x <= t`, `x > t` | `x <= floor(t)`, `x > floor(t)` |
| `x == t`, `x != t` | the same; `t` is whole |

   `raw * 33 < 40960` costs what `raw < 1242` costs, and has the same answer.
2. A comparison whose answer the types already give is `Q29901 lint_decided_compare`: `x >= 0` for a `u8`, `x == 2.5` for a whole number. Beside a constant with a name, or in a function with a type parameter, it is accepted, for these can be others tomorrow.
3. `x in a..=b` is `x >= a and x <= b` in one: `x in 0..=9` is fine for a `u8`.
4. `==` and `!=` take two truth values too. Else a truth value is no number (`R25301`), and a number is no truth value: `Q25207 logic_op_non_bool` beside `and`, `or`, `not`, `Q25209 condition_not_bool` behind `if`.

## 3.7 Operators that saturate or wrap

`a +| b`, `a -| b` and `a *| b` bring the exact result to the nearer end of the type of `a`; `a +% b` and `a -% b` let it go round. The written type counts, not what a test has proved. So `a` has one, else it is `R25414`: a name with a type, a field, an element, the result of a function of the program or of `.to(T)`, and what these operators and those of 3.8.4 give. The exact sum may be beyond 64 bits; a product beyond them is `R25101`.

## 3.8 Bits

1. Bit operations take whole numbers without a kind, else `R25414`, of at most 64 bits, else `R25101`, and no truth values, else `Q25208 bitwise_op_on_bool`.
2. `x << n` is `x` times the n-th power of 2. `x >> n` is `x /_` that power, for a negative `x` too: `-5 >> 1` is -3. `n` is never negative.
3. The operands of `&`, `|` and `^` are never negative. `a & b` goes from 0 to the smaller of the greatest values; `a | b` from the greater of the least values and `a ^ b` from 0 to all bits of the longer one.
4. `~x`, `x[7:4]`, `x[3]` and `a ++ b` want values of a type `uN`, because the type says how many bits there are: `x & ~0x08` is `R25414`, `x & ~0x08.to(u8)` accepted. `x[7:4]` is a `u4`; its ends are constants, the higher first (`Q25707 slice_notation_wrong`). `x[3]` is a `bool`. `a ++ b` has the bits of both. Of a `uN` with another one or with a constant `&`, `|` and `^` make the wider `uN`, so `~(a | b)` is fine.
5. A bit that the type does not have is `Q45302 index_may_be_out_of_range`.

## 3.9 `f32`

Numbers that round by themselves have a page of their own, 3b. For them 3.3.2, the tie of `.round` and 3.6.1 are different.

## 3.10 What this rests on

- `ref/number_law.py` judges one line: names with their types, an expression or a store, inputs. A compiler gives the answers of `ref/numbers.txt`; there are 977.
- `ref/numbers_proof.md` proves the common step, the ends of a range, one rounding, and the counts of 3.6.
- Two programs that know no range computed 96,000 small random programs on all their 7.1 million inputs, and 22,000 with up to 64 bits at the ends of the ranges. No answer differed. Of 82 wrong versions, among them what somebody writes who thinks in C, each changes five answers or more, and those that can harm were found.

Not claimed: how the losses of several roundings add up; that a range is the narrowest where a name stands twice, as in `x - x`.
