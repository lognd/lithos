# 5a. Bits and bytes

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A sensor sends status bits, a bus carries frames, and both have a form that somebody else has fixed. This page says how the enums and layouts of chapter 5 describe such a form, how a value becomes bits or bytes, and how bytes become a value only when they are one.

## 5a.1 What you write and what you read

```quartzite
use std.crc.{crc16_modbus};

enum Func: u8 { read = 3, write = 6 }
layout Head { unit: u8, func: Func, start: be16, count: be16 }
layout Frame { head: Head, sum: le16 }

fn request(unit: u8, start: u16, count: u16) -> [8]u8 {
    let head = Head(unit: unit, func: .read, start: start, count: count);
    let raw = head.bytes();
    return Frame(head: head, sum: crc16_modbus(&raw)).bytes();
}

fn head_of(raw: &[]u8) -> Head!(Malformed | Crc) {
    let frame = try raw.parse(Frame);
    if crc16_modbus(raw) != 0 { return error.Crc; }       // over a frame with its sum it is 0
    return frame.head;
}
```

`request(1, 0, 10)` gives the bytes `01 03 00 00 00 0A C5 CD`. The commonest mistake is a number that does not say which of its bytes comes first:

```text
Q21301 byte_order_missing: `start: u16` does not say which of its bytes comes first
  --> modbus.qz:4:37
4 | layout Head { unit: u8, func: Func, start: u16, count: be16 }
  |                                     ^^^^^^^^^^
  = note: `be16` has the high byte first, `le16` the low byte; line 9 writes `head.bytes()`
```

## 5a.2 A number becomes an enum

1. `m.bits()` is the number of a member, in as many bits as the enum has.
2. `raw.to(Mode, .check)` gives the member with the number `raw`, or `error.RangeError` when there is none.
3. Without `.check` it is accepted when every value that `raw` can have is the number of a member, else it is `R25006 check_missing`. With `enum Mode: u2 { off, armed, failsafe }` that is so for a `raw` from 0 to 2, not for a `u2`, which can be 3.

## 5a.3 Words of bits

```quartzite
enum Mode: u2 { off, armed, failsafe }
layout Status: u8 { low: bool, mode: Mode, _: u5 }

fn is_armed(raw: u8) -> bool {
    let s = raw.to(Status, .check) catch return false;
    return s.mode == .armed;
}
```

1. A width behind the name of a layout makes it a *word*: its fields are bits of one number. **The first field has the lowest bits.** `Status(low: true, mode: .armed).bits()` is 0x03.
2. A field of a word says how many bits it has: a `bool` 1, `u5` and `i12` 5 and 12, `pct<u8>` 8, an enum its width, another word its bits. Together they have as many as the word, else it is `Q21302 layout_width_differs`; so is a field that does not say it, such as `int<0..=5>`, an `f32` or an array.
3. `_: u5` are bits without a meaning. They are 0 in `.bits()` and are not looked at when a number is read, so a later version of the sensor may use them.
4. `raw.to(Status, .check)` and `raw.to(Status)` follow 5a.2: each field has to be a value of its type, wherever `raw` lies in its range. 0x07 has the mode 3, and no member has this number: `error.RangeError`.
5. The fields are read and stored like those of any layout. `s.low = false;` leaves the other bits.

## 5a.4 The order of bytes

`be16 be24 be32 be64` are the numbers `u16` to `u64` with the high byte first, `le16 le24 le32 le64` those with the low byte first. `be<T>` and `le<T>` do the same for any number, enum or word of 8, 16, 24, 32 or 64 bits: `be<i16>`, `le<mV<u16>>`, `be<Fault>` with `layout Fault: u16 { .. }`.

**Such a field is used as a `T`.** It is read as a `T`, a `T` is stored into it, and `f.start + 1` is an ordinary sum: only its bytes in memory have the other order. So no number has to be turned by hand, and none can be turned twice. For another type it is `Q21304 type_without_bytes`: `be<u12>`, `le<bool>`.

## 5a.5 `bytes` and `parse`

1. `x.bytes()` gives the bytes of a layout, its fields one behind the other without gaps: a `[N]u8`. A number, an enum or a word of 8 bits is one byte, a `bool` is the byte 0 or 1. A longer one says its order (5a.4), else it is `Q21301`. Arrays and layouts have the bytes of their parts, and `_: [2]u8` two zeros. Any other field is `Q21304`: a `u12`, an `int<0..=9>`, an `f32`, a `?T`.
2. `raw.parse(T)` gives a `T` from an array, a slice or a part: `raw[2..4].parse(be16)`, `raw.parse(Frame)`. `T` is a layout or another type with bytes.
3. **From a slice it is an outcome**, `T!Malformed`. It is `error.Malformed` when the number of bytes is not that of `T`, when an enum has no member with the number, when a `bool` is neither 0 nor 1, and when a number lies outside the range of its type.
4. Of an array the length is known, and a wrong one is `R25705 array_length_differs`. If then no pattern of bytes can be refused, the result is a plain `T`: `let v = two.parse(be16);`. Else it is an outcome as above.
5. The bytes of `_` are not looked at. Nothing else is lost: `parse` makes `x` again out of `x.bytes()`, and `bytes` gives back what `parse` has read, with zeros for `_`.
6. A layout has one length. For a frame that says itself how long it is, write one layout for its beginning and take the rest as a part: `buf[..3].parse(Start)`, then `&buf[3..3 + n]` with an `n` whose range fits (5.5).

A check sum is a function over bytes (21a.7), as above; `parse` does not know it. A record in the flash memory has its own form (chapter 15).

## 5a.6 What this rests on

- `ref/layouts.py` is the reference, `ref/layouts.txt` has its 764 answers (5.8).
- `ref/layouts_attack.py` wrote random layouts in C, as structs with bit fields and with GCC's attribute for the order of bytes, and let GCC store and read the same values. The bytes of 29,000 values and the values of 10,000 rows of bytes were the same, and 18,000 rows that hold no value were refused. For 120,000 random words and enums it tried every number of a range.

Not claimed: that a frame which `parse` takes is right, for a byte can be wrong and still have a value. That is what the check sum is for.
