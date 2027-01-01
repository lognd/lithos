# 3.2 Cards

Status: current

**B3.1 -- the shift that leaves the register.** zephyrproject-rtos/zephyr@538816fe (2026-09-16): `1u << 32` with 32 keyboard columns. lwip@eeae59ec: a version macro shifted past 16 bits on 16-bit targets. [I-8]

C:
```c
uint32_t mask = (1u << ncols) - 1;        // ncols == 32: UB on every compiler, 1 on most
```
Quartzite, naive:
```quartzite
let mask: u32 = (1 << ncols) - 1;          // ncols: int<1..=32>
```
Error: none without a width budget. `1 << ncols` is `int<2..=4_294_967_296>` and `(1 << ncols) - 1` is `int<1..=4_294_967_295>`, which fits `u32`: exact arithmetic makes the C bug a non-bug. Under `budget { width: 32bit }` (section 1's budget) the 33-bit anonymous intermediate is `R25104 intermediate_over_budget: intermediate 1 << ncols needs 33 bits; width budget 32bit; write u32.low_bits(ncols) (stage 2)`.

Quartzite, correct under a 32-bit width budget:
```quartzite
let mask = u32.low_bits(ncols);            // exact for 1..=32, no wide intermediate
```
C, correct:
```c
uint32_t mask = ncols >= 32 ? 0xFFFFFFFFu : (1u << ncols) - 1;
```
Why: the C fix is a branch to remember at every mask construction. Exact arithmetic computes 2^32 and subtracts one, so the expression the author wrote means what they meant; only a declared width budget can object, and then the message names the narrow-width spelling, which is shorter than the ternary.

**B3.2 -- the truncating `as`.** rp-rs/rp-hal@a0305235 (2021-08-08): `xosc_crystal_freq as u8` where the API wanted MHz; 12 000 000 became 0. embassy-rs/embassy@86ffc0ae (2026): a 32-bit capture register truncated to 16. [I-3] Ariane 5: a 64-bit float stored into a 16-bit integer.

Rust:
```rust
watchdog.enable_tick_generation(xosc_crystal_freq as u8);  // 12_000_000 as u8 == 0
```
Quartzite, naive:
```quartzite
board.wdt.enable_tick(board.xosc.freq);     // Hz<u32> where MHz<u8> expected
```
Error: `Q25205 quantity_type_mismatch: expected MHz<u8>, found Hz<u32> (stage 2)`. For plain integers: `R25001 narrowing_without_mode: narrowing u32 -> u8 without mode`.

Quartzite, correct:
```quartzite
board.wdt.enable_tick(board.xosc.freq.to(MHz<u8>, .exact));   // exact, else compile error
```
Rust, correct:
```rust
watchdog.enable_tick_generation((xosc_crystal_freq / 1_000_000) as u8);
```
Why: the Rust fix still has an `as u8` that truncates a 300 MHz crystal. `.to(MHz<u8>, .exact)` is one word longer and is a compile error for any crystal that does not divide evenly or exceeds 255 MHz. `as` does not exist: there is no spelling that converts without saying how.

**B3.3 -- modulo of a negative.** betaflight/betaflight@7566e415 (2017-05-27).

C:
```c
int idx = (heading - offset) % 360;        // -10 % 360 == -10 in C
table[idx];
```
Quartzite (naive and correct are the same):
```quartzite
let idx = (heading - offset) % 360;        // int<0..=359>: floor modulo
table[idx];                                 // in bounds by type
```
C, correct:
```c
int idx = ((heading - offset) % 360 + 360) % 360;
```
Why: C's `%` is remainder and inherits the dividend's sign; every wrap-around index carries the `(x % n + n) % n` idiom or has the bug. Floor modulo is what every use in the corpus wanted; `.rem` is the interop spelling. The result interval proves the index.

**B3.4 -- divide by a zero that is a valid setting.** MarlinFirmware/Marlin@241c0621 (2023): `STEPPER_TIMER_RATE / step_rate` with `step_rate == 0`. betaflight@c008d9c4 (2021): `baro_tab_size` 0 or 1, "could lead to a safety issue". Eight more rows.

C:
```c
uint32_t interval = STEPPER_TIMER_RATE / step_rate;
```
Quartzite, naive:
```quartzite
let interval = stepper_timer_rate /_ step_rate;      // step_rate: u32
```
Error: `Q45301 divisor_may_be_zero: divisor step_rate: u32 may be zero (stage 4)`.

Quartzite, correct:
```quartzite
if step_rate == 0 { return .idle; }
let interval = stepper_timer_rate /_ step_rate;      // refined to int<1..=u32.max>
// or at the source: var step_rate: nonzero u32
```
C, correct:
```c
uint32_t interval = step_rate ? STEPPER_TIMER_RATE / step_rate : HAL_TIMER_TYPE_MAX;
```
Why: same length. The guard is a proof obligation attached to the division, so moving it away or adding a second division later is a compile error. For settings the better fix is `nonzero u32` at the type, which makes the configurator reject 0 (section 25).

**B3.5 -- integer division inside a float formula.** embassy-rs/embassy@867e7997 (2026-10-06): `1000 * ((1 + bs1) / (1 + bs1 + bs2))` truncates to 0, a CAN sample-point limit never fired. iNavFlight/inav@f81d5b2f, ArduPilot@331d8653, betaflight@ce170990 same shape.

Rust:
```rust
let sample_point = 1000 * ((1 + bs1) / (1 + bs1 + bs2)) as u16;   // always 0
```
Quartzite, naive:
```quartzite
let sample_point = 1000 * ((1 + bs1) / (1 + bs1 + bs2));
```
Error: `Q25304 int_runtime_slash: runtime '/' on integers: choose /_ /^ /~ /! or .mul_div (stage 2)`.

Quartzite, correct:
```quartzite
let sample_point = (1 + bs1).mul_div(1000, 1 + bs1 + bs2, .round);
```
Rust, correct:
```rust
let sample_point = (1000 * (1 + bs1)) / (1 + bs1 + bs2);
```
Why: the Rust fix is "multiply before dividing" and is still silently wrong when the product overflows. `mul_div` is the operation named, with the intermediate width chosen from the operand intervals. Forcing a division operator to be chosen is what surfaces the bug. Under section 1's `budget { width: 32bit }`, named wide primitives are exempt from the width budget and reported.

**B3.6 -- the counter that wrapped to "checked".** [I-7] Therac-25: an 8-bit flag incremented once per setup pass; at the 256th pass it read 0, meaning "no check needed", and the collimator check was skipped.

C:
```c
uint8_t class3; .. class3++;   // 0 means "safe to proceed"; 255 + 1 == 0
if (class3 == 0) fire();
```
Quartzite, naive: `var class3: u8 = 0; class3 += 1;` -- `Q27202 decision_compound_assign_mode_missing: class3 += 1: class3 has no store mode and policy.int.compound_assign is unset; declare it sat or wrapping, or write +|= / +%=` (a std `.trap` default would be a panic site nobody wrote, refused only under `panic_sites: 0`).

Quartzite, correct: `var pending: bool = true; .. pending = false;` -- a check is a `bool`, not a counter. Where a counter is wanted: `var n: u8 sat`.

C, correct: `bool check_pending = true;`

Why: the representation was the bug. A `bool` cannot wrap; a counter that must not wrap says `sat`; a counter that must say "I wrapped" is `wrapping u8` with no ordering. None of the three can be mistaken for the others.

**B3.7 -- the 16-bit counter over a 32-bit length.** ArduPilot@5c9467044 (2021-06-10: "len is 32 bits; i may integer-wrap back to zero at 65535+1", an infinite loop on large SPI transfers), zephyr@29719b830 (2026-06-15: transfers beyond the DMA count must be split), embassy@7e3881fc [title] *(verified)*. Class N14.

C:
```c
for (uint16_t i = 0; i < len; i++) spi_xfer(buf[i]);   // len: uint32_t; i wraps at 65536, the loop never ends
```
Quartzite, naive: `for i: u16 in 0..len { spi.xfer(buf[i]); }` -- a typed loop variable is a store: `R25001 narrowing_without_mode: index range 0..len is int<0..=4_294_967_294>; does not fit u16 (stage 2)`. `dma.start(buf)` with `buf.len: int<0..=2^32-1>` on a channel whose count field is `u16`: `R25001 narrowing_without_mode: transfer length into DMA1.CNDTR (u16); split, or bound buf.len`.

Quartzite, correct: `for b in buf { spi.xfer(b); }`, or `for chunk in buf.chunks(65_535) { dma.start(chunk); }`.

C, correct: a `uint32_t` index, and a split loop written by hand.

Why: no new rule. The loop index takes its interval from the range and the DMA count is a profile type, so the narrow counter is a store that cannot be proven and the split is demanded where the hardware limit is, not discovered at 64 KiB.

**B3.8 -- the accumulator whose declared type was already right.** *(mechanism card, no mined commit.)*

C:
```c
uint32_t acc = 0;
for (int i = 0; i < 1000; i++) acc += x[i];      // x[i] <= 4095, so acc <= 4 095 000; C never asks
```
Quartzite: `var acc: int<0..=4_095_000> = 0; for i in 0..1000 { acc = acc + x[i]; }` -- `R25001 narrowing_without_mode: int<0..=4_099_095> into int<0..=4_095_000>`: the store was checked against the declared interval plus one element, with no knowledge of `i`. Every Bresenham step, running checksum and `n_done` count was refused or became a trap site.

Quartzite: compiles. The step is affine in the index (`e = x[i]: int<0..=4095>`, an indexed read of an array the loop does not assign), so the head carries `acc in i * (0..=4095)`; after the store at `i = 999`, `acc` is in `0..=4_095_000`, inside the declared type. A non-affine step (`acc = acc * 2 + x[i]`) is checked as in the naive case above (`R25001 narrowing_without_mode`), with the message naming why.

Quartzite: every store in the body counts. Two stores per iteration (`acc = acc + x[i]; acc = acc + y[i];`) sum to a step of `0..=8190`, so `int<0..=4_095_000>` is `Q25002 store_loop_carried_not_affine: acc reaches 8_190_000`; a conditional store hulls its step with 0:
```quartzite
var hits: int<0..=100> = 0;
for i in 0..100 { if s[i] > t { hits = hits + 1; } }      // step 0..=1: hits in 0..=i, not == i
let avg = total /_ hits;                                   // Q45301 divisor_may_be_zero divisor hits: int<0..=100> may be zero
```
A rule that inferred `hits == i` would accept the division, which can divide by zero in the generated code.

Quartzite: the interval after a saturating loop and after a `break` is the engine's, not the naive one:
```quartzite
var v: u8 = 0;
for i in 0..60 { v +|= x[i]; }             // x: [60]int<5..=10>; unclamped: v in 300..=600 (false); clamped: v in 255..=255
let k = 1000 /_ (v - 255);                 // Q45301 divisor_may_be_zero divisor v - 255: int<0..=0> is zero
var hits: int<0..=100> = 0;
for i in 0..100 { hits = hits + 1; if s[i] > t { break; } }
let m = y /_ (hits - 1);                   // hits after the loop is in 0..=100 (break: any exit count); Q45301 divisor_may_be_zero
```
A rule that ignored the clamp, or said nothing about the value after a `break`, would accept both, and both divide by zero on some input; both are refused with the interval the engine computed.

Quartzite: the clamp is to the interval the binding actually saturates to, which for a banded `sat` is the band, not the declared type:
```quartzite
var acc: int<0..=1000> sat(0..=100) = 50;
for i in 0..60 { acc = acc + x[i]; }      // x: [60]int<5..=10>; clamped to the declared type: acc in 350..=650 (false); to the band: acc in 100..=100
let k = 1000 /_ (acc - 100);              // Q45301 divisor_may_be_zero divisor acc - 100: int<0..=0> is zero
```
Clamping to the declared type would accept the division, and the generated code divides by zero on every input. Banded `sat` on a wider type is the ordinary case (34.5 and a 34.6 card use `sat(-12V..=12V)` on a `fixed<i16, frac: 11>` voltage).

Quartzite: the same holds when the loop is spelled with `+|=` on the banded binding:
```quartzite
var acc: int<0..=1000> sat(0..=100) = 50;
for i in 0..60 { acc +|= x[i]; }          // x: [60]int<5..=10>; clamped to the declared type: acc in 350..=650 (false); to the band: acc in 100..=100
let k = 1000 /_ (acc - 100);              // Q45301 divisor_may_be_zero divisor acc - 100: int<0..=0> is zero
```
`+|` saturates to `acc`'s type and the store then applies the band, so the binding's band is the interval either spelling saturates to.

Why: the declared type was the proof; the engine needed the one induction it already has the vocabulary for (Dafny and SPARK loop invariants, restricted to the linear case that needs no prover). The binding store modes (3.1, 10.2) remain the answer outside loops; the two compose.


**C3.10 -- the saturating product and its corners (decisions N14-L489, N14-L490, N14-L499).** `a *| b` and `x *|= e;` read as `a +| b`: the exact product, then a saturating conversion into the type of the left operand, so `a *| b` and `b *| a` may differ in type and in result. Each corner has one answer, nothing wraps and nothing is implementation-defined:
```quartzite
let a: i8 = -128;
let b: i8 = -1;
let c = a *| b;        // exact product 128; saturates to i8: 127
let d: u8 = 200;
let e: i8 = -2;
let f = d *| e;        // exact product -400; into u8: 0
let g = d *| 0;        // 0: a zero factor is exact, no conversion event
let h: u32 = 4_000_000_000;
let k = h *| h;        // Q25515 sat_product_past_63_bits: the corners of the exact product pass 63 bits
```
Why: the grammar parses `*|` and 9 defines it for floats, so a meaning for integers that differs from `+|` would be a trap; the one rule is "exact, then convert". An exact product whose corners pass 63 bits is refused by name, never wrapped; the author narrows an operand (`.to` with a mode) or gives it an interval. `*%` is not in the grammar and is refused.
