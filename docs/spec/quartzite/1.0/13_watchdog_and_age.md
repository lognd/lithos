# 13. The watchdog and the age of data

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A watchdog is a clock in the chip that resets the processor unless the program *kicks* it in time. This page says which tasks have to show that they run before the program kicks, how long a stuck task can go unnoticed, and how a program knows that a value has become too old. The first finds a program that no longer runs, the second an input that no longer comes.

## 13.1 What you write and what you read

```quartzite
shared want: Speed age ..=200ms;

task drive(want: shared Speed, pwm: Pwm) {
    let w = want.get() orelse { pwm.duty(0%) commit at tim2.update; return; };
    pwm.duty(w.duty) commit at tim2.update;
}

run drive(want, pwm) every 10ms budget 100us;
run console(rx, want) background;

watchdog board.iwdg every 250ms startup 1.5s window 50% {
    watch drive;
    watch console within 10s assumed("reads a terminal", expires: 2027-06);
}
```

When 200ms pass without a new value of `want`, the motor stops. Every 250ms the tick looks whether `drive` and `console` have shown a sign of life in time, and only then kicks. The commonest mistake is a task that nobody watches:

```text
Q37210 task_not_watched: nobody would notice if `drive` stopped
  --> motor.qz:8:1
8 | run drive(want, pwm) every 10ms budget 100us;
  | ^^^
  = fix: watch drive;
```

## 13.2 Who is watched

- **Every task whose starts have a stated rate is named:** one with `every`, and one that a block or a part starts at the rate in its claim, such as `adc1.eos`, a part of a ring, the ready line of a sensor. Else it is `Q37210 task_not_watched`. When its source stops no release is open, so nothing is late, and a bridge would keep its last duty for ever.
- Any other task may be named, with a time (13.3). The event of a limit switch may never come, so its task needs no line; one that a receiver starts wants it. **The report lists every task that nobody watches.** A handler has no line.
- A program in which nothing is watched is `Q37202 watchdog_missing`, unless its policy says `supervision.watchdog: optional` (18.8).
- `watch t;` asks each run line of `t`, for each is a context of its own (10.2), with its own bound and its own signs of life. A second `watch` for `t` is `Q34303 task_watched_twice`, a second `watchdog` of one block `Q43001 claimed_twice`.
- Only the runtime kicks: once when the tasks start (15.2), then the tick. `board.iwdg.kick();` in a program is `Q34304 watchdog_kick_in_program`: it would show that this line runs, and nothing about the tasks.

## 13.3 Signs of life

- **A task shows a sign of life when a release ends, in whatever way**: at its last line, with `return`, with an error. A release of a task in the background is one run of its body, or one round of a loop without a bound in it. A task also shows one when the tasks start, and when a mode starts it again.
- **At each look the last sign of life of every watched task has to be at most its *bound* old.** Then the tick kicks. Else the program is over: the tick takes the panic path (14.6). The outputs go to their safe levels at once, the record says `.not_alive` and names the task, and the chip starts again.
- For a task with the period `T` and the deadline `D` the bound is `n * T + D`, rounded up to a tick. `T` is the longest time between two starts; the clock of a source counts at its slow end. With `count(.., consecutive: n)` on the run line `n` is that number, else 1. No task that its run line lets go on takes longer (14.4). Nobody writes the bound; the report prints it.
- Where nothing says how often a task runs at least, the time is written, and somebody answers for it: `watch console within 10s assumed("reads a terminal", expires: 2027-06);`. Without the time or the `assumed` the line is `Q34311 watch_time_missing`. A time that is shorter than a bound that can be computed, or not longer than the sleeps that each round makes, is `Q34301 watch_time_too_short`: `sleep(60s)` in the loop and `within 10s` would end a healthy program. So a watched task gives its other waits limits that end in time.
- A sign of life says that the task runs, not that it does its work. Nothing finds a dead sensor behind `catch return`, in the background, or in a `match` that goes on without it. `consecutive: n` (14.3) finds errors that leave the task, the age (13.7) values that are no longer set.

## 13.4 The time of the watchdog

- `every d` is the time between two looks, a whole number of ticks, else `Q34808 period_not_whole_ticks`. The compiler computes the *load*, the number of clocks after which the watchdog resets the chip, from the band of its clock in the part file. It takes the smallest that fits.
- The tick has the period `t`, and its frequency can be off by the share `c` (4.6). A kick is never later than one tick. So two kicks are at most `(d + t) / (1 - c)` apart, and the load also covers the longest time of the panic path (14.6), with one new start of it: a kick inside the path would come too early for a window. At the fastest clock of the watchdog the load ends later than that. One count more is loaded, because a kick comes in the middle of one.
- `window p%` makes the chip reset at once when a kick comes before `p%` of its time, as a clock that runs too fast would give. Two kicks are at least `(d - t) / (1 + c)` apart; at the slowest clock of the watchdog the window is open by then, one count later than the share. A watchdog without a window is `Q07009 hardware_absent`.
- If no load fits, it is `Q33108 watchdog_time_unreachable`, and the message says which side fails. A clock of 29.5 to 34kHz and a tick of 1ms with 1% allow `every 250ms window 84%`; `window 85%` is refused.

## 13.5 The start, modes and sleep

- The watchdog starts before anything that can wait (15.2), with the smallest load that does not end within `startup`. The longest times of the steps of the start add up to less, else it is `Q34308 startup_too_long`. When the tasks start the load of 13.4 is set, with a kick, and the first look comes one period later.
- A watchdog that a chip starts by itself is named in the program, else it is `Q34307 watchdog_runs_unnamed`: nobody would kick it.
- The tasks that a mode stops are not asked, from the first tick after its event on (10b.3): they begin nothing any more, while the change can still wait for another one. In every mode at least one watched task runs: `Q37223 mode_without_watched_task`.
- The kick comes from the tick. So the tick runs in each sleep that the program uses, `Q34421 idle_mode_stops_source` (10b.4).

## 13.6 How long a stuck task goes unnoticed

The next look behind the bound finds it, as long as the tick goes on. A task that hangs in a lock that holds the tick up, or with the core, is found by the watchdog: the last kick comes at most one tick behind the bound, and then the load runs out. The report prints both times for each task, for the slowest clocks:

| What stands still | Bound | The tick finds it, a panic | The watchdog, a reset |
|---|---|---|---|
| `drive`, every 10ms, deadline 10ms | 20ms | 274ms | 314ms |
| `console within 10s` | 10s | 10.5s | 10.5s |
| the tick alone | | | 293ms after the last kick |

- A task with a deadline that gets stuck is late, and the tick finds that much earlier (14.4). The signs of life are there for what has no deadline: a task in the background, or one whose starts stay away.
- When the watchdog bites the outputs stay as they are until the reset, and there is no new record, unless it ended a start (15.3): `board.reset_cause` says `.watchdog`.
- The record names one task, the first `watch` line without a sign of life. It can be one that only waited for another.

## 13.7 The age of data

`shared want: Speed age ..=200ms;` is an object whose value is good for 200ms after it was set.

- It has no first value; a `=` there does not parse. `want.get()` has the type `?Speed`: none before the first `set`, and none when the value may be older than its age. So every reader says what it does then.
- Only `get()` and `set(v)` reach it. `lock want { .. }` is `Q34136 aged_object_locked`: inside a lock nobody would ask for the age, or whether there is a value at all.
- **A read gives the value if at most `N = d * (1 - c) / t - 1` ticks fell due since it was set,** rounded down. Then it is never older than `d`, also with the slowest tick. `set` stores the count of `now()` (10.6), all 64 bits, in the same step as the value.
- Why: let `w` and `r` be the times of `set` and `get` in ticks. The counts differ by `floor(r) - floor(w)`, which is more than `r - w - 1`. So with a difference of `N` at most `N + 1` ticks have passed, and each of them is at most `t / (1 - c)` long. For a value set less than `N` ticks ago the difference is at most `N`, and it is given.
- **The age has to last until the next `set`.** From one to the next pass at most the period and the longest response of the task that sets it (chapter 12), rounded up to ticks; if a source starts this task, one tick more. If these are more than `N`, or `N` is below 1, it is `Q34801 age_too_short`. With `every 200ms`, a response of 5ms and an exact tick of 1ms `age ..=204ms` is refused and `..=205ms` accepted.
- A copy ages on in the reader, and a value made from older ones is as young as its `set`. Two values that belong together are one layout (11.2). No `await` may ask for the age (11.7).

## 13.8 What this rests on

- `ref/watchdog.py` is the reference: from the numbers of a chip and a program it gives the smallest and the largest load, the load of the start, the times of 13.6 and `N` for an age, or the finding. `ref/watchdog.txt` has 420 programs.
- `ref/watchdog_run.c` is a chip with a watchdog, a tick that comes late, clocks at the ends of their bands and tasks that are late, fail and get stuck, some with the tick. It has no formula. With 120,000 random chips and programs no healthy one was ended, and no stuck task was found later than printed; the longest took 99.9% of that time. Every load beside those of the reference went wrong in some run. No value that was given was too old, no read between two sets in time got none, and under each refused age one did. It finds each of 45 wrong versions; 17 more are for the table alone. The proof is in `ref/watchdog_proof.md`.
- Taken for granted: the bands of the clocks in the part file, a written `within`, that the clock of the watchdog goes on when that of the tick stops, and that the tick is handled before the next one is due (chapter 12).

Not claimed: that a task which runs does the right thing; anything while a debugger holds the core; safe outputs between the moment at which the tick stands still and the reset; a stop that holds the tick up and ends before the watchdog bites, for `now()` has lost these ticks; an RP2040 whose crystal stops, for its core, tick and watchdog all run from it; a silent source under modes that change more often than its `within`, for each change is a sign of life.
