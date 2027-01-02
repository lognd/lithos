# Proof for chapters 3 and 3b

Status: current | it belongs to the pages that name it

A number is a whole *count* times a positive fraction, its *step*. `floor(t)` is the greatest whole number not above `t`, `ceil(t)` the least not below it.

## 1. Taken for granted

- **(a)** A count is a sign and an amount below `2^64`. The machine adds, multiplies, divides and compares two of them exactly, also one from `i64` and one from `u64`, as long as the amount of the result is below `2^64`. For `+|` and `+%` it keeps the one bit that a sum can have more.
- **(b)** Every name has a value in the range of its type, or in the range that a test has proved.
- **(c)** Each of `+ - * /` and `sqrt` of `f32`, the step from a count to an `f32` and the quotient of two counts as an `f32` is done by the floating point unit or by a routine with one rounding, to the nearest `f32` and of two equally near ones to the even one. Small numbers are kept. The compiler joins no two operations and puts no wider number between them. A count of another step takes more than one of these steps, as 4.7 has it.

## 2. The common step

Let `p1/q1` and `p2/q2` be two steps in lowest terms, and `u = gcd(p1, p2) / lcm(q1, q2)`.

*`u` holds both:* `(p1/q1) / u = (p1 / gcd(p1, p2)) * (lcm(q1, q2) / q1)` is whole, and the same for the other.
*No coarser step does:* let `a/b`, in lowest terms, hold both. `p1 * b` is a multiple of `q1 * a`. Since `a` shares no factor with `b`, it divides `p1`; since `q1` shares none with `p1`, it divides `b`. The same holds for `p2` and `q2`. So `a` divides `gcd(p1, p2)`, `lcm(q1, q2)` divides `b`, and `u / (a/b)` is whole: `a/b <= u`.

Counted in `u`, a sum, a difference and a comparison of two values are those of two whole numbers. Three and more steps are taken one after the other; the result is the same in any order, because it is the coarsest that holds them all.

## 3. The ends of a range

`+ - * min max clamp`, `-x`, `x / d` with `d` on one side of zero, and a rounding of one of these are monotone in each operand while the others stand still: they never fall, or never rise. Take any values of the operands and move one after the other to that end of its range at which the result does not get smaller. So the greatest result stands at a corner, and so does the least.

- `abs(x)` and `x * x` turn at zero: when the range has both signs, zero joins the corners.
- A divisor that has both signs and was tested `!= 0` is cut into its two sides. They begin at the least count that is not zero; for a product no factor of which is zero this is the product of the least ones.
- `a % b` is `a - b * floor(a / b)`: for `b > 0` it lies in `0..=b - 1` counts, and it is not above `a` when `a >= 0`.
- `a & b` is not above either operand, `a | b` not below either, and neither `a | b` nor `a ^ b` is longer than the longer operand.

By induction over the parts of an expression each range holds every value. When each name stands once, the operands are independent and every corner occurs. Then no narrower range holds, except behind `%`, the bit operations, `abs` of a sum, `catch` and the words `.wrap`, `.trap` and `.check`, which give the whole range of their rule. When a name stands twice the range can be too wide, never too narrow.

*A smaller range never makes a line refused.* Over a smaller box the ends of a result lie inside the old ones. Every rule about ranges asks that one lies inside another, leaves zero out, or fits a word, so a smaller one passes where the larger did. What goes by a written type, such as `~x` and `x +| 1`, does not look at the range. Two rules ask the opposite: a comparison whose answer never changes, and a `.trap` or `.check` that never fits. They look at the types alone, not at what a test has proved.

## 4. A place

Let the step of the value be `m/n` steps of the place, in lowest terms. The counts `k` and `k + 1` are both whole numbers of steps of the place only if `n` divides `m`, so `n = 1`. A value of more than one count is therefore taken without a rounding word exactly when nothing is lost.

## 5. One rounding

`n / d * q` is `(n * q) / d`, `n / d / q` is `n / (d * q)`, `-(n / d)` is `(-n) / d`. So a chain of these is one quotient of two exact counts `N` and `D`. With `m/k` the step of the quotient over the step of the place, the result is `(N * m) / (D * k)`, rounded. Both products are checked to fit 64 bits. One division gives the lower whole number and the rest `r`; `.round` compares `r` with `D * k - r`. So there is one rounding, and no wider number. `.round` is off by at most half a step, the other words by less than one.

## 6. A comparison with a constant

Let `k` be a count and `t` a real number. Then `k < t` exactly when `k < ceil(t)`, `k <= t` when `k <= floor(t)`, `k > t` when `k > floor(t)`, and `k >= t` when `k >= ceil(t)`. `k = t` needs a whole `t`. For `p * x + d < c` the number is `t = (c - d) / (p * step)`, and the sign turns when `p < 0`.

*A root.* Let `t` be `w * sqrt(v)`, no fraction, and `z` a whole number or a whole number and a half with `|z| <= 2^64`. Then `|t - z| = |t^2 - z^2| / |t + z|`, and `t^2 - z^2` is a fraction other than zero whose denominator is at most four times that of `w^2 * v`. Computed to 400 bits, `t` lies on the right side of `z` as long as that denominator is below `2^250`. An expression with more roots, such as `sqrt(2) * sqrt(2)`, can be a fraction. So the reference carries along how far each constant can be from the true one, through every operation, and refuses a comparison or a rounding which the two ends of that distance answer differently. What it answers is therefore right.

## 7. `f32`

Let `rn(v)` be the `f32` nearest to `v`. *If `v < w` then `rn(v) <= rn(w)`.* Otherwise `a = rn(v)` lies above `b = rn(w)`. `v` is not nearer to `b` than to `a`, so `v >= (a + b) / 2`; `w` is not nearer to `a` than to `b`, so `w <= (a + b) / 2`. So `v >= w`.

In 3b.2 every operation is a function of two `f32` that is monotone in each, followed by `rn`. The exact results over a box lie between those at two corners (section 3), hence the rounded results lie between the rounded ones. Both ends occur when each name stands once. No operand is infinite or no number: a result that can be beyond the greatest `f32` is refused or brought back, and so is each operation that has no value (`x / 0`, the root of a negative number).

Each part of (c) is needed:

- *Small numbers become zero.* After a test `x > 0` the value can be `1.4e-45`. Such a unit takes it for zero, and `1 / x` divides by zero. With `x >= 1.5e-38` and `y <= 1.4e-38`, two numbers that it keeps, `x - y` is at least `1e-39`, and it gives 0.
- *A product and a sum rounded once.* `a * k + b` can end one `f32` beyond the range that two roundings give.
- *A `double` between two operations.* The same.

A function of the library with a stated error is not monotone, and this proof does not reach it. Its range is the range of the exact function, widened outward by the error.

## 8. Not shown

That a type fits what it measures, and that losses of several roundings add up to something small.
