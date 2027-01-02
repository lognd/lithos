# Why the bounds of chapters 4a and 4b hold

Status: current | it belongs to the pages that name it

`x` is the number that the program has, `t` the true value behind it. A bound `(a, b, z)` says `|t - x| <= a + b * |x - z|`, with `a >= 0` and `0 <= b < 1`.

**1. Constant terms and factors.** For `y = k * x + c` the true value is `k * t + c`, and
`|k*t + c - y| = |k| * |t - x| <= |k| * a + b * |k*x - k*z| = |k| * a + b * |y - (k*z + c)|`.
So the fixed part is multiplied, the share stays, and the point from which it counts goes along.

**2. Two numbers.** Let `(a, b, z)` belong to `x` and `(c, d, w)` to `y`, and let `u` be the true value behind `y`. `a + b * |x - z|` bends upward only, so over a range it is greatest at an end: `E` for `x`, `F` for `y`.

- *Sums.* `|(t + u) - (x + y)| <= a + b * |x - z| + c + d * |y - w|`, so at most `E + F`. If `x` never lies below `z` and `y` never below `w`, the two distances add up to `|x + y - (z + w)|`, and the bound is `(a + c, max(b, d), z + w)`. The same holds when both never lie above, and for a difference with the sign of `y` turned.
- *Products.* From `|x - z| <= |x| + |z|` the bound `(a + b * |z|, b, 0)` holds for `x` too; so let `z = w = 0`. Then `t*u - x*y = x * (u - y) + y * (t - x) + (t - x) * (u - y)` is at most `|x| * (c + d*|y|) + |y| * (a + b*|x|) + (a + b*|x|) * (c + d*|y|)`, which is `(b + d + b*d) * |x*y| + |x| * c * (1 + b) + |y| * a * (1 + d) + a * c`. The first term is a share, the others are greatest at the ends of the ranges.
- *`x / n`* with an exact `n` of at least `m` in size: at most `a / m + b * |x / n|`, again with `z = 0`. A rounding moves the result by half a step at most, one that goes to one side by less than a step; and since the share counts from the rounded value, `b` times that joins it.
- *`abs`:* `| |t| - |x| | <= |t - x| <= a + b * |z| + b * |x|`.
- *`min` and `max` with an exact number, `clamp`, `.sat`.* The lower end `x - a - b * |x - z|` rises with `x` (3), and so does the upper one. If `x` is held at `h` from above, then `t` is at least the lower end of `x`, so at least that of `h`; the true value is held at `h` as well and lies between. From below it is the same. So the bound `(a, b, z)` holds at the held value.
- *`min` and `max` of two numbers with a bound:* if both `t <= x + e` and `u <= y + e`, then `max(t, u) <= max(x, y) + e`, and so in the other direction and for `min`. So `max(E, F)` holds.
- *An `if`* gives the value of one branch, and the bound of that branch holds.

**3. The ends.** `x + a + b * |x - z|` rises with `x`, by at least `1 - b > 0` for each unit, and so does `x - a - b * |x - z|`. So `v.hi < c` holds for all counts below one count, and one comparison is enough. If it holds, `t <= v.hi < c`: the true value is below `c`. Rounding the ends to the outside keeps this.

**4. The printed text.** `p` is the printed value, `e` the printed bound, which is at least `|p - x|` and the bound of `x` together. So `|t - p| <= |t - x| + |x - p| <= e`.

**5. The point of `hyst`.** Let `k` be the greatest count for which `hi < a` holds, and `P` the lower end of the next count, not rounded. A true value below `P` is never read as `k + 1` or more, since the lower ends rise with the count. So it is read as a count that passes: below `P` the edge is certain. And a count that passes has `t <= hi < a`: at `a` or above it never holds. The other three edges are the same with the signs turned.

**6. `debounce`.** `n` stores in a row change the value, `T` is the period, `d = n * T`, `n >= 2`. Two changes during one bounce need two full rows, one of each value, so `2 * n` stores while the contact bounces. Store number `i` comes somewhere in its period, from `i * T` to below `(i + 1) * T`. The first and the last of the `2 * n` are therefore more than `(2 * n - 2) * T` apart, and `2 * n - 2 >= n`. So the contact has bounced for longer than `d`, against what `Q25608` has made sure of. When it rests, every store sees the new value, so there is one change. With releases on time the first of these stores comes within one period and number `n` within `n` periods, `d` after the contact rests at the latest.
