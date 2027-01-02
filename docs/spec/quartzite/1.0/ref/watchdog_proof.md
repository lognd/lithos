# Proof for chapter 13

Status: current | it belongs to the pages that name it

`d` is the time between two looks, `t` the tick, `c` the greatest share by which its frequency is off, `f_lo` and `f_hi` the ends of the band of the watchdog clock, `n` the load in counts of `s` clocks, `p` the longest time of the panic path.

## 1. Taken for granted

- **(a)** The tick with the number `k` is due `k` ticks after the tasks start, and it is handled before the next one is due (chapter 12). A tick lasts between `t / (1 + c)` and `t / (1 - c)`. The tick begins with the kick of the start.
- **(b)** The clock of the watchdog stays between `f_lo` and `f_hi`, and goes on when that of the tick stops. A kick sets its counter; the count that is under way at that moment may already be partly over. So the chip is reset more than `(n - 1) * s` and at most `n * s` clocks after the kick. A window of `m` counts takes a kick at the latest `m * s` clocks after the last one, and not before more than `(m - 1) * s`.
- **(c)** The run line does what 14.4 says. A written `within` is true. The start takes less than `startup`.

## 2. A program that runs is not reset

Looks are due every `d`, a whole number of ticks. By (a) each comes less than one tick late, so two of them are less than `(d + t) / (1 - c)` and more than `(d - t) / (1 + c)` apart.

*Late.* The reference asks for `((d + t) / (1 - c) + p) * f_hi <= (n - 1) * s`. So the next kick comes while the count still runs, and a panic that begins at a tick in its place comes to its end.
*Early.* With a window of `q` percent the reference sets `m = ceil(q * n) + 1` and asks for `m * s <= (d - t) / (1 + c) * f_lo`. So the window is open. And a kick that comes before `q` percent of the time, that is after fewer than `q * n * s <= (m - 1) * s` clocks, resets the chip.
*At the start* the same holds with `startup` in place of the first term.

*Nobody is taken for dead.* Let a context show a sign of life at the time `a` and the next one at `b`, both in ticks. Let the tick `k` look between them: `a < k <= b`. The stamp is `floor(a)`, so the look sees `k - floor(a) <= floor(b) - floor(a) <= ceil(b - a)`. With a period `T`, a deadline `D` and `n` errors in a row `b - a < n * T + D`: after `a` it is due within `T`; if its release is still open `D + (n - 1) * T` later it has counted `n` errors, and that is a panic (14.4). The runtime counts the deadlines in ticks, a source its first `T` on a clock of its own: these are at most `T * (1 + c) / t` ticks. In the same way a written time `w` is at most `w * (1 + c) / t` ticks, and a `sleep(z)` lasts `ceil(z * (1 + c) / t) + 1`. So the look sees at most `B` ticks, each of these numbers rounded up.

*Modes.* A mode that starts a context again gives it a stamp, and the tick does not ask a context that is stopped or that the waiting mode will stop. So each time between two stamps that is asked for is one of those above.

## 3. A task that stands still is found

Let the last sign of life come at `a`.

*The tick goes on.* The look finds it at the first tick `k` with `k - floor(a) > B` that is a multiple of `d`. This `k` is at most `floor(a) + B + d / t`, and it is handled before `k + 1`. So the panic path begins less than `B + d / t + 1` ticks after `a`, each at most `t / (1 - c)` long.

*The tick stops at any moment,* with the task or later. The last look that kicked came at a tick `k <= floor(a) + B`, before `k + 1`. By (b) the chip is reset at most `n * s / f_lo` later. The sum is the second time of 13.6. It is never below the first, for the load lasts longer than `(d + t) / (1 - c)`.

## 4. The age of data

`w` and `r` are the times of `set` and `get`, in ticks. `now()` is the number of ticks that were due, so the difference of the two counts is `floor(r) - floor(w)`, and it is above `r - w - 1`.

*Never too old.* If the difference is at most `N`, then `r - w < N + 1`, and these ticks last less than `(N + 1) * t / (1 - c) <= d`.

*Never missing.* Let the setter with the period `T` need less than `R` for each release, and let `r` lie between two sets. If the tick starts it, it is due at a whole number `u` of ticks. Then `w > u` and `r < u + T + R`, with `T` and `R` in ticks, so the difference is at most `T + ceil(R) - 1`. If a source starts it, `u` is any moment, `r - w < T + R`, and the difference is at most `ceil(T + R)`. The reference asks for at least that much in `N`.

A tick that is due and still waits has to be counted. If only the handled ones were, a handler above the tick would read a count that is one too low, and would be given values up to one tick too old. The simulator shows it when it leaves this tick out.
