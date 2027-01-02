# 21a. The library: motor, tables, check sums, numbers from text

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

The transforms that a motor with three phases needs, a value between the points of a table, two check sums, and numbers that somebody types. What all functions have in common, and the words *rounded* and *fine step*, are in 21.2.

## 21a.1 What you write

The current loop of a motor on 24 V, 20,000 times a second. `d` lies along the magnet of the rotor, `q` a quarter turn ahead; a current along `q` makes torque.

```quartzite
const coil: PidCfg<A<fixed<i16, frac: 8>>, V<fixed<i16, frac: 11>>> =
    PidCfg(kp: 0.22[V/A], ki: 600[V/(A*s)], kd: 0[V*s/A], d_filter: 0s, limits: -10.5V..=10.5V);

task current(ia: Sensor<auto>, ib: Sensor<auto>, enc: Sensor<auto>, goal: shared Goal, pwm: Pwm3) {
    static st_d: PidState<V<fixed<i16, frac: 11>>> = .zero;
    static st_q: PidState<V<fixed<i16, frac: 11>>> = .zero;
    let g = goal.get();
    let a: A<fixed<i16, frac: 8>> +/- auto = try ia.read();
    let b: A<fixed<i16, frac: 8>> +/- auto = try ib.read();
    let theta = enc.read().wind(7);                             // seven pole pairs
    let i = clarke_park(a, b, theta);
    let vd = pid(g.d, i.d, coil, &mut st_d);
    let vq = pid_within(g.q, i.q, coil, &mut st_q, circle_rest(10.5V, vd));
    pwm.duty(svm(inv_park(Dq(d: vd, q: vq), theta), 24V)) commit at tim1.update;
}

adc1.eos -> run current(ia, ib, enc, goal, pwm) deadline 40us budget 25us
    on .error -> count(lost, consecutive: 3, then: panic);
```

The converter ends its two readings 20,000 times a second, so `period` is 50us. A count of 1/256 A reaches to 128 A.

## 21a.2 The voltage circle: `circle_rest`

```text
fn circle_rest<U>(r: U, x: U) -> U
```

gives what is left of a circle of radius `r` when one side has taken `x`: the largest whole step with a square of at most `r*r - x*x`, and 0 when `x` is as large as `r`. So `vd*vd + vq*vq` is never above `r*r`, not by one step.

Three half bridges on a supply `bus` make every voltage up to `bus / sqrt(3)` in every direction, 13.86 V from 24 V. If a duty may be 88 % at most, the radius is `(88% - 50%) * 2 / sqrt(3) * bus`, 10.53 V. Two controllers that each may ask for 10.5 V ask together for 14.8 V: the bridge gives less, no integral hears of it, and both run away.

## 21a.3 `sin` and `cos` of a turn

An angle `rot2<u16>` counts 65,536 to a turn. For it `sin` and `cos` are names of the language, without `use`. They give whole steps of 1/32768, from -1 to 1, both included, at most 1.36 steps beside the true value. With `x` the count from the nearer end of its half turn (0 to 16384, falling in every second quarter), each division by a power of two rounded to nearest, a half up:

```text
s = x * x / 2^14        t = 102943 + s * (-42330 + s * (5207 + s * -284 / 2^14) / 2^14) / 2^14        sin = x * t / 2^15
```

below zero in the second half of the turn; `cos` is `sin` a quarter turn later.

## 21a.4 `clarke_park` and `inv_park`

```text
fn clarke_park<I>(ia: I +/- auto, ib: I +/- auto, theta: rot2<u16>) -> Dq<I> +/- auto        Dq(d:, q:)
fn inv_park<U>(v: Dq<U>, theta: rot2<u16>) -> AlphaBeta<U>                                    AlphaBeta(alpha:, beta:)
```

`clarke_park` takes the currents of phases a and b and gives them as the rotor sees them. The three currents add up to zero, so the third one is known. `inv_park` gives a voltage of the rotor as the windings see it.

- `beta = (ia + 2 * ib) * 9686330 / 2^24`, which is `1 / sqrt(3)` to 24 bits, and is not rounded.
- `d = ia * cos + beta * sin`, `q = beta * cos - ia * sin`; `alpha = d * cos - q * sin`, `beta = d * sin + q * cos`.
- Each result is rounded once and brought inside its type. It lies within half a step and 0.0043 % of the length of the vector of the true value.
- The length of (d, q) is the amplitude of the phase currents.

## 21a.5 `svm`

```text
fn svm<U>(v: AlphaBeta<U>, const bus: [U]) -> Duty3        Duty3(a:, b:, c:)
```

gives the duties that make the voltage `v` between the phases, on a supply of `bus`. `bus` is a constant, the nominal supply: what the supply really is changes the gain of the loop, not its goal.

1. The three phases need `a = alpha`, `b = w - alpha / 2`, `c = -w - alpha / 2`, with `w = beta * 14529495 / 2^24`, which is `sqrt(3) / 2` to 24 bits.
2. `m = (greatest + least) / 2`.
3. Each duty is `50% + (phase - m) / bus * 100%`, rounded once to 0.01 % and brought inside 0 % to 100 %.

- Taking off `m` is the *third harmonic*: it moves all three phases together, so no voltage between them changes, and it puts the greatest and the least duty at the same distance from the ends. Without it 24 V give a circle of 12 V, with it 13.86 V.
- While the voltage is inside `bus / sqrt(3)`, no duty is held at an end. Outside, the voltage that comes out is another one than `v`: keep it inside with `circle_rest`.

## 21a.6 `interp`

```text
fn interp<X, Y>(const xs: &[]X, const ys: &[]Y, x: X) -> ?Y
```

reads a table of points `(xs[i], ys[i])` with straight lines between them.

```quartzite
error TableError = OffTheTable;

const press: [5]Pa<u32> = [26_436Pa, 41_061Pa, 61_640Pa, 79_495Pa, 101_325Pa];      // rising
const height: [5]m<i16> = [10_000m, 7_000m, 4_000m, 2_000m, 0m];

fn height_at(p: Pa<u32>) -> m<i16>!TableError {
    return interp(&press, &height, p) orelse return error.OffTheTable;
}
```

- For `xs[i-1] < x <= xs[i]` the value is `ys[i-1]` and `(x - xs[i-1]) * (ys[i] - ys[i-1]) / (xs[i] - xs[i-1])`, rounded once to a step of `Y`. Each piece has its own width. At a point the value is that of the point.
- Below the first and above the last point it is none: a table says nothing there.
- Two lines ask about the tables, and a call that breaks one is `Q26201 require_refuted`: `columns_alike` (as many values in `ys` as in `xs`, at least two) and `first_column_rises`. `[2V, 3V, 3V]` is refused, `[2V, 3V, 4V]` accepted. `ys` may rise and fall.

## 21a.7 `crc8` and `crc16_modbus`

```text
fn crc8(data: &[]u8, poly: u8, init: u8) -> u8
fn crc16_modbus(data: &[]u8) -> u16
```

- `crc8` takes the highest bit of a byte first and starts at `init`. For the text `123456789` it gives 0xBC with `poly: 0xD5, init: 0` (frames of a receiver) and 0xF7 with `poly: 0x31, init: 0xFF` (sensors of the SHT4x family).
- `crc16_modbus` takes the lowest bit first, with the polynomial 0xA001, and starts at 0xFFFF. For `123456789` it gives 0x4B37. Modbus sends the low byte first.
- Of a frame that ends with its own check sum in this order the check sum is 0.

## 21a.8 `number`

```text
error NumberError = BadNumber;
fn number<Q>(text: &[]u8, Q) -> Q!NumberError
```

```quartzite
let turns = number(line, u16) catch { out.print("a whole number\n"); return; };
let wire = number(line, mm<fixed<u16, frac: 10>>) catch return;
```

- The second argument is a type. The text is one number and nothing else: a sign or none, digits, and if a step of `Q` is below one unit, a point with digits on both sides of it. No blank, no unit.
- The value is in the unit of `Q`, rounded to a step of `Q`: `0.2` in the example above is 205/1024 mm.
- `BadNumber` is everything else: an empty text, `12a`, `.5`, `1.5` where `Q` has whole steps, a value outside `Q`, digits that make a number above 9,999,999,999 when the point is left out, more than ten digits behind the point.

## 21a.9 `isqrt`

`fn isqrt(n: u32) -> u16` gives the root without its fraction: `isqrt(15)` is 3, `isqrt(16)` is 4.

## 21a.10 What this rests on

- The files of 21.7. The second program made duties from the sectors and times of the classical space vector, check sums as remainders of polynomials, and held each rounded number against the definition of nearest.
- `sin`, `cos` and the transforms ran at all 65,536 angles; `circle_rest` for all pairs of 8 bits, `isqrt` for all numbers of 16 bits and at the squares above, `number` for all 4096 texts of up to four of eight characters.

Not claimed: that `ia` and `ib` were measured at the same moment, or that the encoder shows where the magnet is; that a line between two points of a table is what the part does there.
