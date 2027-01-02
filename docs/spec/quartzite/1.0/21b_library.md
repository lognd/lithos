# 21b. The library: angles and rotations

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

Angles, vectors and rotations in `f32`, for processors with a floating point unit. A flight controller keeps its attitude with them. Every operation gives the `f32` next to the exact result, a tie the even one, and no two operations are joined into one. So the order of the text is the order of the calculation, and every processor gives the same bits.

## 21b.1 What you write

One step of an attitude: it follows the gyro at once, and slowly the direction of gravity.

```quartzite
use std.math.{Quat, Vec3, add, cross, direction, inverse, rotate, scale, turn};

const world_up: Vec3<f32<-1..=1>> = Vec3(x: 0, y: 0, z: 1);
const pull: [rad/s]<f32<0..=1>> = 0.5[rad/s];               // how fast gravity corrects the gyro

fn follow(q: Quat, gyro: Vec3<[rad/s]<f32<-40..=40>>>, acc: Vec3<[m/s^2]<f32<-200..=200>>>) -> Quat {
    let up = rotate(inverse(q), world_up);                      // as the body sees it
    let seen = direction(acc, 5[m/s^2]) orelse up;              // in free fall the gyro alone
    let back = scale(cross(seen, up), pull);
    return turn(q, add(gyro, back));
}
```

An `f32` has a range in its type, and a calculation that could leave the finite numbers is refused (3b.3). So give the numbers of a vector a range; without one the product of two of them is `R25001 narrowing_without_mode` at the call.

## 21b.2 `sin` and `cos`

`fn sin(x: rad<f32<-100..=100>>) -> f32<-1..=1>`, and `cos`. For an angle in `f32` these are the names `sin` and `cos` of the language, without `use`.

1. `n` is `x * 0.636619747` rounded to a whole number, a half away from zero: the nearest quarter turn.
2. `r = x - n * 1.57078552 - n * 1.08043341e-05` and `s = r * r`.
3. The sine of `r` is `r + r * s * ((-0.00019514632 * s + 0.00833215564) * s - 0.166666552)`, the cosine `1 - (0.5 * s - s * s * ((2.44377297e-05 * s - 0.00138873619) * s + 0.0416666456))`. For `sin` the result is the sine, the cosine, minus the sine and minus the cosine of `r` for `n` = 0, 1, 2 and 3, and so on in fours; for `cos` it is the next one in this row.

The error is at most 8e-8, for every `f32` from -100 to 100. The result is never beyond -1 or 1. An angle outside is refused by its type: say with `.to(.., .sat)` or by taking off whole turns what shall happen.

## 21b.3 `atan2`

`fn atan2<T>(y: T, x: T) -> rad<f32<-3.1415928..=3.1415928>>` gives the angle from the direction of x to the point (x, y). `x` and `y` are of one kind, such as two accelerations.

1. `z` is the smaller of `abs(x)` and `abs(y)` divided by the greater one. Above 0.414213568 it becomes `(z - 1) / (z + 1)`, and `c = 0.785398185`; else `c = 0`.
2. With `s = z * z`: `a = c + (z + z * s * (((0.0805347711 * s - 0.138776079) * s + 0.199777037) * s - 0.333329499))`.
3. If `abs(x) < abs(y)`, `a` becomes `1.57079637 - a`, and `1.57079637 + a` where `x` is below zero. Else it becomes `3.14159274 - a` where `x` is below zero. Where `y` is below zero it changes its sign.

- The error is at most 3e-7 rad.
- **The seam.** On the axis `y = 0` left of zero the angle is 3.14159274. A `y` just below zero gives -3.14159274: the angle jumps by a turn there, and only there. Do not subtract two angles across it; compare rotations with `join(inverse(a), b)`, or use an angle `rot2<u16>`, which has no seam.
- For (0, 0) it is 0. A point near (0, 0) has a direction of chance: ask for the length first.

## 21b.4 Vectors

`Vec3<T>` has the fields `x`, `y`, `z` of one kind. A *direction* is a vector of length 1, a `Vec3<f32<-1..=1>>`.

| Function | Result, for each part or as a whole |
|---|---|
| `add(a, b)` | `a.x + b.x`, in the type of `a` |
| `scale(d, k)` | `d.x * k`: a vector of length `k` along the direction `d`; `k` has a type, as `pull` above has |
| `dot(a, d)` | `a.x * d.x + a.y * d.y + a.z * d.z`: how far `a` reaches along `d` |
| `cross(a, d)` | `a.y * d.z - a.z * d.y`, `a.z * d.x - a.x * d.z`, `a.x * d.y - a.y * d.x` |
| `length(a)` | the root of `a.x * a.x + a.y * a.y + a.z * a.z` |
| `direction(a, least)` | `a.x / length(a)`; none when the length is below `least` or 0 |

A sum of three goes from left to right. `add`, `cross` and `rotate` give a vector in the type of their vector: a part that would leave its range stays at the end of it. So the range has to reach as far below zero as above, the line `range_both_ways`, else it is `Q26201 require_refuted` at the call: `f32<0..=40>` would make every negative part 0, `f32<-40..=40>` is accepted. The other functions give the unit and any `f32`.

## 21b.5 Rotations

`Quat(w:, x:, y:, z:)` is the rotation by the angle `p` about the direction `n`: `w = cos(p/2)`, and `x, y, z` are the parts of `n` times `sin(p/2)`. It takes a vector from the body to the world; the axes of both are right-handed. It starts as `Quat(w: 1, x: 0, y: 0, z: 0)`. `.zero` is no rotation, and nothing brings it back to one.

| Function | Result |
|---|---|
| `rotate(q, v)` | `v`, seen from the world. With `t = 2 * (u x v)` for `u = (x, y, z)`: `v + t * w + (u x t)` |
| `inverse(q)` | the way back: `x, y, z` with the other sign |
| `join(a, b)` | first `b`, then `a`: `w = a.w * b.w - (a.x * b.x + a.y * b.y + a.z * b.z)` and `x = a.w * b.x + b.w * a.x + (a.y * b.z - a.z * b.y)`, `y` and `z` in turn |
| `turn(q, rate)` | `q` after one period with the rate `rate` in the axes of the body: `w = q.w - (q.x * h.x + q.y * h.y + q.z * h.z)` and `x = q.x + (q.w * h.x + (q.y * h.z - q.z * h.y))`, `y` and `z` in turn, with `h = rate * (period / 2)` |
| `angles(q)` | `roll`, `pitch`, `yaw`: about z by `yaw`, then about the new y by `pitch`, then about the new x by `roll` |

**The length.** Each rounding moves the length of a quaternion a little away from 1, and `turn` alone makes it longer in every call. So `join` and `turn` end with a step that brings it back: `k = 1.5 - 0.5 * (w*w + x*x + y*y + z*z)`, and each part is multiplied by `k` and kept between -1 and 1. A length of `1 + e` becomes `1 - 1.5 * e * e`. The length stays within 3e-7 of 1 for ever, as long as the body turns by less than 0.05 rad in a period; without this step it doubles within 93 minutes at 1 rad/s and a period of 1ms.

- `turn` is wrong by at most `p*p*p / 12` and 2e-7 rad in a call, for a turn by `p` in a period, up to 0.5 rad: 4e-6 rad at 35 rad/s and 1ms. A type of `rate` that allows more is refused, the line `half_a_radian_at_most`: at 1ms `f32<-600..=600>` is `Q26201 require_refuted`, `f32<-40..=40>` accepted.
- `rotate` is wrong by at most 1e-6 of the length of `v`, `join` by 5e-7 rad.
- `angles`: the pitch lies between -pi/2 and pi/2 and is right to 5e-7 rad everywhere. Near its ends roll and yaw turn about the same axis: each alone means nothing there. The rotation is right all the same, so control with `q` and show the angles.

## 21b.6 What this rests on

- The files of 21.7. The second program ran `sin`, `cos` and the ratio of `atan2` for every `f32` of their range from 0 up, 1,120 and 1,065 million values, against a mathematical library in double precision; `atan2` for 20 million pairs of any size; `turn` for 4 million calls in a row against the exact rotation, `rotate` against the matrix of the quaternion, `join` and `angles` for 500,000 rotations.
- The bounds of `sin`, `cos` and `atan2` are searched over all these values; below zero the same steps run with the other sign. Those of the rotations are the greatest errors seen, rounded up.

Not claimed: that the axes of a sensor are those of the body; that an accelerometer shows gravity while the body speeds up or turns.
