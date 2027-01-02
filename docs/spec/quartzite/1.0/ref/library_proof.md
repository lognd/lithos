# Proof of the promises of 21.3 to 21.6 and 21a.2

Status: current | it belongs to the pages that name it

`near(v)` is the whole number next to `v`, a half away from zero. It never falls when `v` rises, and `near(n) = n` for whole `n`. `F = 32768`. All states are whole numbers of fine steps. Assumed: the function is called with the period that it was built for, and no step of 21.3 leaves 64 bits (that is checked when the program is built).

## pid

Let `L <= H` be the limits of the call in fine steps. They are whole steps of the output, so multiples of `F`: for `pid` by the rounding of `limits` to the inside, for `pid_within` because `room` is a whole number of steps; there `L <= 0 <= H`, since `cfg.limits` holds 0 and `room` counts at least 0.

**The output is inside.** It is `near(clamp(v, L, H) / F)`, and `L / F`, `H / F` are whole.

**The integral is inside.** Step 1 puts it there, and step 5 keeps `i` or clamps.

**Held, it moves only to the inside.** Let `v > H`. If `g > 0` the integral stays `i`. If `g <= 0` it becomes `clamp(i + g, L, H) <= i`, because `i + g <= i` and `L <= i`. For `v < L` with the signs turned.

**It leaves at once.** Let `kd = 0`, all gains above zero or zero, `r - y < 0` and `a * (y - r) >= F`. Then `p = near(a * (r - y)) <= -F`, so `v = p + i <= H - F`, and the output is at most one step below the upper limit, or at the lower limit if that is nearer. For the other sign and for gains below zero in the same way.

**It does not stand still.** `ki` is 0 or `abs(b) >= 1/2`. In the second case an error of `e != 0` steps gives `abs(b * e) >= 1/2`, so `g != 0`. The integral changes by at least one fine step unless `v` is beyond the limit toward which `g` goes, or the integral is at that limit.

**No jump by other gains.** The state holds `i`, a part of the output, and `f`, a measurement. For the same `r`, `y` and state two settings give outputs that differ by the difference of their `p` and of their `d`, up to the rounding. Both are 0 for `r = y` and `f = y`.

**The rounding costs less than a step of the measurement.** `g` is within 1/2 of `b * e`. The integral is so the exact one of a measurement that is wrong by at most `1 / (2 * abs(b))` steps, at most one step.

## lowpass

Let `D = x - f`, `k = period / (tau + period)`, so `0 < k <= 1`. For `D > 0` the call moves `f` by `ceil(k * D)`.

**Never past, never still.** `D` is whole and `k * D <= D`, so `1 <= ceil(k * D) <= D`. For `D < 0` the same with `floor`. For `D = 0` nothing moves.

**The way.** What is left is `D - ceil(k * D) <= (1 - k) * D`. After `n` calls with the same `x` it is at most `(1 - k)^n * abs(D)`. The output is `x` as soon as this is below half a step, `F / 2`.

**Beside the exact filter.** Let `h` be the state of `h + k * (x - h)` without rounding, from the same start. The difference `f - h` becomes `(1 - k) * (f - h) + u` with `abs(u) < 1`. So it stays below `1 + (1 - k) + (1 - k)^2 + .. = 1 / k = tau / period + 1`.

**An even rise.** If `x` grows by `s` a call, `x - h` before the call tends to `s / k`, after it to `s / k - s = s * tau / period`: the way that `x` makes in the time `tau`.

## rate_limit

Let `up' = floor(up * period)` in fine steps, at least 1. A call moves the state by `clamp(x - f, -down', up')`.

**Not faster, arrives.** `up' <= up * period`; the state never passes `x`; it moves by at least one fine step while `x != f`. It is slower than asked by less than one fine step a call, since `up' > up * period - 1`.

**The output.** Its two values are `near(f / F)` and `near(f' / F)`. They differ by less than `abs(f' - f) / F + 1`, or by exactly this much where both are halves on two sides of zero: from -0.5 to 39.5 the output goes from -1 to 40.

## circle_rest

`c = isqrt(r*r - x*x)` has `c*c <= r*r - x*x < (c + 1)*(c + 1)`: the first is the promise, the second says that no larger step would do. `isqrt` tries the bits from the highest to the lowest and keeps each one whose square still fits; the numbers whose square fits are `0..=c`, so what is kept is `c`.
