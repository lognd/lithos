# 21. The library: control

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

The library `std` is written in quartzite and comes with the compiler. This page says what all its functions have in common and has the controller `pid`, the low-pass and the ramp. Page 21a has the transforms of a motor, tables, check sums and numbers from text, page 21b angles and rotations. Each function says what it multiplies, what it rounds and in which order, so that you can compute every result by hand.

## 21.1 What you write and what you read

```quartzite
use std.control.{PidCfg, PidState, pid};

const plate_loop: PidCfg<degC<fixed<i16, frac: 5>>, Duty> =
    PidCfg(kp: 4[%/K], ki: 0.02[%/(K*s)], kd: 0[%*s/K], d_filter: 0s, limits: 0%..=100%);

task heat(probe: Sensor<auto>, goal: shared Goal, heater: Pwm) {
    static st: PidState<Duty> = .zero;
    let g = goal.get();
    match probe.read() {
        ok(t) => { heater.duty(pid(g.plate, t, plate_loop, &mut st)) commit at tim1.update; },
        _ => { heater.duty(0%) commit at tim1.update; },
    }
}

run heat(probe, goal, heater) every 1s deadline 100ms budget 1ms;
```

The heater gets 4 % of its power for each kelvin that is missing, and the integral part grows as long as an error stays. A gain in a wrong unit is refused where it stands:

```text
R25301 kind_mismatch: `ki` is %/(K*s), `0.02[%/K]` is %/K: they are not added, compared or stored into each other
  --> heat.qz:4:28
4 |     PidCfg(kp: 4[%/K], ki: 0.02[%/K], kd: 0[%*s/K], d_filter: 0s, limits: 0%..=100%);
  |                            ^^^^^^^^^
  = note: `ki` is the output for 1 K of error that lasts 1 s
```

## 21.2 What the functions have in common

| Package | Functions | Page |
|---|---|---|
| `std.control` | `pid`, `pid_within`, `lowpass`, `rate_limit` | 21 |
| `std.control` | `circle_rest`, `clarke_park`, `inv_park`, `svm` | 21a |
| `std.tables`, `std.crc`, `std.text` | `interp`; `crc8`, `crc16_modbus`; `number` | 21a |
| `std.math` | `isqrt` | 21a |
| `std.math` | `atan2`, vectors, rotations | 21b |

- **Types.** `Q`, `U` or `T` in a header is a type that the call brings; it comes from an argument that has a type. A state counts numbers of at most 16 bits, such as `V<fixed<i16, frac: 11>>` or `Duty`; a wider type is `R25001 narrowing_without_mode` at the call.
- **Settings are constants.** For a parameter with `const` in front stands a value that is known when the program is built, else it is `Q20330 argument_not_constant`. So a gain is multiplied exactly as it is written.
- **What cannot work is refused at the call.** Each function has `require` lines about its constants and its types (18.7). One that does not hold is `Q26201 require_refuted` at the call. The tables below give their names. A function of yours can do the same.

```text
Q26201 require_refuted: `limits_in_order` does not hold: `cfg.limits.lo` is 100%, asked is < 0%
  --> heat.qz:10:32
  = note: a line of `pid`, called with `cfg: plate_loop`
```

- **Time.** `period` is the time between two releases of the task that calls: the `every` of its run line, or the time between two events of the timer that starts it. You never write it. A call from a task without a period is `Q25609 period_unknown`. Call once in each release. A call in every tenth release would take its time ten times too short, and nothing finds that: a slower loop gets a task of its own.
- **States.** What a function remembers is a `static` of the caller, handed over with `&mut`: `static st: PidState<Duty> = .zero;`. `.zero` is its first value, and `st = .zero;` starts it again at any place. One state belongs to one loop.
- **Modes.** In a program with modes such a static says what each entry into a mode that runs its task does to it, `= .zero on [mode.drive.entry] -> init;`. Without the entry it is `Q26501 state_lifecycle_incomplete`. The first release after the entry finds `.zero`.
- **Fine steps.** A state counts in *fine steps*, 32,768 to one step of its type. *Rounded* means to nearest, a half away from zero.

## 21.3 `pid`

```text
fn pid<Q, U>(r: Q, y: Q +/- auto, const cfg: PidCfg<Q, U>, st: &mut PidState<U>) -> U
```

gives the output that brings the measurement `y` to the reference `r`. The bound of a reading plays no part in it. The settings, with the units of the two types (K for a type in degC):

| Field | Unit | Meaning |
|---|---|---|
| `kp` | U/Q | output for one unit of error |
| `ki` | U/(Q*s) | output for one unit of error that lasts one second |
| `kd` | U*s/Q | output for a measurement that moves one unit in a second |
| `d_filter` | time | time constant of the low-pass in the D part, `0s` for none |
| `limits` | U | the least and the greatest output, rounded to the inside |

Three constants follow, as fine steps of the output for one step of the measurement: `a = kp`, `b = ki * period`, `c = kd / (d_filter + period)`. They are exact. One call does this, with `r`, `y` and `f` in steps of `Q`:

1. The integral `i` of the state is brought inside the limits.
2. `p = a * (r - y)`, rounded to a fine step.
3. `d = c * (f - y)`, rounded to a fine step. `f` is the measurement behind the low-pass; in the first call it is `y`. Then `f` goes one step of 21.5 toward `y`, with `d_filter`.
4. `v = p + i + d`. The output is `v`, brought inside the limits and rounded to a step of `U`.
5. `g = b * (r - y)`, rounded to a fine step. If `v` is above the upper limit and `g` above zero, or `v` below the lower limit and `g` below zero, the integral stays `i`. Else it is `i + g`, brought inside the limits.

What follows from it:

- The output never leaves the limits, and neither does the integral.
- While the output is held at a limit the integral moves only to the inside. Without a D part the output leaves its limit in the very release in which the error changes its sign, as soon as `kp` times the error is a step.
- With a `ki` an error that stays moves the integral in every period, however small it is, until the output is at a limit.
- A jump of the reference does not reach the D part. It moves the output by `kp` times the jump; if that is too much, let the reference go through `rate_limit`.
- The integral is kept in units of the output. So other gains, in another `const` with the same state, move the output by the change of `kp` times the error and by the change of the D part, and by nothing while the error is zero and the measurement rests.
- With `kd` 0 the D part and its filter are left out. The next call with a `kd` begins as the first one.

Its `require` lines:

| Name | Refused | Accepted |
|---|---|---|
| `limits_in_order` | `limits: 100%..=0%` | `limits: 0%..=100%` |
| `limits_in_type`, for an output in `Duty` | `limits: 0%..=110%` | `limits: 0%..=100%` |
| `limits_a_step_apart` | `limits: 0.002%..=0.008%`, between two steps | `limits: 0%..=0.01%` |
| `gains_of_one_sign` | `kp: 4[%/K], ki: -0.02[%/(K*s)]` | both above zero, or both below it for an output that lowers the measurement |
| `integral_moves`: with an error of one step the integral moves at least half a fine step in a period | `ki: 0.000001[%/(K*s)]` in 21.1 | `ki: 0` or `ki: 0.00001[%/(K*s)]` |
| `filter_not_negative` | `d_filter: -1ms` | `d_filter: 0s` |

A gain with so many digits that a product needs more than 64 bits is `R25101 intermediate_over_64`. Seven digits fit `kp` and `ki`, four `kd` and three `d_filter`.

## 21.4 `pid_within`

```text
fn pid_within<Q, U>(r: Q, y: Q +/- auto, const cfg: PidCfg<Q, U>, st: &mut PidState<U>, room: U) -> U
```

is `pid` with limits that also change from call to call: the output stays inside `cfg.limits` and between `-room` and `room`. A `room` below zero counts as 0. One more line, `limits_around_zero`, asks that `cfg.limits` hold 0. Use it where two controllers share one means: the first takes what it needs, the second gets the rest, and its integral does not run away.

```quartzite
let vd = pid(goal.d, i.d, coil, &mut st_d);
let vq = pid_within(goal.q, i.q, coil, &mut st_q, circle_rest(10.5V, vd));
```

## 21.5 `lowpass`

```text
fn lowpass<Q>(x: Q, const cfg: LowpassCfg, st: &mut LowpassState<Q>) -> Q        LowpassCfg(tau: 5ms)
```

is a low-pass of first order with the time constant `tau`; for a cut-off of `f` write `tau` as 0.159/f. The first call gives its input. Each later call moves the state by `k * (x - f)` toward `x`, with `k = period / (tau + period)`, rounded away from `f`: by one fine step at least, never past `x`. The output is the state, rounded to a step of `Q`. A bound does not pass through a filter: hand over `t.nominal` of a reading `t`.

- After `n` calls with the same `x` the distance is at most `(1 - k)^n` of the first one. So the output reaches `x` and does not stop one step short: with a `tau` of 100 periods a jump of 1000 steps is through after 764 calls. A filter that rounds to nearest without fine steps stops 50 steps short, for ever.
- An input that rises evenly comes out `tau` later.
- The state is never more than `tau / period + 1` fine steps away from the filter without any rounding.
- `tau: 0ms` gives the input. `filter_not_negative` refuses a `tau` below zero.

## 21.6 `rate_limit`

```text
fn rate_limit<U>(x: U, const cfg: RateCfg<U>, st: &mut RateState<U>) -> U        RateCfg(up: 50[A/s], down: 100[A/s])
```

follows `x`, but rises no faster than `up` and falls no faster than `down`; both are above zero. It starts at 0. One call moves the state toward `x`, by `up * period` or `down * period` at most, cut to whole fine steps. The output is the state, rounded to a step of `U`.

- The state is never faster than asked, and slower by less than one fine step a period. So a ramp of a hundredth of a step a period works: its output takes a step every hundred periods.
- Two outputs in a row differ by at most one step more than the rate allows, because each is rounded.
- It reaches `x` and stays there.
- `ramp_moves` asks for at least one fine step a period, up and down. With steps of 1/256 A at 50us `up: 0.002[A/s]` is refused, `up: 0.003[A/s]` accepted.

A value that has to jump, such as a torque that goes to zero when the pilot disarms, does not go through the ramp: write 0 and `ramp = .zero;`.

## 21.7 What this rests on

- `ref/library.py` is the reference: it gives the integers and the `f32` values of every function of the three pages. `ref/library.txt` has 531 lines with calls and results. Compiled code gives the same.
- `ref/library_std/` has the sources. `ref/library_run.py` runs them as they stand on the same lines, and lets the references of chapter 3 judge every expression.
- `ref/library_proof.md` proves the promises of 21.3 to 21.6.
- `ref/library_attack.c` comes to each result by another way and agrees with the reference on 857,000 calls, among them every pair of inputs of types with 4 and 5 bits. It also looked for a broken promise in 6 million calls of `pid`, 111 million of `lowpass` and 5 million of `rate_limit`. `ref/library_wrong.py` has 55 versions with one mistake each; all are found.

Not claimed: that a loop is stable, or good, with the gains that you choose; what a filter does to frequencies near half the rate of its calls; that a task calls once in each release.
