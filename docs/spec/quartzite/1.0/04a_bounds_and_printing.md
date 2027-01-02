# 4a. Bounds, and what is printed

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A reading is not the true value. It comes with a bound, `1512 +/- 38 mV`, and the compiler carries the bound along. So a test says what is certain, and a line on the console shows no digit that nobody knows. This page says what a bound is, how one computes and compares with it, and which text a number becomes.

## 4a.1 What you write and what you read

```quartzite
fn report(cell: mV<u16> +/- auto, tx: &mut Usart<Tx>) {
    tx.print("cell {cell}\n");                      // cell 1512 +/- 38 mV
    if cell.hi < 1200mV { tx.print("empty\n"); }    // surely below 1.2 V
}
```

The commonest mistake is a comparison that cannot be decided:

```text
R25406 end_not_chosen: `cell` has a bound, so near 1200mV nobody knows whether `cell < 1200mV`
  = note: `cell.hi < 1200mV` is true when it is surely below, `cell.lo < 1200mV` when it may be
```

## 4a.2 What a bound is

1. A bound has two parts, like that of a multimeter: a fixed one and a share of the value. With 24mV and 1.3% a reading of 3812mV is right to 73.6mV, one of 0mV to 24mV. Where the bound of a reading comes from says page 9a.
2. `v.hi` and `v.lo` are the greatest and the least value that the true one can have, in steps of `v` and rounded to the outside. `v.nominal` is the number alone. All three are numbers without a bound. A number that has none has no ends either: `R20204 member_unknown`.
3. In a type stands one part or `auto`. `mV<u16> +/- 40mV` has a fixed part, `mV<u16> +/- 2%` a share. Beside a percentage 1% is a fixed part: 50% `+/- 1%` goes from 49% to 51%.
4. `+/- auto` takes the bound that comes. A function is built for each bound with which it is called. A `static` or `shared` object has the greatest bound of all that is stored into it.
5. Behind a layout, `Dq<A<i16>> +/- auto`, it means that each number in it has a bound of its own: `i.d.hi`. The type of a field, an element or an array has none: `Q20001 type_not_allowed_here`.

## 4a.3 Stores

1. A place without a bound takes no number that has one: `let w: mV<u16> = v;` is `R25401 uncertainty_dropped`, `= v.nominal` accepted.
2. A place with a stated bound takes a number whose bound is nowhere greater, over the whole range of the number: `+/- 50mV` takes one with 40mV, the other way round it is `R25401`. An exact number fits everywhere.
3. **What `read()` gives has no type yet.** It takes that of the place: it is rounded to nearest, and half a step joins the bound. Its whole range has to fit, else `R25001`. Any other number is rounded only where a word says so (3.4), and what it loses joins the bound too.

## 4a.4 Computing

| Written | Bound of the result |
| --- | --- |
| `v + c`, `v - c`, `c - v`, `k * v`, `v / k` with constants | that of `v`: the fixed part times `k`, the same share, counted from where `v` is zero |
| `min`, `max`, `clamp`, an `if`, with one number that has a bound beside exact ones | that of the number |
| `v + w`, neither ever negative, or each on the same side of the value from which its share counts | the fixed parts added, the greater share |
| `v - w` and other sums | the greatest bound that `v` can have and that of `w`, added |
| `min`, `max`, `clamp`, an `if`, with two such numbers | the greater of the two |
| `v * w` | the shares added; the fixed part of each times the greatest value of the other |
| `(v / n).to(T, .round)` | the fixed part through the least `n`, the same share, and half a step |
| `abs(v - c)` | the share counts from zero again, and the share of `c` joins the fixed part |

1. A fixed part grows with the range of the other number, so give a number that is multiplied a range that fits: with `mV<int<0..=16_000>> +/- 100mV` and `mA<int<0..=3000>> +/- 40mA` the product is right to 0.944W, with `u16` and `i16` only to 5.9W. The product of two bounds is small and counted too; `ref/bounds_proof.md` has the formulas.
2. The bound says how far the result can be from what the same line gives for the true values; with an `if`, from what the branch gives that was taken. So that of `clamp(v, 1V, 4V)` speaks of the clamped value, and `.sat` does the same.
3. Division by a number with a bound, `%`, `/_`, the bit operators, `.wrap` and `f32` know no bounds: `R25401`; write `.nominal`.

## 4a.5 Comparing

| | is true when the true value |
| --- | --- |
| `v.hi < c` | is surely below `c` |
| `v.lo > c` | is surely above `c` |
| `v.lo < c`, `v.hi > c` | may be below, or above |

1. The end is taken of the whole side. `(5V - v).hi < 2V` asks whether the difference is surely below 2V, and the compiler takes `v.lo` for it. An end inside a larger expression, `5V - v.hi`, is `R25406`: the minus sign turns it into the other one.
2. An end of one number, also with constant terms and factors, costs one comparison of the count: with the bound of 4a.2 `v.hi < 3300mV` is `v < 3233`.
3. A test that no value can pass or fail is `Q29901`, as in 3.6: with a bound of 40mV `v.hi < 20mV` for an unsigned `v`.

A lamp that must not flicker near a limit wants more than one test: see page 4b.

## 4a.6 The text of a number

In the text of `print` braces hold the name of a value and, behind `:`, how many digits and which unit. With `cell` from 4a.1 and `d: Duty`:

| Written | Text |
| --- | --- |
| `{cell}` | `1512 +/- 38 mV` |
| `{cell:V}` | `1.512 +/- 0.038 V` |
| `{cell:.2V}` | `1.51 +/- 0.04 V` |
| `{cell.nominal}`, `{cell.hi}` | `1512 mV`, `1550 mV` |
| `{d}`, `{d:.0}` | `42.00 %`, `42 %` |

1. **Without a bound** a number has the first digit that is not coarser than its step, and at most four behind the point: `fixed<i16, frac: 8>` prints `1.250`, `mV<u16>` whole millivolts. A constant has all its digits, at most four behind the point.
2. **With a bound** the bound has two digits at most, and the value ends where the bound does: `65540 +/- 890 mV`. No digit is finer than those of rule 1.
3. `.0` to `.9` behind the `:` state the digits behind the point, for the value and the bound.
4. The value is rounded to nearest, a half away from zero. The bound reaches from the printed value to both ends and is rounded up. So the true value lies inside what is printed.
5. The unit is that of the type, or the one behind the `:`. That is of the same kind, else `R25301`. A number without a type, such as `let p = v * i;`, has the unit without a prefix: write `{p:mW}`.
6. An `f32` has no step: `{x}` is `Q25530 not_printable`, `{x:.2}` accepted. It is printed exactly, however great it is.
7. An `Instant` is printed as the time since the start, `12.345 s`. A `bool` is `true` or `false`, an enum value and an error are their names. Arrays, layouts, handles and angles that go round are `Q25530`: print their parts, or `a.signed()`.
8. What is multiplied and divided for the digits fits 64 bits, else `R25101`: `{n:.1}` of a `u64`. The report says how long a text can get, for the queue of the port.

## 4a.7 What this rests on

- `ref/bounds_proof.md` proves the rows of 4a.4, the ends and the printed bound. `ref/bounds.py` judges a line with bounds, `ref/printed.py` gives the text and its greatest length. A compiler gives the answers of `ref/bounds.txt` and `ref/printed.txt`; there are 624.
- `ref/bounds_attack.py` draws true values as far from the numbers as the bounds allow, and computes each line with both. In 110,000 random lines no true value left its bound, and of 76,000 lines with a bound three in four came to nine tenths of it within twelve draws. In 7,000 comparisons the count of 4a.5 gave the answer of the end.
- `ref/printed_attack.py` makes no text. It reads the text like a person, and asks whether the number is the nearest one, whether the true value lies inside, whether a smaller bound would do, and whether any text is longer than stated. It found nothing wrong in 429,000 texts, among them every value of 380 types.

Not claimed: that a bound is the smallest one where a name stands twice, for `v - v` has twice the bound of `v`; that errors in opposite directions cancel; anything about an average of many readings, which can be better than one.
