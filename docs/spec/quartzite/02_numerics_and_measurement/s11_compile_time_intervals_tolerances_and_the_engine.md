# 11. Compile-time intervals, tolerances, and the engine

Status: current

## 11.1 Rules

Since 1.0: [4a. Bounds, and what is printed](../1.0/04a_bounds_and_printing.md) goes before this text.

- `a ..= b`, `x +/- d` (absolute quantity or relative `%`/`ppm`), `x.tol(-5%, +10%)`. Compile-time values. `.lo .hi .nominal .width .contains .within .overlaps`. An indeterminate comparison or an interval used as a number is `Q25402 interval_compare_indeterminate` and `R25403 range_as_number` and the message prints the worst case. No `==` on intervals.
- **One interval spelling** (family-wide, CANON K15): an interval value is written only as a range, `a..=b` (closed; outward-rounded when the ends are not exact in the carrier) or `a..b` (half-open, for integer ranges and indices), in every product of the family and in artifact records. `[a, b]` is a vector or matrix literal (14) and never an interval: in a position whose expected type is an interval or a range (`in`, a `sat(..)` band, a tolerance, a `box`, an `at:` bound) it is `R10317 bracket_as_interval: [0V, 5V] is a vector literal; write 0V..=5V` (B11.6). `a..b` on a non-integer quantity is legal but reported (`report` severity): "half-open quantity interval; did you mean `..=`". The rule is one spelling per meaning: `..` already means a range in every position of 2.4, and a bracket pair already means a vector.
- **Engine**: affine forms over source variables (the kernel's `Affine`, section 36): shared sources cancel, linear chains are exact, nonlinear operations fall back to an interval hull marked conservative; disc variables (`u^2 + v^2 <= 1`) exist for position tolerances. One engine serves integer refinement (`assume` shrinks a form), float error tracking (section 9), measurement uncertainty (section 12), tolerance arithmetic (clock trees, baud, dividers), timing bounds (section 21.3: cycle counts are intervals; a budget check is an interval comparison), transfer-function coefficients (section 34) and the circuit model of nets (section 16.4).
- **Number model.** Everything that enters a compile-time proof is exact (the magnitude rule of 7.1, rational times pi^k, so `15deg` and `pi` enter a proof); `f64` with outward rounding appears only inside solver packs and comes back marked conservative. Equality legality follows: exact values compare, inexact ones only through tolerance forms. (Section 36 states the one number model behind this.)
- Datasheet values enter as bounds only. `typ` may be quoted in docs and logs; it never enters a proof (CANON K31: a typ-only row imports at grade `estimated` and never closes a row whose outcome is `proved`).
- **Statistical posture.** Every compile-time result above is worst-case: a corner or an affine hull (the band's `.wc`), and that is the only bound under which a quartzite rule or obligation is proved. The engine also runs the kernel's sensitivity pass ([regolith](../../lithos/04_regolith/README.md) 4.4): the expression is evaluated once in dual numbers at the nominal point, one derivative slot per tolerance source (the kernel's `Affine` already carries the partials, so no sampling is needed); the pass is first-order at nominal, exact for the smooth operations, and at a kink (`min`, `max`, `abs`, saturation, rounding division) it takes the larger one-sided partial and records the kink. Two accessors expose it. `y.sens` is the table `source -> s_k = (d y / d x_k) * t_k` in `y`'s unit, ordered by `|s_k|`, kinks listed. `y.stat(k sigma)` is the root-sum-square band `k * sqrt(sum_g (sum_{j in g} (d y / d x_j) * sigma_j)^2)` over correlated groups `g` (singletons for independent sources), with `sigma_j = t_j / k_j` for a source declared `~ norm(k_j sigma)` and `t_j / sqrt(3)` for `~ uniform`; it needs a distribution on every tolerance source (`30k +/- 1% ~ norm(3sigma)`; a source without one is `R25409 stat_without_distribution`), every source symmetric (`R25411 ksigma_on_asymmetric`), and the confidence written (`R25412 rss_confidence_missing`). Both accessors are typed `Stat<Q>`, which is neither a number nor an interval: it has no `.lo`, `.hi`, `.contains` and no comparison with a number or an interval, so it cannot be mistaken for the bound it is not. **A statistical result never passes as a bound.** It can be printed, logged, put in the report and ordered against another `Stat` (the only comparison it has, used for ranking sources); in any position that needs a bound (a condition, an `assert`, a `match` guard, a `require`, a `hyst` band or threshold derivation, a `settle(to:)`, a `step budget`, a profile limit, the proof of an obligation row, a `.cmp(..)` arm, or any `+/-` whose value a proof reads) it is `R25416 stat_in_bound_position: statistical result where a bound is required`, and the message prints the worst-case value beside it. A claim may be written `at rss(k sigma)` (regolith 4.4): its outcome is graded `estimated` (posture `statistical(k sigma)`) and is never `proved`; it is refused on a `hard_limit` claim (`R25407 rss_on_hard_limit`) and at a kink not waived with `assumed(rss_kink, because:, expires:)` (`R25408 rss_kink`), and it never mixes with `.wc` (`R25410 stat_mixed_with_wc`). The posture is per expression, not per program: there is no `runtime { posture: statistical }`, because a program-wide switch is exactly how a worst-case check turns into an expected-case one without anyone writing it down. The statistical band is reported next to the worst-case band so that the author sees which source carries the band and how far the guaranteed band sits from the likely one, and it is the band `measured` evidence is compared against: a `qz profile conform` measurement that lands outside `.stat(3sigma)` but inside `.wc` is noted, not failed. The accessors are v0 surface (the sensitivity pass is part of the kernel's v0 engine); a program that never writes them loses nothing a claim depends on.

## 11.2 Cards

**B11.1 -- the baud divisor that truncates.** abcminiuser/lufa@a71820b2 (2010), Optiboot@87a0cdb5, modm@f00bfa40, arduino/ArduinoCore-avr@5927754a.

C: `#define UBRR_VAL (((F_CPU / 16) / BAUD) - 1)        // 16 MHz / 115200: 7.68 -> 7 -> 125000 baud, 8.5% error`
Quartzite, naive: `let uart = board.usart1.claim(baud: 115_200);` -- `Q06101 clock_baud_unreachable: USART1 at 115_200 baud from 16MHz +/- 50ppm: achievable 125_000 (ubrr=7) or 111_111 (ubrr=8), error 8.5% / 3.5%; limit 2% (profile) (stage 0)`.
Quartzite, correct: `board.usart1.claim(baud: 76_800, frame: .8n1, tx_queue: 64)` (ubrr=12, 76923 baud, +0.16%), or a 14.7456 MHz crystal, which divides 115200 exactly; `(baud: 115_200, double_speed: true)` gives 117647 baud (ubrr=16), +2.1%, still over the 2% limit. The message lists what works.
C, correct (lufa): `#define UBRR_VAL ((((F_CPU / 16) + (BAUD / 2)) / BAUD) - 1)` -- rounds, says nothing about the 3.5%.
Why: the baud error budget is a profile fact, the crystal tolerance a board fact; the proof is an interval comparison with no runtime.

**B11.2 -- the `static_assert` that cannot fail.** modm-io/modm@1a66ad64 (2016), iNav@958f4a0a.

C++: `static_assert(prescaler > 0, "unsupported bitrate");   // unsigned; always true`
Quartzite: `let can = board.can1.claim(bitrate: 500kbaud, sample_point: 87.5%);` -- when impossible: `Q06106 can_bit_timing_unreachable: CAN1 bit timing: no (prescaler, bs1, bs2) with tq in 1..=16 reaches 500kbaud +/- 0.5% from 42MHz APB1; nearest: 480kbaud`.
Why: the bit-timing search is a profile algorithm over intervals; the user names the outcome.

**B11.3 -- the PLL base valid for one crystal.** Klipper3d/klipper@5001983d (2025), @28e41806, ArduPilot@ddb991d9, modm@94f55022. 15 rows. [I-47]

C: `#define PLL_BASE 5000000          // only right for a 25 MHz crystal`
Quartzite: `clock sysclk = 480MHz from board.hse;` -- `Q06102 clock_pll_unreachable: no PLL1 configuration from 24MHz +/- 20ppm reaches 480MHz with VCO in 192..=836MHz and PLLM 1..=63`, or `Q06103 clock_bus_limit_exceeded: APB1 at 240MHz exceeds 120MHz limit`, or `Q06105 clock_flash_wait_states: flash wait states 2 at 480MHz below the required 4`.
Why: the clock tree is a constraint problem the profile solves; every one of the 15 rows was a human solving it once. Flash wait states are part of the same solve.

**B11.4 -- the divider calibrated on one board.** PX4/PX4-Autopilot@178b0f73 (2014-07-21: px4io battery voltage, "measured slope 4585" from one board's data replaced by the "nominal theoretic slope 4593" and an intercept of 0; local clone), MarlinFirmware/Marlin@653c847b (2022-03-17: the MKS TinyBee's thermistor ADC runs from a 2.5 V reference and the HAL divided by 3300; local clone).

C: `unsigned mV = (16646 + (counts * 4585)) / 1000;   // slope and intercept fitted on one board; the next board's divider and reference are not that board's`
Quartzite, naive: `let mv = adc.read(4) * 4585 / 1000 + 17;` -- `Q25212 adc_counts_arithmetic: Counts<adc0> * int: counts have no voltage; declare a sensor with a reference (stage 2)` (B12.1's refusal).
Quartzite, correct:
```quartzite
let batt = board.adc0.ch(4).sense(ref: board.vdda, rails: 3, noise: 2count, bandwidth: .dc assumed(because: "battery", expires: "2027-06-30"), divider: board.batt_div.ratio, map: |counts| (counts * ref / divider).div(1024, .round, to: mV<u16>));   // r1, r2 and vdda tolerances with their ~ norm(3sigma) are board facts
match (batt.read() catch return).cmp(3300mV) { .below => low_battery(), _ => {} }
// report: batt threshold 3300 mV = 1024 counts, conservative band 989..1061 counts (+/- 118 mV);
//         statistical: .stat(3sigma) 23.2 counts (+/- 74.7 mV); .sens vref -20.5, r2 +7.7, r1 -7.7 counts
```
Quartzite, refused: `require ripple: batt.band(3300mV).stat(3sigma) < 100mV;` -- `R25416 stat_in_bound_position: statistical result where a bound is required: .stat(3sigma) 74.7 mV is a spread, not a bound; the worst-case band is +/- 118 mV (stage 2)`.
Why: a slope fitted on one board is one sample of the stack-up; the compiler derives the threshold's band from the schematic's tolerances (B12.1) and prints the statistical band and the sensitivity table beside it so the author sees that the reference, not the divider, carries the band. The worst-case band is what the `hyst` check (10.2) and the threshold use; the statistical one is reported and proves nothing. PX4's own commit says why the fit was wrong: the nominal slope differs from the measured one by 0.17%, under one resistor's tolerance, and the fitted 17 mV intercept was that one board's offset. [example values]

**B11.5 -- the settle computed from nominal R and C.** klipper@80943d3 (2023-01-11: H7 sample times "not long enough" for the higher-impedance sources), betaflight@4e3ab221 (2014-05-30: sample time raised to 239.5 cycles) *(verified; the same evidence as B16.3, read for a different lesson)*.

C: `#define ADC_ATICKS 0b100   // Tsamp 64.5 cycles: enough for the nominal source impedance, not for the real one`
Quartzite: `sel.set(ch); let v = try temp.read();` -- the settle is `net.tf(sel, adc_in).settle(to: 1lsb)` as in B16.3, and with `1k +/- 1% ~ norm(3sigma)` and `100nF +/- 10% ~ norm(3sigma)` it is 924 us, the worst corner, not the nominal 832 us (after a nominal settle the worst-corner reading is still 2.3 LSB short). The report prints beside it `statistical: .stat(3sigma) 83.6 us; .sens c 83.2 us, r 8.3 us`, so the author sees the capacitor's tolerance is the whole band and a 5% part halves it.
Quartzite, refused: `settle(to: 1lsb, within: tf.settle_time.stat(3sigma))` -- `R25416 stat_in_bound_position: statistical result where a bound is required`.
Why: a settle is a guarantee, so it takes the corner; the statistical band is what the part will usually do, which is the number a developer who picked "64.5 cycles by feel" was implicitly using, and the sensitivity table says which tolerance to buy down. [example values]

**B11.6 -- the bracket that was a vector.** *(no mined evidence; family literal rule, CANON K15; keywords: interval syntax, range literal, bracket interval.)*

C: `const float band[2] = {0.0f, 5.0f};   // "an interval" by convention; the code compares against band[1] as if it were the low end`
Quartzite, naive: `require v_range: v in [0V, 5V];` -- `R10317 bracket_as_interval: [0V, 5V] is a vector literal; write 0V..=5V`.
Quartzite, correct: `require v_range: v in 0V..=5V;`.
C, correct: `struct range { float lo, hi; }` with named fields.
Why: a two-element vector and a closed interval differ in every operation (`*` is element-wise on one and outward-rounded on the other); one spelling each keeps them apart.

---

