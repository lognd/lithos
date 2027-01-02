# 7. Quantities and units

Status: current

Since 1.0: [4. Quantities and time](../1.0/04_quantities_and_time.md) goes before this text.

## 7.1 Rules

- A quantity type is: exact compile-time magnitude (the one magnitude rule, cited by 11.1 and 36.2: a rational times pi^k, k an integer, pi symbolic; k = 0 is a plain rational and a power of ten is one; a sum of terms with different pi powers, a mixed `rad` and `deg` sum (`0.5rad + 1deg`), `sin(15deg)` and `sqrt(2) * 1rad` are not of that form, so `Exact` is not closed under `+`, `sqrt` or `sin` and `cos` away from multiples of pi/2: where a proof needs an exact value (a `box`, an `at:`, a `require`, a tolerance center) such a magnitude is `R25220 pi_powers_inexact` (the code covers every magnitude outside rational times pi^k in a proof position, not sums only), with the fix "write one unit when the value is one (`15deg + 5deg` is `20deg`) or use a tolerance (`pi/2 +/- 0.1rad`)"; a mixed `0.5rad + 1deg` has no exact single-unit spelling, so the tolerance is its only fix; and it is never rounded silently; outside a proof position it is a runtime or solver-pack value and the outward rounding of 11.1 applies there), a dimension vector over the bases of the `regolith::units` table (the 7 SI bases, the angle base `rad`, the count bases `Sa`, `count`, `cycles`, `levels`, `bit`, and bases a kernel version registers; CANON K22, [regolith](../../lithos/04_regolith/README.md) 4.3), a *kind*, an absolute/delta flag, and a runtime representation. Runtime types read `Hz<u32>`, `mV<i16>`, `degC<fixed<i16, frac: 4>>`, `rad<f32>`, `[rad/s]<f32>`: a unit head that is one table symbol may be written without brackets (`Hz<u32>` is `[Hz]<u32>`, the spelling regolith prints), and a compound unit is bracketed (`[rad/s]<f32>`). A quantity type head always carries its representation: bare `Hz` in a type position is `R20102 unit_without_number: Hz has no representation; write Hz<u32>` (machine-applicable fix-it). There is no default width: a width is a decision, and rule 17 has no third kind of default (B7.5).
- Dimension mismatch: `R25301 kind_mismatch`. A bare number where a quantity is expected is `R25201 dimensionless_literal` (`sleep(1000)`, B7.2; the fix-it writes the unit after the number). Kinds refine a dimension and never convert implicitly: ticks of clock C vs D, bytes vs counts, torque vs energy, `baud` vs `Hz` (`baud` is a kind of the dimension `Hz`, not a plain unit); a kind mismatch is `R25301 kind_mismatch` (also for energy against torque, 40.8). `x.value_in(u)` is the number of `u` in `x`, in `x`'s representation scaled to `u` (exact, or `x.value_in(u, <rounding>)` with a rounding word of 8.1 where the scale is not exact or, in an integer or fixed-point representation, the result is not representable; regolith 4.3), and `u.of(r)` makes a quantity of `r` units of `u`; they are the explicit exits and entries of the unit system (formatting and literal compares stay in units) (foreign C, 41.10a). `x.to(K)` is the explicit conversion, and `x.to(K, method)` where the kind family names a method (`.to([rad/s])` multiplies by an exact `2*pi rad`); which cross-member operations a family admits is a row of the regolith kind table, never a quartzite rule.
- The angle exponent catches the missing 2*pi: `rpm` vs `rad/s` is `R25314 angle_unit_mismatch` (CANON K22), and an operation that drops the exponent (`omega * r` with `omega: rpm`, `r: m`) is `R25304 angle_exponent_lost`, whose fix-it is `omega.tangential(r)` (the regolith call that consumes one radian explicitly); electrical vs mechanical angle with `pole_pairs`. `theta_m.wind(k)` is the exact `k`-fold cover on `rot2` and yields kind `electrical`, which is not accepted where a mechanical angle is expected (14.3, B14.4).
- Absolute vs delta (key idea): `degC` vs a difference in `K` (`5K` in a difference slot or beside the other operand, `let d: K<delta> = 5K;` elsewhere, 2.3), `Instant` vs `Ticks`, `rot3` vs `so3`. Absolutes cannot be added to each other or scaled; absolute minus absolute is a delta; absolute plus delta is an absolute. A literal in a delta slot is a delta (2.3).
- Count vs ratio: a count from a ratio needs a rounding word.
- **Arithmetic in a body (decision N14-Q296).** Every number of a `fn` or task body carries its dimension and kind beside its interval and scale (8.1), from its declared type or its literal's unit; a bare number is dimensionless. `+`, `-`, a comparison, `min`, `max` and a store need one dimension and kind (`R25301 kind_mismatch`; a bare literal against a quantity there is `R25201 dimensionless_literal`) and one scale (`Q25505 fixed_scales_mixed`: a runtime `x_mV + y_V` is written with `.to`). `*` and `/` multiply and divide dimensions by the kind table of regolith 4.3, so `V / V` is a ratio and `1/2 + v / v_bus_nom` is legal. `sin` and `cos` take a `rot2` or an angle and give a dimensionless value.
- Runtime comparison of a quantity with a literal is one integer compare: the literal converts at compile time into the variable's representation.
- Every unit is a row of the one `regolith::units` table (CANON K22), shared with cuprite, galena, hematite and fluorite; quartzite keeps no unit table and no unit list of its own. A program may write `unit dps = deg/s;`, an alias over the table that adds no dimension, kind or base unit ([syntax](../../lithos/03_syntax/README.md)); `kind` is a kernel notion and no `.qz` token. The units quartzite programs use most (`V A ohm F H C W dBm bit B ppm baud`, and the time units `ns us ms s min h d` with `d` exactly 86400 s and `m` never a minute) are rows of that table; prefixes are case-sensitive (`mV` millivolt, `MV` megavolt), and a unit not in the table is `R25313 unit_unknown`.
- Runtime angles have no default representation: a binary angle is written `rot2<u16>` (`wrapping u16` in `rev`), a float angle `rad<f32>`; a bare `rot2`, or an angle unit head with no `<..>` in a type position, is `R20103 angle_untyped: theta has no representation; write rot2<u16> (binary, wrapping) or rad<f32>` (B7.5). `.to(deg<f32>)` is the conversion.
- Formatting: `print("{v:mV} {t:.1degC}")`.
- Units extend to vectors and matrices per row and column (section 14.2) and to transfer-function coefficients (section 34).

## 7.2 The engineering kernel owns the units

Quartzite does not implement units, dimensions, intervals or affine forms itself; it links the regolith kernel (section 36; [regolith](../../lithos/04_regolith/README.md)) shared with cuprite, galena, hematite and fluorite. The unit table, its schema, magnitudes, prefixes, the angle exponent, `Sa` and affine temperature are owned by `regolith::units` (CANON K22): one table, loaded once per kernel build from the kernel's `units.toml`, and one lexer for unit literals shared by every front end. Quartzite registers kinds at kernel build time (a `Ticks<C>` per declared clock, a `Counts<adc>` per converter, `rot2<electrical>`) through the kernel's product registration; products add rows, never rules. Consequence for this spec: the literal grammar of 2.3, the dimension and kind lattice, the absolute/delta rule, the angle-exponent rule and the log-view rule below are kernel rules, stated here because the language exposes them, and the kernel's codes (`R25201 dimensionless_literal`, `R25301 kind_mismatch` to `R25314 angle_unit_mismatch`, `R20102 unit_without_number` to `R20104 rotation_representation_missing`) are what a quartzite build prints for them; a dimension mismatch prints `R25301 kind_mismatch` (7.1). Where a sentence of this section and regolith 4.3 differ, regolith governs.

## 7.3 Logarithmic units are views

`dB`-family units are views of linear quantities: the stored and computed value is linear; `dB` affects parsing, printing and one legality check. Unreferenced log units view ratios (`dB`, `dBc`, `dBi`); referenced ones carry a reference and view a quantity of its dimension (`dBm` is 1 mW, `dBuV` is 1 uV). A sum of log terms is legal iff, after cancelling subtracted references against added ones, at most one referenced term remains: `p_tx + g_ant - l_path` (dBm + dBi - dB) is a power; `dBm + dBm` is `R25206 db_in_sum` (the linear product mW^2 is not a power). Interval corners commute with the view, so margins are computed linear and may be printed in dB. A bare `20dB` literal with no stated kind is not accepted, and a `dB` view added to a linear ratio is `R25309 db_ratio_mixed`.

## 7.4 Cards

**B7.1 -- a time used as a frequency.** iNavFlight/inav@3f5b320d (2023): `looptime * 0.5f` (us) used as a Hz cutoff. zephyr@d22d1c39, @34a4ee2d, betaflight@d5df7a5f (mm vs cm): 40 rows. [I-5] Mars Climate Orbiter: lbf-s where N-s was expected.

C:
```c
float cutoff_hz = MIN(cutoff_setting, getGyroLooptime() * 0.5f);   // looptime is in us
```
Quartzite, naive:
```quartzite
let cutoff: Hz<f32> = min(cutoff_setting, gyro.looptime * 0.5);   // looptime: nonzero us<u32>
```
Error: `R25301 kind_mismatch: min(Hz<f32>, us<f32>): dimensions s^-1 vs s (stage 2)`.

Quartzite, correct:
```quartzite
let nyquist = 1.div(gyro.looptime, .round, to: Hz<f32>);   // a.div(b, rounding, to: T), 8.1
let cutoff = min(cutoff_setting, nyquist * 0.5);
```
C, correct:
```c
float cutoff_hz = MIN(cutoff_setting, (1000000.0f / getGyroLooptime()) * 0.5f);
```
Why: the C fix has a magic `1000000.0f` encoding "looptime is in us" a second time. `1 / us` *is* MHz; the one extra word names the rounding C does silently.

**B7.2 -- `delay(1000)` for one millisecond.** iNavFlight/inav@0e49288e (2023), pico-sdk@d45a0903.

C: `delay(1000);  // "SD card needs 1 ms after power up"`
Quartzite: `after 1ms { sd.init(); }` or `sleep(1ms)`. `sleep(1000)` is `R25201 dimensionless_literal: 1000 has no unit where a duration is expected; write the unit after the number, for example 1ms`.
Why: the unit is one keystroke longer than the bare integer and removes the off-by-1000 class. No std function takes a unitless time, frequency, voltage or length.

**B7.3 -- the ADC clock above its datasheet maximum.** PX4/PX4-Autopilot@63ac56ae (2017), betaflight@6888de51 (2014), modm@0be55456, SpenceKonde/ATTinyCore@76ae3e23. 20 rows. [I-47]

C:
```c
RCC->CFGR |= RCC_CFGR_ADCPRE_DIV2;       // 36 MHz at 72 MHz PCLK2; limit 14
```
Quartzite, naive: `let adc = board.adc1.claim(continuous, min_sample_time: 1.5us, clock: 36MHz..=36MHz);` -- `Q06104 clock_peripheral_limit_exceeded: ADC1 clock PCLK2/2 = 36MHz +/- 50ppm exceeds limit 14MHz (stage 0)`.

Quartzite, correct: `let adc = board.adc1.claim(continuous, min_sample_time: 1.5us);` -- prescaler chosen from the clock tree; or `board.adc1.claim(continuous, min_sample_time: 1.5us, clock: ..=12MHz)`.

C, correct (PX4): a `#if` ladder over `STM32_PCLK2_FREQUENCY / 2, / 4, ...` with `#error` at the end.

Why: the ladder is per peripheral per chip with the limit typed again. Rule 6. The `+/- 50ppm` is the crystal's tolerance (crystals are specified in tens of ppm) and matters when the nominal is just under the limit.

**B7.4 -- the link budget that added two powers.** *(no mined commit; keywords: dBm, link budget, sensitivity, margin.)*

C: `int margin_db = p_tx_dbm + p_rx_dbm - path_loss_db;   // two absolute powers added`
Quartzite, naive: `let margin = p_tx + p_rx - l_path;` -- `R25206 db_in_sum: dBm + dBm: linear product mW^2 is not a power`.
Quartzite, correct: `let margin = p_tx + g_ant - l_path - p_sens;` -- (dBm + dBi - dB - dBm) is a ratio, printed in dB.
C, correct: the same arithmetic with the right operands; nothing in C distinguishes them.
Why: the log view makes the classic link-budget slip a dimension error without making dB arithmetic any longer to write.

**B7.5 -- the width the compiler chose.** *(no mined evidence; mechanism card. Keywords: uint32_t frequency overflow, angle representation, quaternion vs matrix.)*

C:
```c
uint32_t f = clk_hz * mult;                  // the width came from a typedef nobody re-read
```
Quartzite, naive: `fn set_rate(f: Hz) { .. }` -- `R20102 unit_without_number: Hz has no representation; write Hz<u32> (stage 2)`; `var theta: rot2 = ..` -- `R20103 angle_untyped: theta has no representation; write rot2<u16> (binary, wrapping) or rad<f32>`; `shared att: rot3<f32>` -- `R20104 rotation_representation_missing: rot3<f32> has no repr; write rot3<f32, repr: quat> or repr: mat`.

Quartzite, correct:
```quartzite
fn set_rate(f: Hz<u32>) { }  // ..
var theta: rot2<u16> = rot2.zero;
shared att: rot3<f32, repr: quat> = rot3.identity;
```
C, correct: the same widths, written in the typedefs and checked by review.

Why: width, signedness and representation decide overflow, wrap and cost, so they are decisions, not spellings. A few characters per declaration buy a type that says what it stores, and a fix-it writes them.

---

