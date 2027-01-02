# 4. Quantities and time

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A quantity is a number with a unit: `mV<u16>` counts millivolts, `ms<u32>` milliseconds. The compiler knows what every unit is made of, so volts times amperes are watts, and volts plus amperes are a mistake. This page says which units there are and what goes together, how temperatures, angles and moments differ from other quantities, and how many ticks a time is.

## 4.1 What you write and what you read

```quartzite
fn power(v: mV<u16>, i: mA<i16>) -> mW<i32> {
    return (v * i).to(mW<i32>, .round);       // 5000mV * 200mA is 1000mW
}

task lamp(pressed: shared Instant, led: Output) {
    if now() - pressed.get() > 5s { led.set(false); }
}
```

The commonest mistake is a number without its unit:

```text
R25201 dimensionless_literal: `v` counts volts, and `3300` has no unit
  = fix: 3300mV
```

## 4.2 Units

| | |
| --- | --- |
| alone, or behind one of `p n u m k M G` | `m g s A V W ohm Hz K F H C N J Pa bar Ah Wh rad` |
| as they stand here | `cm hPa min h d deg rev rpm degC % ppm` |
| in the settings of a port and in fact files | `bits cycles` |

1. Capital and small letters differ, `u` is micro: `5mv` is `R25313 unit_unknown`, and the message names `mV`. A minute is `min`, a day `d` has 86,400 seconds. `%` and `ppm` are signs of plain numbers, 1/100 and 1/1,000,000 (3.2.5).
2. A unit of several parts stands in brackets: `0.2[V/A]`, `[m/s^2]<i16>`. It is read from left to right: `[V/A*s]` is `[V*s/A]`, and the other one is written `[V/(A*s)]`. No blank stands in it: `0.2[V / A]` is `R25313`.
3. `unit dps = deg/s;` gives a unit a name, `unit notch = 1.8deg;` makes one of another size. A name that the table or the program has already is `R25315 unit_name_taken`: `unit m = cm;`.
4. A type has the number behind its unit, because the number says what is stored: `Hz<u32>`, `V<f32>`. That number has no unit and no % of its own. A unit alone, `V` or `[V/A]`, is the type of an exact constant, for a `const`, a `const` parameter or a field that only constants have: `const k: [V/A] = 0.2[V/A];`. `duration` is another word for `s`. Anywhere else a unit alone is `R20102 unit_without_number`, and so is `mV<mV<u8>>`. `[U/Q]` with type parameters: 5.6.
5. `10bits` counts the bits of a port, `4cycles` the clock of the processor. They stand only where a setting (9b.2) or a sequence (16.5) asks for them; elsewhere they are `R25313`.

## 4.3 What goes together

1. Sums, comparisons and stores want one kind, else `R25301 kind_mismatch`: `v_mV + w_V` is accepted and exact (3.3), `v_mV + i_mA` refused.
2. `*` and `/` make the unit that their sides give: volts times amperes are watts, newtons times metres joules, `1 / f_Hz` seconds, and volts through volts a plain number: `3[mV/V]` is 0.003, and `x > 2` for an `x` in `[mV/V]` asks for more than 2, not for 2 mV/V. The size of a unit goes along: `mV * mA` counts microwatts.
3. To take a unit off, divide by it, and multiply to put it on: `v / 1mV` is how many millivolts `v` has, `n * 1mV` a voltage. `let n: u16 = v;` is `R25301`.
4. A range of quantities has both its ends, `v in 1V..=2V`. `1V..2V` is `R25415 range_end_open`: there is no last voltage below 2V.

## 4.4 Temperatures and moments

`degC<T>` and `Instant` are *points* of a scale. The zero of such a scale stands where somebody has put it: 20degC is not twice 10degC, and noon is not twice six o'clock. What lies between two points is a *difference*, `K<T>` or a duration, and that is a quantity like others.

| Written | Gives |
| --- | --- |
| `t1 - t2` | a difference: `20degC - 15degC` is `5K` |
| `t + d`, `d + t`, `t - d` | a point: `20degC + 5K` is `25degC` |
| `t1 < t2`, `t in a..=b`, `min`, `max`, `clamp` | for points of one scale |
| `t1 + t2`, `2 * t`, `-t`, `abs(t)`, `t > 5K`, `let t: degC<i16> = 5K;` | `R25303 point_and_difference_mixed` |

1. The mean of two temperatures is `t1 + (t2 - t1) / 2`. The sum of many starts with differences: `sum += t - 0degC`.
2. A minus sign directly in front of a number belongs to it: `-5degC` is five degrees below zero. With a member behind the number it is refused (2.6): write `(-5degC).lo` or `-(5degC.lo)`.
3. In a unit of several parts stands `K`: a gain is `4[%/K]`, and `[degC/s]` is `R25303`.

## 4.5 Angles

1. `deg`, `rev` and `rpm` count turns: `1rev` is `360deg`, `1rpm` is `6[deg/s]`. `rad` counts radians. How many of them make a turn is no fraction, so no exact number goes over from one to the other: `a_deg + b_rad` is `R25314 angle_unit_mismatch`.
2. An `f32` does: `w.to([rad/s]<f32>, .round)` multiplies by the `f32` nearest to the factor. And a constant beside an `f32` takes its unit: `w > 90[deg/s]` with `w: [rad/s]<f32>`.
3. An angle does not vanish by itself. The speed on a circle is `w * r / 1rad`, and turns in a minute become a frequency as `n / 1rev`. Without the division it is `R25314`.
4. `rot2<u16>` is an angle that goes round. It counts 65,536 steps to a turn, and behind the last one comes the first. An encoder gives it.

| Written | Gives |
| --- | --- |
| `a + b`, `a - b`, `-a`, `a + 90deg` | an angle that goes round |
| `a.wind(7)` | seven times the angle, for a motor with seven pairs of poles |
| `a.signed()` | a number, from `-0.5rev` to below `0.5rev`; so `(b - a).signed()` is the short way from `a` to `b` |
| `x.to(rot2<u16>, .round)` | the angle of a number in `deg` or `rev`; whole turns fall away |
| `a == b`, `sin(a)`, `cos(a)` | a truth value; numbers (21a.3) |

5. A constant beside it is a whole number of steps, else `R25009`: `a + 1deg` would be 182.04 of them. All other uses, `a > 90deg`, `a * 7`, `a.to(deg<u16>)`, are `R25214 angle_goes_round`: 270deg and -90deg are one angle, so it has no size. Accepted is `a.signed() > 90deg`.

## 4.6 Time

1. `now()` gives an `Instant`, the count of ticks since the tasks started (10.6). `static last: Instant = .zero;` begins there. The difference of two is a duration with a sign: a moment that another task has stored can be the later one.
2. An `Instant` has 64 bits. Its sums stay at the ends of the range, which are 146,000 years away even with a tick of 1us, so `let due: Instant = now() + 5s;` is accepted.
3. What is added to an `Instant` is a whole number of ticks. With a tick of 1ms `t + 2.5ms` is `R25009`, `t + d.to(ms<u32>, .ceil)` accepted for a `d: us<u32>`. A comparison takes any duration: `now() - t > 2.5ms`.
4. A difference can need all 64 bits. To store or multiply it, give it a type: `(now() - t).to(ms<u32>, .sat)`.

What a time in the program is in ticks, `f` being the frequency of the tick and `f_max` the highest one inside the band of its clock:

| Written | Ticks |
| --- | --- |
| `every d` | `d * f`; if that is no whole number, `Q34808 period_not_whole_ticks` |
| `sleep(d)`, `within d` | `ceil(d * f_max) + 1` |
| `every >= d`, `age ..=d` | 10.5, 13.7 |

A wait is never shorter than its time. Between the call and the first tick there can be nothing at all, so `N` ticks are only sure to last `N - 1` periods, and the shortest period is `1 / f_max`. With a tick of 1kHz +/- 1% `sleep(100ms)` counts 102 ticks and lasts 100ms to 103.1ms. One tick less could last 99.01ms.

## 4.7 `f32` in another unit

`x.to([m/s]<f32>, .round)` of a speed in `[km/h]` is `x * 5 / 18`: times the whole number above the line of the factor, then by the one below it, and each step gives the nearest `f32`. A count first becomes an `f32`. The product needs room: with a plain `[km/h]<f32>` this is `R25001`, with `[km/h]<f32<0..=400>>` accepted.

## 4.8 What this rests on

- `ref/quantities.py` judges one line, as `ref/number_law.py` does: names with their types, an expression or a store, inputs. A compiler gives the answers of `ref/quantities.txt`; there are 499. The table of units stands in `ref/lines.py`.
- `ref/quantities_attack.py` knows neither kinds nor points. It knows that nature does not ask in which units one counts. So it computes each line once more in worlds with another metre, second, ampere, kelvin, radian and turn, with the zero of the scales elsewhere and with whole turns added to angles that go round. Of 110,000 random lines none that was accepted changed its meaning there.
- For turns, radians and other units in `f32` it asked the floating point unit, 125,000 times. 21,000 waits with a random phase, on a clock that wanders inside its band, were never too short, and none would have been long enough with one tick less.

Not claimed: that two quantities with the same unit are the same thing, such as a torque and an energy, or the voltages of two nets; that the clock keeps inside its band.
