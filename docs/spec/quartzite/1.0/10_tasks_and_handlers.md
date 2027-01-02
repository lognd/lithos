# 10. Tasks, handlers and the runtime

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A program is a set of tasks and handlers that share one processor. On all pages *context* is the word for both. This page says what starts a context, which one goes first, how often a source may come, and what the runtime does between them. Modes and sleep are on page 10b, late releases and errors in chapter 14.

## 10.1 What you write and what you read

```quartzite
runtime { ..board.runtime }

task blink(led: Output) {
    static on: bool = false;
    on = not on;
    led.set(on);
}

task halt(motor: Output) {
    motor.set(false);
}

run blink(board.led) every 500ms budget 20us;
board.limit.falling -> run halt(board.motor) every >= 5ms deadline 1ms budget 10us;
```

`blink` runs twice a second. When the limit switch closes, `halt` interrupts it and is done within a millisecond. The commonest mistake is a body that takes what nobody gave it:

```text
Q34018 context_resource_not_parameter: `blink` uses `board.led`, which is none of its parameters
  --> blinky.qz:6:5
6 |     board.led.set(on);
  |     ^^^^^^^^^
  = fix: led.set(on);
```

## 10.2 What starts a context

| Line | What it does |
|---|---|
| `run blink(board.led) every 500ms budget 20us;` | starts the task every 500ms |
| `board.limit.falling -> run halt(m) every >= 5ms deadline 1ms budget 10us;` | an edge starts the task |
| `stop -> run halt(m) deadline 1ms budget 10us;` | `stop.signal();` starts the task |
| `samples.part -> run eat(samples) budget 200us;` | a part of the ring is full (chapter 9) and starts the task |
| `board.btn.falling -> on_btn(n) every >= 5ms budget 2us;` | an edge starts the handler, at once |
| `board.btn.falling -> pressed;` | an edge signals the event (11.6) |
| `run console(rx, tx) background;` | the task runs whenever nothing else has to (10.7) |

- What stands left of `->` is a *source*: a net's edge, an event of a block or of a ring, or an `event` of the program. An unknown one is `Q03306 source_unknown`, a second arrow on one source `Q33301 source_bound_twice`.
- A context has what its line gives it, and nothing else. It keeps its handles: a handle that goes to two contexts is `Q43005 linear_value_used_twice`. A `shared` object may go to many.
- One task may have several lines, each with its own handles. Each is a context of its own, with its own `static` places.
- A handler is `fn on_btn(n: shared u16) inside interrupt { .. }`. It does not wait (11.7), and no error leaves it (14.3).

## 10.3 Releases

- A *release* is one run of a context, from the first line of its body to its end. `static` places keep their values from one to the next, a `var` does not.
- A task with `every d` is due when the tasks start, and then every `d`. `d` is a whole number of ticks, else `Q34808 period_not_whole_ticks`. A context that a source starts is due at that moment.
- `deadline` is the time that a release has from the moment at which it is due to its end. A release that is open for longer is late (14.4). The deadline is not longer than the period or the least spacing, `Q34504 deadline_exceeds_period`; without one it is as long. For a task that reads a triggered group or stores its duties it is shorter (9a.3). It may be a part of a tick, such as 40us.
- `budget` is the processor time that a release needs at most (12.6). Every task that is not in the background and every handler has one, else it is `Q37201 budget_missing`, and the message says how much the compiler has counted.
- While a release is open no other one of its task begins. A start that a source gives meanwhile is kept, once, and begins after the end. One that the period gives is left out.

## 10.4 Levels

- **Nobody writes a priority: the shorter the deadline, the higher the level.** Equal deadlines share a level. `priority: 3` on a run line is `Q10350 numeric_priority`.
- Handlers lie above all tasks, the background lies below them. The tick is a handler; its deadline is one tick. The deadline of any other handler is the written one, else what its source can bear by the part file, such as the time of one byte, else its least spacing.
- A context interrupts one of a lower level at any instruction, but for an open lock (11.4). Contexts of one level never interrupt each other. If two are ready, the one whose line stands first in the file goes first.
- Where the chip, or the list `dispatch:` of the runtime, has fewer levels than that, the two with the longest deadlines become one, again and again until all fit: first among the handlers, for these are short, then among the tasks. An RP2040 has four levels. There handlers with 100us, 500us and 1ms and tasks with 1ms, 10ms and 100ms become one level of handlers and three of tasks. The report prints the levels, and the table of chapter 12 counts with the joined ones.

## 10.5 How often a source comes

The table of chapter 12 needs the least time between two starts.

- A block knows it: a timer its period, a port the time of a byte. A part on the board states it, such as the rate of a sensor's data line. For any other edge the arrow writes it, `every >= 5ms`, else it is `Q34712 edge_spacing_missing`: a switch bounces, and a loose wire can keep the processor busy for ever.
- **The runtime keeps the written spacing, whatever the wire does.** The entry of the edge closes the line. With `t` the time of a tick, the tick number `now() + ceil(d / t) + 1` opens it, `now()` read at the entry. What came meanwhile is forgotten. So two entries are at least `d` apart, and an edge up to `d + 3 * t` after an entry can be lost.
- Behind an `event` nothing is lost: a start that comes too early waits until `d` has passed since the last one. Then the tick gives it, and **this release is due at that tick:** its deadline runs from there. So an event that falls into the spacing is answered up to the spacing and one tick later than the response time in the report says, and the report names both. A start that the tick gives, and an edge on a line that it opens, have `J = 0` in chapter 12: the tick is a row of the table.
- A source that hands over data cannot be closed: `Q34810 spacing_loses_data` for `every >= 1ms` on the receiver of a port.
- A line that stays down until somebody reads the part starts nothing. A task with a period looks at it with `x.asserted()`: it cannot miss it, and it cannot be overrun.

## 10.6 The runtime

`runtime { ..board.runtime }` takes from the part file what the runtime needs. An entry behind it replaces one: `runtime { ..board.runtime, idle: sleep(stop1) }`.

| Entry | For |
|---|---|
| `tick: periodic(board.tim6, at: 1kHz)` | a timer that starts what is due, ends limits and `sleep(d)`, finds what is late, and kicks the watchdog |
| `dispatch: [board.pendsv, board.spare(0)]` | an interrupt for each level of tasks |
| `stack: 4KiB` | the size of the one stack of all contexts (15.5) |
| `idle: wfi` | how the processor waits when nothing has to run (10b) |
| `panic: reset_after(blackbox)` | the end of the panic path (14.6) |

- What the runtime has is not the program's: `board.tim6.claim(..)` is `Q43002 resource_consumed_by_runtime`. An entry that the program needs and nobody gives is `Q34401 runtime_entry_missing`, one that it does not need `Q34402 runtime_entry_unused`, a tick on a timer without an interrupt for its period `Q34431 tick_timer_unfit`.
- `now()` gives the number of ticks that fell due since the tasks started, as an `Instant` of 64 bits. It counts a tick whose handler still waits, so it never goes back and is never late, in a handler either.
- An interrupt that nothing binds is a panic (14.2).

## 10.7 The start and the background

- No context runs before every object has its first value, every claimed block is set up and every part has been asked (15.2). Then the tick begins at 0, the tasks with a period are due, and the sources are opened. An edge from before that moment is forgotten.
- A task of the background has no period, no deadline and no budget. Its body begins again when it ends. Several of them take turns at their waits (11.8). No error leaves it: there is no line that answers one.
- When no context has anything to do, the processor waits for the next interrupt as `idle` says.

## 10.8 One level of interrupts

An AVR has no levels for interrupts, and it has many for tasks all the same. One byte holds the *system level*: 0 in the background, the level of the task that runs, or the ceiling of its open transaction.

1. A handler runs with interrupts off. Before it returns it starts what is ready: while a ready task lies above the byte, it takes the highest, clears its mark, puts its level into the byte and runs it with interrupts on; then it puts the old level back, with interrupts off.
2. A signal in a task and the end of a transaction do the same at once.
3. A wait ends the run of a task; its answer makes it ready again, and it goes on behind the wait. A wait in a transaction stays in its place.

So a task never runs on top of one that is as high, nothing ready is forgotten, and one stack is enough.

## 10.9 What this rests on

- Levels follow from the deadlines because a deadline is what the program knows. That no other order would meet more of them is not claimed: tasks wait and lock here. Chapter 12 computes what this order gives.
- The spacing of 10.5: a line that was entered between tick `k` and tick `k + 1` is opened at tick `k + 1 + ceil(d / t)`, so at least `ceil(d / t)` whole ticks lie between. `now()` counts a tick whose handler still waits. A runtime that counts the ticks it has handled opens the line too early after a late one.
- `ref/avr_tail.py` is the reference for 10.8. It reads tasks, handlers and the moments of their interrupts and prints who has the processor when; `ref/avr_tail.txt` has 310 programs. A scheduler without a stack or a byte gives the same traces for 120,000 random ones, and it finds each of 19 wrong versions.
- `ref/avr_tail_walk.c` walks through the instructions, with an interrupt at every one at which it can come. Of 20,700 small programs none goes wrong. With a byte that knows nothing of transactions 12,734 of them do, and each of 14 other mistakes shows.

Not claimed: that a written spacing is the right one for the switch; anything about a source that comes more often than its part file says.
