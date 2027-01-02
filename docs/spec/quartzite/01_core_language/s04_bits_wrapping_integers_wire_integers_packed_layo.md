# 4. Bits, wrapping integers, wire integers, packed layouts

Status: current

## 4.1 Rules

Since 1.0: [3. Numbers](../1.0/03_numbers.md), [5. Enums, layouts and arrays](../1.0/05_enums_layouts_arrays.md) and [5a. Bits and bytes](../1.0/05a_bits_and_bytes.md) go before this text.

- **Bit access** on any `uN` or packed layout: `x[7:4]` is a `u4` field, `x[3]` is a `bool`, `hi ++ lo` concatenates (widths add), `x.set(k)`, `x.clear(k)`, and a field update is `x with { k: v }` (15.4). There is no layout method `x.set_bits(k: v)`: writing it is `Q20304 spelling_set_bits_update`, fix-it `x = x with { k: v }`. The `[hi:lo]` form (inclusive, Verilog order) is legal only on `uN` and packed layouts; `[a..b]` ranges are legal only on aggregates (section 14); each is `Q25707 slice_notation_wrong` on the other, naming the fix.
- **`wrapping uN`** is a bit vector mod 2^N: `+ - *`, bitwise, rotates, `== !=`. No `< >` and no division: an order comparison is `R25214 angle_goes_round` and a division is `Q25215 wrapping_division`, because a wrapping value has no order. `.to_int()`, `.sext(from: k)`, `a.dist(b)`; ordering is the word operators `before`/`after` of section 13.
- **Wire integers** `be16 le32 be<i24>`: only `== !=`, `.to_native()`, `T.from_native(x)`. Plain-bit. Arithmetic on a wire integer is `R25210 wire_int_arithmetic`; a store from a native integer into a wire integer without `T.from_native(x)` is `R25211 byte_order_store`; an order comparison (`< > <= >=`) on a wire integer is `Q25216 wire_int_order`, fix-it `.to_native()` first. Native order is the architecture fact `byte_order` (16.1); a native multi-byte integer is not a legal field of a byte layout that is `parse`d or shared across images (use `be`/`le`).
- **Plain-bit** types: every bit pattern is a valid value (full-width ints, `wrapping`, wire ints, `ieee` floats, `level`, arrays and layouts of plain-bit fields). Everything else is *restricted* and comes out of raw storage only via `try raw.to(T, .check)` or `parse`; any other path from raw storage to a restricted type is `R25006 check_missing`.
- **Packed layouts**: `layout Name: u16 { field: u3, flag: bool, mode: Mode, _: u4 }`. Backing type is a `uN`; fields are LSB first; total width must equal N. Field types: any `uN`, `iN`, `bool`, `enum`, `flags`, `level`, nested packed layout. Construction is a call: `Name(field: v, flag: true, ..reset)`. `x.bits()` always; `Name.from_bits(raw)` only if every field is plain-bit, else `try raw.to(Name, .check)`. There is one validating spelling per source: `.to(T, .check)` for scalars (enums included, section 6) and packed layouts, `.parse(L)` for byte layouts and untrusted bytes; `from_bits(raw, .check)` does not exist and writing it is `Q20306 spelling_from_bits`, fix-it `try raw.to(T, .check)`. `A ++ B` concatenates layout types (A in the high bits). A packed layout may be a field of a byte layout only when its width is a whole number of bytes; otherwise `Q21301 byte_order_missing`. Its backing integer is then laid out in the enclosing byte layout's byte order (`be` or `le`), as a wire integer of that width would be. The compiler never pads silently: padding is written as an explicit reserved field (`_: u4`) inside the packed layout, so the byte image is exactly what the layout states. Registers (section 17) are packed layouts plus access kinds.
- **Byte layouts**: `layout Name: be { field: raw [as value] [encode(..)] [where cond] [verify fn(bytes)], ... }`; `match tag { v => L }` variants; `rest(n)`; no recursion. Inside `where` and views, fields are native validated values; fields declared as wire types stay wire. Checksum functions receive `bytes`. `try buf.parse(L)` produces a type the rest of the program uses directly.
- Record update on any layout or record value: `c with { f: v }` (section 15.4).

## 4.2 Cards

**B4.1 -- host order on the wire.** [A] RIOT-OS/RIOT@97da2305, apache/nuttx@bd3d26cc, lwip@47756a8f, zephyr@ff7de521, lufa@b8fd4dd5, and 40 more rows. [I-11]

C:
```c
hdr->length = payload_len;                 // host order into a network-order field
if (hdr->length > MAX) ...                  // compared without ntohs
```
Quartzite, naive:
```quartzite
hdr.length = payload_len;                   // field declared be16
if hdr.length > max { }  // ..
```
Error: `R25211 byte_order_store: cannot store u16 into be16; write be16.from_native(x) (stage 2)` and `Q25216 wire_int_order: be16 has no order; .to_native() first (stage 2)`.

Quartzite, correct:
```quartzite
hdr.length = be16.from_native(payload_len);
if hdr.length.to_native() > max { }  // ..
```
C, correct:
```c
hdr->length = htons(payload_len);
if (ntohs(hdr->length) > MAX) ...
```
Why: identical length. In C both sides are `uint16_t`, so forgetting `htons` compiles and applying it twice compiles ([A] zephyr@6fc6b30f). The wire field has no arithmetic and no order, so every missing or doubled conversion is an error at the site.

**B4.2 -- the sign bit in the top of a shorter field.** [A] embassy-rs/embassy@719c2bbb (2025), zephyr@8cd4590d, micropython@9e677114.

C:
```c
int16_t temp = (raw >> 4);                  // raw: uint16_t holding a 12-bit two's complement value
```
Quartzite, naive:
```quartzite
let temp: i16 = raw >> 4;                   // raw: u16; compiles, temp: int<0..=4095> by interval
if temp < 0 { }  // ..
```
Error: the comparison is decided by interval (`temp: int<0..=4095>` is never below 0). A comparison decided in every instantiation of its body, by its operands' declared types alone, is an error: `Q29901 lint_decided_compare: 'temp < 0' always false by interval (stage 2)`. A comparison decided on one `variant` only, or a defensive check kept on purpose, takes the item-scope waiver `#[allow(lint_decided_compare, because: "defensive: raw comes from an unchecked bus", expires: "2027-06-30")]` (a waiver cites the slug, CANON K30), counted in 27.4: a false positive costs one written line, where a report-only line would let the layout bug below compile. The bug is in the layout: a 12-bit temperature declared `u12` instead of `i12`. A comparison decided only for some `run` instances, some `variant`s, or by a profile or board constant is not `Q29901 lint_decided_compare`; the report lists it as `decided: <site> (<instance>)`.

Quartzite, correct:
```quartzite
layout TempReg: u16 { _: u4, temp: i12 }
let temp = TempReg.from_bits(raw).temp;                // i12, sign-extended by construction
```
C, correct:
```c
int16_t temp = ((int16_t)raw) >> 4;         // arithmetic shift, implementation-defined
```
Why: the C fix relies on implementation-defined arithmetic shift. The signedness lives where the datasheet states it, and the compiler emits the extension. The naive version is refused under every policy; the layout spelling is the fix.

**B4.3 -- packed struct with the wrong field order.** *(no mined evidence; C bitfield order is implementation-defined per [B] ISO/IEC 9899:2018 (C17) 6.7.2.1p11; Barr's embedded C coding standard forbids bit-fields for registers for this reason.)* [I-30]

C:
```c
struct { unsigned mode : 2; unsigned en : 1; unsigned : 5; } ctrl;
*(volatile uint8_t *)&ctrl = 0x05;
```
Quartzite:
```quartzite
enum Mode: u2 { off = 0, pwm, pulse, hold }
layout Ctrl: u8 { mode: Mode, en: bool, _: u5 }   // LSB first, always
let c = Ctrl(mode: .pwm, en: true);
c.bits() == 0b0000_0101                               // guaranteed; u8 pattern vs u8
```
Why: no naive version exists; C bitfields have no Quartzite spelling, and aliasing is `unsafe mmio`, counted. Zig's `packed struct` proved the model; Quartzite adds the restricted/plain-bit split and type concatenation for register pairs.

**B4.4 -- the struct cast over the packet buffer.** [I-11, I-32] Ripple20 and Amnesia:33 class: `(struct hdr *)buf` with host-order fields and alignment assumptions; faults on Cortex-M0, silent misread elsewhere.

C: `struct ip_hdr *h = (struct ip_hdr *)buf; if (h->len > remaining) ..`
Quartzite, naive: `let h = buf as IpHdr;` -- `as` does not exist; `unsafe transmute` is counted and refused on a restricted type (`Q25007 transmute_to_restricted`). It is spelled `unsafe transmute<T>(x)`, an expression that reinterprets the bits of `x` as `T`, of the same width; `T` is restricted when it holds a field a parse would check (`int<a..=b>`, `nonzero`, an enum), so `unsafe transmute<IpHdr>(buf)` is refused and `try buf.parse(IpHdr)` is the fix (decision N14-Q168).
Quartzite, correct: `let h = buf.parse(IpHdr) catch return error.BadHeader;` (`try` and `catch` on one value is `Q15801 try_and_orelse_same_value`) -- byte order, alignment and `where` constraints are applied by the parse; `h.len` is already native and already bounded by the `where` clause.
C, correct: field-by-field `memcpy` plus `ntohs` plus a length check.
Why: one line against five; the parse is generated from the layout the datasheet or RFC states, and the "validate then re-read" TOCTOU of B26.1 is unwritable because the parsed value is a copy.

**B4.5 -- the comparison that could never be true.** *(no mined evidence; the layout bug of B4.2 is the motivating shape.)*

C:
```c
uint16_t t = raw >> 4;
if (t < 0) alarm();                          // never true; -Wtype-limits is off by default in many builds
```
Quartzite, naive: `let t: u12 = raw[15:4]; if t < 0 { alarm(); }` -- `Q29901 lint_decided_compare: 't < 0' always false by interval (stage 2)`.

Quartzite, correct:
```quartzite
layout TempReg: u16 { _: u4, temp: i12 }
if TempReg.from_bits(raw).temp < 0 { alarm(); }
```
or, for a check kept on purpose, `#[allow(lint_decided_compare, because: "defensive: a variant reads a signed sensor", expires: "2027-06-30")]` on the item.

C, correct: declare the field signed and compile with `-Wtype-limits -Werror`.

Why: a decided comparison is either dead code or a type that lies; a report-only lint would let it pass. A false positive costs one counted line, a missed one costs the alarm.

---
