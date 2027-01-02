# 14. Errors, cleanups and panics

Status: current | checked

An *error* is what the program has a line for: a part does not answer, a checksum is wrong. It ends at most one release, and the program goes on. A *panic* is the end of the program: the outputs go to their safe levels, the cause is kept, the chip starts again.

## 14.1 What you write and what you read

```quartzite
shared batt_errs: u16 sat = 0;

task monitor(batt: Sensor<auto>, low: Output) {
    let v = try batt.read();
    low.set(v.hi < 3300mV);
}

run monitor(batt, board.low_led) every 1s deadline 100ms budget 1ms
    on .error -> count(batt_errs, consecutive: 5, then: panic);
```

When `batt.read()` fails `try` ends this release, the run line adds one to `batt_errs`, and a second later the task tries again. The fifth one without a good release between them is a panic. Without its last line the program is refused:

```text
Q34706 task_on_error_missing: `monitor` can end with `Timeout`, and its run line does not say what happens then
  --> batt.qz:8:1
8 | run monitor(batt, board.low_led) every 1s deadline 100ms budget 1ms;
  | ^^^
  = fix: on .error -> count(batt_errs, consecutive: 5, then: panic)
```

## 14.2 What is an error and what a panic

An error comes from an operation whose header names it (`-> T!E`, chapter 6), from a limit that passes (`Timeout`), and from a late release where the run line counts errors (14.4). It carries no value: `error.Timeout` is the same error in the whole program.

A panic has one of these causes. The record (14.7) tells them apart:

| Cause | `kind` | `number` |
|---|---|---|
| `panic(.valve_stuck);`, a `.to(T, .trap)` whose value does not fit, a step of the start that fails or is cut off (15.3), every other place in the report | `.place` | of the place |
| chip or board are not those of the image (15.2) | `.identity` | 0 the chip, 1 the board; `status` has what was read |
| a fuse of an AVR is not that of the image | `.fuses` | address of its byte; `status` has the byte |
| a fault of the processor, such as an access that the chip refuses | `.processor_fault` | 0 |
| the stack reaches its end (15.5) | `.stack_full` | 0 |
| an interrupt that nothing binds | `.unbound_interrupt` | of the interrupt |
| a late release where being late is no error (14.4) | `.late` | of the task |
| the error at which a run line gives up (14.3) | `.errors_in_a_row` | of the task |
| a watched task without a sign of life (13.3) | `.not_alive` | of the task |

- An AVR notices neither a refused access nor a full stack.
- Nothing catches a panic: nobody can say which data are still whole.
- `panic(.name)` may stand in every body, a cleanup too, and you choose the name. A function may end with it. The report lists every place that can panic.

## 14.3 An error leaves a task

An error leaves a task by `try` or by `return error.Name;`. The cleanups run (14.5), the release is over, and the run line answers: `on .error -> count(c)` adds one to `c`, `on .error -> ignore` does nothing, `on .error -> panic` is a panic.

- A body that an error can leave needs such an answer, else it is `Q34706 task_on_error_missing`.
- With `consecutive: n, then: panic` in the brackets of `count` or `ignore` the `n`-th error is a panic; the count begins again behind each release that ends in time and without an error. `n` is a constant from 1 on, below 2^32.
- A watched task with `count` or `ignore` needs it: a release that ends with an error is a sign of life too (13.3), so nothing else finds a task that only fails. A task with `count` that a mode stops needs it too, for the change waits while a release is open (10b.3). Else it is `Q34708 consecutive_missing`.
- An absent value that leaves by `try` counts as an error. With `catch return` or `orelse return` the release is a good one, and nothing is counted.
- `c` is a shared unsigned integer with the store mode `sat`, else `Q34710 on_error_count_store_mode_missing`: write `shared errs: u16 sat = 0;`. It counts every error and stays at its greatest value.
- No error leaves a handler or a task of the background, for no run line would count it: `Q34707 error_escapes`. In a loop of such a task `catch continue` tries again; in a handler a `match` has an arm for every case.
- In 14.1 a dead sensor starts the chip again every four seconds. To go on, answer in the body: `match batt.read() { ok(v) => low.set(v.hi < 3300mV), _ => low.set(true) }`.

## 14.4 A late release

- **A release is late when it is open for longer than its deadline.** Its time runs from the tick or the event at which it is due (10.3), or from the tick that gives a start which had to wait for its spacing (10.5), to its end.
- **Every late release is noticed**: at its end the runtime looks at the clock, and one still open is found by the first tick at or after its deadline, one of a ring also by its next event (7b.2).
- **Without `count` it is a panic.** So it is, with `count` too, for a task that a ring starts, that reads a group of a trigger (9a.3) or that writes duties (9.4): the hardware does not wait. Where being late and the last allowed error come together, the cause is `.late`.
- **With `count` the release goes on, and each deadline that passes is an error**: one when it is open for longer than `D`, `D + T`, `D + 2 * T` and so on, `D` being the deadline, `T` the period. For a task that events start `T` is the least time between two of them, and `D` where nobody states one. The errors go into `c` in one store at its end, and an error with which it ends adds nothing. A body without errors may have `count` too.
- A release that the period gives while another one is open is left out. A start by an event is kept, once, and its time runs from the event.
- With `every`, and while no mode stops the task, at most `n * T + D` passes from the end of one release to the end of the next, `n = 1` without `count`. This bounds the sign of life (13.3). One that events start has no bound.
- A late handler is not noticed: nobody knows when its event came. No tick is lost (chapter 12).

A task `every 10ms deadline 10ms on .error -> count(errs, consecutive: 3, then: panic)`:

| Due at | Open for | What happens |
|---|---|---|
| 10ms | 13ms | late at 20ms, one error; the release due at 20ms is left out |
| 30ms | 5ms | it ends well, the count begins again |
| 40ms | for ever | late at 50ms, again at 60ms, and at 70ms the third error: a panic |

## 14.5 Cleanups

```quartzite
fn renew(f: &mut Flash[Locked], page: u16) -> void!FlashError {
    f.unlock();
    defer f.lock();
    try f.erase(page);
}
```

- `defer s;` runs `s` on every way out of its block: the end, `return`, `break`, `continue`, `try`, and a limit that stops a wait. `errdefer s;` runs only when an error or such a limit leaves the block, not when an absent value does.
- It counts from its line on: a way out above it does not run it. A panic runs none.
- The blocks that are left are cleaned from the inside out, in each block the latest cleanup first. What leaves, the value of a `return` or the error, is fixed before.
- A cleanup is left at its end only. A `try` or a `return` in it, or a `break` or `continue` out of it, is `R25816 error_in_cleanup`, also where no way reaches it: `defer { try f.erase(0); }` is refused, `defer { f.erase(0) catch { bad.signal(); }; }` accepted. A limit around it does not stop it.

## 14.6 The panic path

Every panic takes this path, also one while the program starts:

1. **It gets a stack of its own, and no interrupt is taken any more.** One that a core cannot mask starts the path again.
2. **The bridges open.** Each timer claimed with `break:` switches its outputs off. First, for in a short circuit a transistor lasts microseconds. A dead short has to be ended without the core, by the driver or the break input (cuprite 6.5); the path is for anything slower.
3. **The pins go to the safe levels of the board file (8.2):** the arm pins of the one-shots first (chapter 7b), then every other pin that the program or a timer drives. The port gets the level, and may drive the pin, before it takes it from its timer.
4. **The record** is written (14.7), but never over a whole one that no program has been told yet (15.3): the first cause stays.
5. **The chip is reset**, on an AVR by the watchdog at its shortest time.

- **Behind step 3 no pin of the steps 2 and 3 changes any more.** A core that stops before leaves them as they are until the watchdog, if there is one, resets the chip. On an RP2040 the watchdog runs from the crystal after the start: if that stops nothing resets the chip (to check). The pins of ports and buses stay with their block, which sends on.
- Steps 1 to 4 wait for nothing, and the time of the watchdog holds them (13.4). The report prints the longest time from a fault to the open bridges and to the last safe pin, with an erase that holds the core up and one new start of the path in it. For an open bridge it has two rows: *a fault in the program*, this time, and *the core stands still*, the longest time of the watchdog (13.4). If the board allows less for a bridge, it is `C53807 panic_path_slow`.

`runtime { panic: reset_after(blackbox) }` is this path, `panic: reset_system` the same without step 4. Any other value is `Q20318 fact_unknown`. To start the chip again on purpose write `panic(.restart)`.

## 14.7 The record

`let bb = board.blackbox;` is a `?BlackBox`, the record of a panic. It is `none` when there was none since the supply came on, and when it is not whole.

| Field | Says |
|---|---|
| `kind`, `number: u16` | the cause, as in 14.2 |
| `starts: u8` | how many starts there were since, this one too; at 255 it stays |
| `open: u32` | one bit for each of the first 32 tasks of the report: 1 when its release was open |
| `address`, `caller: u32` | where the core was, and where that function returns to; 0 if the stack is broken, and on an AVR |
| `status: u32` | the fault bits of the core, or what was read (14.2), else 0 |
| `image: u32` | the start of the hash of the image: which report to read |

- **The record stays until a program has been told of it and then a panic, or a start that the watchdog ended, writes a new one**, or the power is lost. `starts` counts starts and no more: whether this panic ended the last run of the tasks says `board.reset_cause` (15.4).
- The path takes the mark of the record away before the first word, and sets it as its last store. Behind the words stands their CRC-32 (IEEE 802.3, start and end `0xFFFFFFFF`). So a record that was cut off or lost its power for a moment is `none`. `starts` stands outside of the CRC, so such a moment can make it wrong, and `board.reset_cause` with it.

## 14.8 After the reset

The program begins as after power-on, the clock at 0. Three things live on: the record, `retained` values (15.6) and what was stored (15.7). To stop trying at every start a program counts in a `retained` value.

## 14.9 What this rests on

- `ref/run_line.py` is the reference for 14.3 and 14.4, `ref/run_line.txt` has 358 programs. A clock with a tick handler and a watchdog agrees on 1,000,000 random ones and sees each of 44 wrong versions. For 14.5 it is `ref/outcomes.py` (6.7).
- Why `n * T + D`: behind an end the task is due again within `T`; that release is late after `D` and once more in each `T`, and the `n`-th time is the panic.
- `ref/panic_path.py` gives the stores of 14.6 for a set of pins on each kind of processor, `ref/panic_path.txt` has 323 sets, three with a cause. A machine of pins, bridges and memory carried them out for 60,000 random sets, with a handler, a stop or a new begin at every place. Behind step 3 all were safe, and every later start found the right record. Each of 34 wrong versions came to harm.
- To check: whether a Cortex-M whose stack is full enters the path (bench).
- Taken for granted: the pull on each net that the program drives, that only the program writes to a port, that a reset keeps the memory of the record.
- Without a watchdog nothing ends a core that stands still. A pin whose safe level is waived keeps its level until the reset.

Not claimed: a record of a panic when the core stops before step 4; the outputs of other chips; a record where the program holds its own supply on, or a boot loader uses its memory; that a transfer or a write to the flash that the reset cut off is whole.
