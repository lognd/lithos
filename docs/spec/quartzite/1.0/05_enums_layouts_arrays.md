# 5. Enums, layouts and arrays

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

An *enum* is one of a few names. A *layout* has values of different types under one name, an *array* several of one type in a row. This page says how a program builds them, takes them apart and passes them on, and when an index is sure to lie inside. How they become bits and bytes stands in chapter 5a.

## 5.1 What you write and what you read

```quartzite
enum Phase { pad, boost, coast, down }

layout Sample { at: Instant, height: m<i16>, phase: Phase }

task log(height: shared m<i16>, phase: shared Phase) {
    static last: [16]Sample = .zero;
    static n: int<0..=15> = 0;
    last[n] = Sample(at: now(), height: height.get(), phase: phase.get());
    n = if n < 15 { n + 1 } else { 0 };
}
```

`last` keeps the newest 16 samples. The commonest mistake is an index that can be too large. With `static n: u8` the message is:

```text
Q45302 index_may_be_out_of_range: `last` has 16 elements, and `n` goes from 0 to 255
  --> log.qz:8:10
8 |     last[n] = Sample(at: now(), height: height.get(), phase: phase.get());
  |          ^
  = fix: static n: int<0..=15> = 0;
```

## 5.2 Enums

1. The members have the numbers 0, 1, 2 and so on. `= 7` gives a member another one, and the next counts on from there. A width from `u1` to `u64` can stand behind the name, `enum Mode: u2 { off, armed, failsafe }`; anything else there is `R25223 int_width_invalid`. Without it the enum has the least width that is enough. Two members with one number, a number that the width does not hold, and a member `zero` whose number is not 0 are `Q21303 enum_value_invalid`: `.zero` is the member with the number 0 (5.7).
2. `.armed` stands where the place or the other side says which enum is meant: `m = .armed;`, `m == .armed`, `Set(mode: .armed)`, a pattern of `match`. `let m = .armed;` says it nowhere and is `Q20332 type_argument_missing`; `let m: Mode = .armed;` is accepted. A name that the enum lacks is `R20204 member_unknown`, and so is `Mode.armed`: nothing stands in front of the dot.
3. An enum is no number. `m + 1` and `m < .armed` are `R25301 kind_mismatch`; `==`, `!=` and `match` (6.3) take it. `m.bits()` is its number, and 5a.2 says how a number becomes an enum.

## 5.3 Layouts

1. `Sample(at: now(), height: h, phase: .pad)` gives each field a value, in any order. A field that is missing, unknown, there twice or without its name, `Point(5mV, 3mV)`, is `Q25522 fields_mismatch`. A value fits its field as it fits any place (3.4).
2. `s.height` is one field. It is read, and stored into wherever `s` itself could be: `s.phase = .coast;` leaves the others as they are.
3. A layout is copied whole: `let a = last[3];` does not change with `last`. `a == b` compares all fields, so it is `R25506` when one of them is an `f32` (3b.2). `a < b` is `R25301`.
4. A field is a number, a `bool`, an `Instant`, an enum, a layout, an array, or `?T` of one of these: a value or `none`. A layout of which a program has only constants may also have a unit alone (4.2) and a `Range` (5.6). Anything else, such as a handle, a slice or a number with a bound (4a.2), is `Q20001 type_not_allowed_here`. A layout with itself in a field, directly or through others, is `Q20329 circular_definition`, and so are constants that need each other.

## 5.4 Arrays

1. `[4]u8` has four elements, numbered from 0. The length is a constant from 1 on: `[0]u8` is `Q25514 range_invalid`. `[1, 2, 3, 4]` is a value of it; another number of values is `R25705 array_length_differs`. An element has a type that a field can have (5.3). Arrays are copied and compared whole.
2. **`t[i]` is accepted when every value that `i` can have is the number of an element**, by its type or by a test (3a). Else it is `Q45302`: behind `if i < 4` it is accepted. `t.get(i)` asks when the program runs and gives a `?T`, `none` outside.
3. `t.len` is a constant. `for x in t` gives the elements in their order.
4. An element of a constant array lies between its least and its greatest value. With `const ten: [3]u16 = [1, 10, 100];` the division `n /_ ten[i]` needs no test for zero.

## 5.5 Slices and parts

A function that takes arrays of any length has a *slice* as its parameter: `fn sum(s: &[]u8) -> u32`, called with `sum(&t)`. `&mut []u8` can be stored into as well. `&[4]u8` takes arrays of four only.

1. `s.len` is a `u32`. It never changes, so a test holds for the whole branch (3a). `s[i]` is accepted when `i` is below the least length that is possible here: `s[3]` behind `if s.len < 4 { return; }`.
2. In `for i in 0..s.len` the element `s[i]` is accepted, in `for i in 0..s.len - 1` also `s[i + 1]`. Else nothing ties an index to a length: in `if i < s.len { f(s[i]); }` it is `Q45302`; write `match s.get(i) { ok(v) => f(v), none => { } }`.
3. `t[a..b]` is the part from `a` to in front of `b`, with `..=` it has `b` too. `t[a..]` goes to the end, `t[..b]` begins at the start. `0 <= a`, `a <= b` and `b <= t.len` hold for all values of the names, else `Q45302`. Two ends with the same name differ by what stands behind it: `t[i..i + 4]` has four elements for every `i`.
4. A part that has the same length for all values is an array: `s[s.len - 2..]` is a `[2]u8`. It is copied, and a store into it fills it: `out[..6] = head;`.
5. Any other part stands only in a call, `sum(&t[..n])` or `fill(&mut t[..n])`, or in front of `.parse` (5a.5). No name, no field and no result keeps a slice: `let p = &t[..n];` is `Q20001`. Keep the array and the number `n`. What fills an array gives such a number: with a `[32]u8` `rx.read_line(&mut buf)` gives an `int<0..=32>`.

```quartzite
fn body_ok(s: &[]u8) -> bool {
    if s.len < 2 { return false; }
    let sum = s[s.len - 2..].parse(le16);        // two bytes, whatever the length is
    return crc16_modbus(&s[..s.len - 2]) == sum;
}
```

A range in the wrong form is `Q25707 slice_notation_wrong`: bits are `x[7:4]`, elements `t[4..8]`.

## 5.6 Types as parameters

`layout Dq<T> { d: T, q: T }` leaves a type open; `Dq<A<i16>>` is a type.

1. In a place with a type, `let i: Dq<A<i16>> = Dq(d: 0A, q: x);`, the place says what `T` is. Else it is the type of the values that have one, and constants beside them take it: `Dq(d: i_d, q: 0A)`. A name, a field, an element, the result of a function and `x.to(..)` have a type, an untyped `let` has that of its value; a constant, a sum and a product have none. Two different types are `Q20327 arguments_mismatch`, none at all is `Q20332`. For functions see 6.2.
2. `T.lo`, `T.hi` and `T.step` are constants of a type of numbers: 0%, 100% and 0.01% for `Duty`. The step of a `degC<..>` is a difference, in K. An `f32` has no step, and other types have none of the three: `R20204`.
3. In the brackets of a unit `T` stands for the unit of the type: for `mV<u16>` `v / 1[T]` is the number of millivolts, and `kp: [U/T]` a field for constants (4.2). For `degC<..>` it is K. A parameter that has the name of a unit cannot stand there: `R25315 unit_name_taken`.
4. `Range<T>` is the type of a constant range, for a field or a `const` parameter: `limits: Range<[U]>` takes `0%..=100%` and has a `.lo` and a `.hi`. A range is no number: `let v: mV<u16> = 1V..=2V;` is `R25403 range_as_number`.

## 5.7 `.zero` and the place in RAM

`.zero` is 0 for a number, the start of the tasks for an `Instant`, `false`, the member with the number 0, `none`, and a layout or an array of these. A type without such a value has no `.zero`: for `int<5..=9>` it is `Q25102`. `st = .zero;` starts a place again.

| Type | Bytes in RAM |
| --- | --- |
| `bool`, and what fits 8 bits: `u8`, `int<-9..=9>`, most enums | 1 |
| what fits 16, 32, 64 bits | 2, 4, 8 |
| `f32`; `Instant` | 4; 8 |
| `be16`, `le24` and the like (5a.4) | as many as they have, at any address |
| `[N]T` | N times those of `T` |
| `?T` | those of a layout of `T` and a `bool` |

A percentage has the size of its integer: `Duty` 2 bytes, `pct<u16, 0%..=1%>` too. The fields lie in the order of the text, each at a multiple of its size, and a layout ends at a multiple of its largest: `{ a: u8, b: u32, c: u16 }` takes 12 bytes, `{ b: u32, c: u16, a: u8 }` takes 8. An ATmega328P leaves no gaps. The report has the size of every `static` and `shared`.

## 5.8 What this rests on

- `ref/layouts.py` judges one line: enums, layouts and names, then a value, a size, an index or a part. A compiler gives the answers of `ref/layouts.txt`; there are 764, with those of chapter 5a.
- `ref/layouts_attack.py` wrote 12,500 random layouts in C, and GCC gave each the same size. It tried 140,000 indexes and parts with every value of the names and every length of the slice: none that was accepted left its array, and the length that a part was said to have was right.
- Wrong versions, one mistake each: `ref/layouts_wrong.py` has 40, and all are found.

Not claimed: that a refused index would leave the array. The compiler knows ranges, not your reasons.
