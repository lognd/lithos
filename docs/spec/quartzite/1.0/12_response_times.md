# 12. Response times

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A release of a task or of a handler is *late* when it ends more than its deadline after it was due (14.4). `lithos check` computes how long a release of each can last in the worst case, and refuses the program when that is more.

## 12.1 What you write and what you read

```quartzite
run current(ph, i_dq) every 50us deadline 40us budget 25us;
run report(uart, i_dq) every 100ms budget 2ms;
```

- `every` is the time between two releases. `deadline` is the time that a release has from the moment it is due; without one it is the period, and it is never longer (`Q34504 deadline_exceeds_period`). `budget` is the longest processor time that one release needs. Waiting is not in the budget.
- The shorter deadline has the higher level, and tasks with equal deadlines share one (10.4). Contexts of one level never interrupt each other.

A program in which a release can be late is refused at its run line. The message names what the time goes to:

```text
Q34501 rta_deadline_miss: `mid` can end 26ms after it is due, its deadline is 22ms
  = note: 14ms `hi` (2 releases of 7ms), 8ms its own work, 4ms the lock `m` in `lo`
```

If that is more than the period nobody knows how much more, and the message counts what falls into one period: "`a` does not end before it is due again: 12ms of work fall into 10ms".

## 12.2 The rows of the table

Each task outside the background is a row, and so is each handler, those of the runtime and of the drivers included. The background has no deadline. The rows of all modes stand in one table, because a release can last across a change and meet the tasks of both.

| Letter | Meaning | Where it comes from |
| --- | --- | --- |
| `C` | processor time of one release | the budget, plus what the runtime does for a release: a dispatch at its start, one after each wait, one at its end, a look at each condition whose objects it changes (11.7); for a handler the entry and the exit of the interrupt (12.6) |
| `T`, `n` | at most `n` releases in any time `T` | of a source its least spacing (10.5), of a task 12.5; `n` is 1 but for events that come in bursts |
| `D` | deadline | written, else `T`; of a handler: 10.4 |
| `J` | how long after it is due a release can become ready | 0 for the interrupt of a source, also where the tick opens its line (10.5); of a task: 12.5 |
| `S` | how long all its waits can last together | the most on any way through the body (11.7); a limit `d` can last `ceil(d / tick) + 1` ticks |
| `H` | the part of them inside its own transactions (12.4) | the most on any way |
| `o` | the number of the others | the most on any way |

One way may have the longest waits and another one the most: each letter takes its own greatest value. Handlers do not wait, so neither do bursts and the interrupts of a driver.

The interrupts of a driver come because releases ask for something. For each row `g` that asks it states `k_g`, how many one release brings about, and it states `q`, how many can still come from releases that have ended: the length of the queue behind `print`, else 0.

A row is met when `J + R <= D`. `R` is how long a release can last from the moment it is ready; where it is one job with its starter (12.5), from the moment that one is ready.

## 12.3 The equation

```
R_i          = n_i * C_i + S_i + (o_i + 1) * B_i + the sum of count(j, R_i) * (C_j + H_j) over all rows j != i at or above the level of i
count(j, t)  = n_j * ceil((t + J_j + carry_j) / T_j)
carry_j      = R_j - (C_j + H_j) if o_j > 0, else 0
```

A driver has a second count, `q` and for each `g` that asks `k_g * n_g * ceil((t + J_j + J_g + R_g) / T_g)`, all added up; the smaller of the two holds. If a background task or a row without a number (12.5) asks too, only the first one does.

**`B_i`, the longest time that a context below can hold `i` up,** is the longest of these, 0 if there is none:

- a `lock` body or a generated section of a context below `i`, if its ceiling is at or above the level of `i`. A core that cannot mask by level (Cortex-M0+, AVR) masks everything: there each of them holds every row up;
- `W` of a transaction of such a context, if its ceiling is at or above the level of `i`;
- the time that a sleeping core needs to run again (12.4).

**`W_h`, how long a transaction `h` can last** from taking the bus to giving it back:

```
W_h = c_h + w_h + the sum of count(j, W_h) * (C_j + H_j) over all rows j above the ceiling of h
```

`c_h` is the processor time of the driver inside the transaction, with a dispatch after each wait; `w_h` is how long the waits in it can last.

Why these terms:

- A wait of another row inside a transaction keeps `i` off the processor: it is in `H_j`. Its other waits leave the processor free, but they cost the carry: the work behind such a wait can come as late as `R_j - (C_j + H_j)`, and the next release follows at once (example 3).
- A context below can hold `i` up once before `i` starts and once after each wait outside a transaction. While `i` waits in its own transaction none can start.

**The numbers are the least ones that satisfy all equations at once.** One finds them by starting with 0 everywhere and computing every number anew until none changes, in any order, because every right side only grows with the numbers in it. `R` stops at `T`, and `W_h` at `c_h + w_h` plus the longest `T` of a row that it can hold up: beyond that a row is refused anyway.

**Which row is named.** The highest one with `J + R > D`; of one level the first `run` line; not one whose `J` holds the `R` of a row that misses. For the other rows a release that misses counts as ending when its row is due again.

## 12.4 Buses, the flash, sleep

A driver that uses a shared bus holds it from the start condition to the stop condition. Its ceiling is the highest level of a task that uses the bus. While this *transaction* lasts no other context at or below the ceiling starts or goes on, also while the driver waits. So no task ever finds the bus taken. The drivers of SPI and I2C move the bytes themselves (9b.3): their whole time is processor time, and the budget holds it.

An operation that writes or erases flash is a transaction of its memory. Its ceiling is the highest level of a context that writes this memory, or that reads or runs from a part of it that stands still meanwhile. If the code that waits for the end, the vector table or the runtime lies there too, every interrupt is held off: an erase of some 20ms stands in the numbers, and the program is refused at its tick. So the store lies in another bank or another memory than the program (15.7). Neither a limit nor a fault shortens an operation that has begun: its longest time from the data sheet is `w_h`.

A core that sleeps with its clock off needs time to run again (10b.4). This time holds every row up, like a section of the background, and it comes on top of each wait inside a transaction, in `S`, `H` and `w_h`. `idle: wfi` stops no clock; its few cycles belong to the entry of an interrupt.

## 12.5 What makes a task ready

The *starter* `g` of a task is the row that makes it ready:

| Task | `g` | `T` |
| --- | --- | --- |
| with a period | the tick | the period |
| started by an edge, a block or a ring (10.2) | the handler of that interrupt | `T_g` |
| started by an event, with `every >= d` on the arrow | the tick, which keeps the distance | `d` |
| started by an event that one row alone signals, at most once in each of its releases | that row | `T_g` |

- **If `g` lies at or above the task and never waits outside a transaction, the two are one job: `J = J_g`, and `R` counts from the moment `g` is ready.** One of the two is open until the task ends, and the work of `g` is in the sum. The tick and all handlers are such starters, so `J` is 0 for most tasks.
- **Else `J = J_g + R_g`,** and `R` counts from the signal.
- The table counts the deadline from the moment `g` was due, the runtime from the signal, which is later (14.4). A signal that comes too soon waits, up to `d` and three ticks, and the start is due at the tick that gives it (10.5).
- **Any other task that signals start has no number,** since a start can find the one before it still running: two signallers, a signal in a loop, a source with bursts. It is an open row, `starts_can_pile_up`. A row at or below its level has none either, and neither has a task that it starts: `rests_on(<the first open row that it needs>)`. With `every >= d` on the arrow all of them have numbers.

Tasks that start each other in a ring are `Q34220` (11.8).

## 12.6 Where the times come from

- The compiler counts the longest way through the machine code of each body, handler, section and piece of a driver, from the cycles of each instruction in the file of the core (24.5). A way with an instruction that has none is `Q34605`. The count has two ends, and the upper one waits for each line of the flash.
- The budget has to hold the upper end: `Q64501`. A lock body is as long as its upper end, unless `budget d` is written on it.
- What the hardware adds to an interrupt stands in the file of the core: entry, exit, and on an AVR the one instruction of the interrupted code that runs between two handlers. Of handlers that share a vector each one pays for reading all flags.
- Times are rounded against the program, and a clock with a tolerance counts at its worse end.
- A time that was measured on the board (chapter 17) stands beside the count and moves no row (18.4): a run that took 4us does not show that none takes 11us.

So a met row says: if no code runs longer and no source comes more often than the table has it, no release is late. It is ASSUMED, because these times are estimated (18.3).

## 12.7 A release that is late

When a release of a task is late, how the runtime notices it and what follows stands in 14.4. Its time begins there no earlier than here: a met row whose numbers hold is never called late.

A late release is a fault of the program, not of one task: a number in the table is false, and the row that is late need not be the one that ran too long. A task that runs over its budget and ends in time is not stopped.

## 12.8 Examples

Times in ms. Each stands in `ref/response_times.txt` with its result.

1. `a` and `b`, `every 10ms budget 6ms` each, share a level: 12 fall into 10, refused at `a`. With `budget 3ms` each `R = 6`: met.
2. A transaction. `hi every 10ms budget 0.2ms` and `lo every 1s budget 0.1ms` write into one memory; their waits for it can last 2.1 and 3.1. `mid every 100ms budget 50ms` lies between them. `W` of `lo` is `0.1 + 3.1 = 3.2`. `hi` waits only inside its own transaction: `R = 0.2 + 2.1 + 3.2 = 5.5`. `mid`: `R = 50 + 3.2 + 7 * 2.3 = 69.3`.
3. The carry. `hi every 20ms` computes 1, waits 1, computes 6; `mid every 40ms deadline 22ms budget 8ms`; `lo` takes twice a lock that `hi` also takes, 4 each. `R_hi = 7 + 1 + 2 * 4 = 16`, its carry is `16 - 7 = 9`, and `R_mid = 8 + 4 + ceil((26 + 9) / 20) * 7 = 26`: refused. Charging the wait as if it were work gives 20, but a run takes 26.
4. Two ways. `t` computes 4; on one way it waits once for 20, on the other three times for 2. Below it a lock of 10 at its level. `S = 20`, `o = 3`: `R = 4 + 20 + 4 * 10 = 64`. A run on the first way takes 44, one on the other 50.
5. Two signallers. `a every 100ms` and `b every 150ms`, budget 1 each, signal `go`, and `go -> run w() budget 2ms;`. `w` is open: `starts_can_pile_up`, and `low every 400ms budget 3ms` below it too: `rests_on(w)`. With `every >= 100ms` on the arrow `w` is met at 4 and `low` at 7 (the tick left out).
6. A starter, in us. The tick needs 2 every 20, the handler `adc` 2 every 50, and it starts `run current() deadline 40us budget 25us;`. Below them a lock of 3 holds all up. `J = 0`, and `R = 25 + 3 + 2 * 2 + 2 = 34` from the event at `adc`: met.

## 12.9 What this rests on

- The proof is in `ref/response_times_proof.md`. It needs the rules of chapters 10 and 11, the bounds of the table, some work behind every wait, and that transactions do not nest.
- `ref/response_times.py` is the reference: it reads the numbers of a program and prints every `R` and `W`. A compiler gives the same lines for `ref/response_times.txt`.
- `ref/response_times_attack.c` is a processor with levels, ceilings, sleep and a late tick, and it knows no equation. In 6,000 random programs with 37,199 numbers, at the shortest periods that the reference accepts, no run passed one, and 43% came within a tenth. It finds each of 45 wrong versions, and so do at least 8 of the 514 programs in the file.
- The carry: G. Nelissen, A. Biondi, 2018, https://core.ac.uk/download/186455643.pdf. The trap it avoids: J.-J. Chen et al., 2019, https://openaccess.city.ac.uk/id/eprint/26150/.

Not claimed: the cycles that the copy hardware takes from the core (a million copies a second are about one percent at 170 MHz); what another chip does; the time from an input to an output that passes through several tasks; that the numbers are sharp.
