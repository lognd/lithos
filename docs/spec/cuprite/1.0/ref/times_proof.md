# Why the formulas of page 06 are enough

Status: current | it belongs to the pages that name it

Assumed: every part lies inside the numbers of its file; resistors, capacitors and coils are linear; the voltage in front of `r_src` stands still while a sample is taken; an amplifier moves with its slope at most and otherwise as one time constant.

**A converter without a capacitor.** Two capacitors, `c` at the pin and `c_sh` behind `r_ain`. Write `x` for their distances from the source voltage. A network of resistors and capacitors has `C x' = -G x` with symmetric `C`, `G`. In coordinates in which `C` is one, `x` is a sum of decays, one for each eigenvalue, and the part of `c_sh` in its own decay has a square as its coefficient. So a charge that only `c_sh` lacks decays with positive coefficients that add up to one, and never more slowly than with the largest time constant `T1`. The sum of all time constants is the trace of `G^-1 C`: `r_src * c + (r_src + r_ain) * c_sh`. So `T1` is below this sum, and after `k` times the sum at most `exp(-k)` is left, `2^-(bits + 2)` of the reference: a quarter of a count. What an earlier sample has left at the pin is as small.

**With a capacitor.** One sample takes at most `v_ref * c_sh / (c + c_sh)` out of it, for `c_sh` can come from another channel with any voltage. Until the next sample, after the time `t`, the distance shrinks by `a = exp(-t / (r_src * c))`. In the end the distance `x` right behind a sample satisfies `x * (c + c_sh) = a * x * c + v_ref * c_sh`, so `x <= v_ref * c_sh / (c * (1 - a))`. With `1 - exp(-u) >= u / (1 + u)` this is at most `v_ref * (c_sh * r_src / t + c_sh / c)`: two halves of a count with the two conditions. The third one leaves a quarter behind `r_ain`.

**An amplifier.** With the step `s`, the slope `w` and the time constant `T` it first runs with its slope until `w * T` is left, then it decays to the count `n`: `(s - w T) / w + T * ln(w T / n)`. The formula has `s / w + T * ln(s / n)`, more by `T + T * ln(s / (w T))`, and this is positive, for the slope is felt only while `s` is larger than `w T`. A smaller step decays from the beginning, `T * ln(s / n)`, which is less than the formula as well. A time to one percent is at least `ln(100)` time constants.

**A line.** It rises towards `v * (1 - d)` with `r * c`, from `0.3 v` to `0.7 v` in `r * c * ln((0.7 - d) / (0.3 - d))`. This grows with `r`, `c` and the leakage and falls with `v`.

**A bridge.** The time between two commands loses at most `t_skew` in the driver and `qg / i_off` at the gate; what is left is the margin. In a period the low side is on for `(1 - duty) / f` less the dead time, which is taken at its beginning. So half of it, less the whole dead time, lies before the middle, and at least as much behind it.

**The ripple.** With the duty `d` the current of a coil goes up and down by `v * d * (1 - d) / (f * l)`, at most a quarter, and half of it lies on each side of the mean. In a motor with three phases the star point moves with the phases, which makes it smaller.

**A thermistor.** Its voltage moves one way with the temperature. If the whole range of a row lies on the cold side of what the count can mean, from half a count before it to one behind, and by the error of the converter more on both sides, the thermistor is warmer than this row, whatever the curve between the rows looks like.

**A divider.** The voltage in front of it is `pin * (1 + r_top / r_bottom) + r_top * i`, `i` the leakage. Each term is largest and smallest at the ends.

Not shown: a source that moves while it is sampled; capacitance that depends on the voltage; the noise of a converter.
