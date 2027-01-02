# 15. Start and memory

Status: current | checked

This page follows a program from the reset to its first task, and says what happens when a step fails. Then it says where its data lie and what outlives a reset or a loss of power.

## 15.1 What you write and what you read

```quartzite
layout Setup { target: u8, gain: u8 }
const plain: Setup = Setup(target: 40, gain: 10);

let cause = board.reset_cause;
let st = board.store.claim(Setup);
shared errs: u8 sat = 0;

task warmer(st: Store<Setup>, up: Input) {
    static was: bool = false;
    let down = up.pressed();
    let press = down and not was;
    was = down;
    if press {
        var s = st.load() orelse plain;
        s.target = s.target +| 1;
        try st.save(s);
    }
}

run warmer(st, board.up) every 100ms budget 1ms on .error -> count(errs, consecutive: 3, then: panic);
```

Each press of the key raises the target by one, and the target outlives a loss of power. The commonest mistake is not to ask why the program was started:

```text
Q37203 reset_cause_unread: the program does not ask why it was started
  --> warmer.qz:1:1
  = fix: let cause = board.reset_cause;
```

## 15.2 From the reset to the first task

| Step | What happens | What it waits for |
|---|---|---|
| 1 | The stack is set. What a boot loader or an earlier run has left running is stopped. The flags of the reset and the note of the last start are read (15.3). | |
| 2 | The watchdog starts, with the time `startup` of its line (13.5). Without a line one that still runs is switched off. | its clock takes the setting over |
| 3 | Statics, shared objects and queues get their first values, `retained` values are checked (15.6). | |
| 4 | Chip, fuses and board are compared with what the image was built for. | the pulls of the identity pins; on an ATmega an EEPROM byte that the reset met, 3.4ms |
| 5 | The clock of the program starts. | regulator, oscillator, PLL, the waits of the flash |
| 6 | Inputs and outputs get their modes (8.4). | the pulls |
| 7 | The claims, in the order of the text: a block gets its settings, then its pins get their modes. The store is read (15.7). | the calibration of a converter |
| 8 | The interrupts of the drivers are opened, and the parts on the buses start side by side (chapter 9). | the slowest part |
| 9 | The watchdog gets a kick, the time of 13.4 and another kick. The tick begins, all sources are opened, the first tasks are due (10.7). | the watchdog, as in step 2 |

- **Each step first gives the blocks that it touches their clock, and reads it back.** Without it a block takes no setting and reads as 0. That holds for the timer of the tick too, in step 9. While an ATmega writes an EEPROM byte its fuses cannot be read, so step 4 waits.
- No handler of the program runs before the first task. Until step 6 each pin, but for the identity pins, is as the reset or the loader left it, and the pulls of the board hold the outputs.
- **The report prints the longest time of each step and their sum.** The sum from step 2 on, without a boot loader, is below `startup`, else `Q34308 startup_too_long`.
- On a G474 with `startup 1.5s` the watchdog takes up to 2.7ms in step 2 and again in step 9, five periods of its divided clock.
- Step 4: `fuses { clock: crystal, bod: 2.7V }` names settings that no program can change and on which this one relies. A clock that the board does not have is `Q07004 fuse_clock_disagreement`. If the board file has an `identity: strap(..)`, the policy says `startup.identity: check`, else it is `Q07216 startup_identity_undecided`. With `identity: none` only chip and fuses are compared.
- An Uno has `bod: 2.7V`, and its core needs 3.8V at 16MHz: an open row of the report.

## 15.3 When a step fails

- **Every wait of the start ends by itself.** The file of the processor gives its longest time. The wait counts its looks at the flag, for the fastest clock that the chip can have then, so it never gives up too early. The report counts for the slowest.
- When the time is over, the start takes the panic path (14.6). The record says `.place`, and under its number the report has the name: `start: the PLL does not lock`. Step 4 says `.identity` (number 0: the chip, 1: the board) or `.fuses`; what was read stands in `status` (14.2).
- The watchdog is there for what no count finds, a core that stands still. No step before it waits. On an RP2040 it runs from the inner oscillator until step 5, and can take up to seven times as long there.
- **A start that is cut off leaves a note and takes nothing away.** Each step first writes its number into a few bytes of RAM, kept like a `retained` value, beside what ended the last run of the tasks. The last store before the first task ends the note.
- If the watchdog ended a start behind step 1, the next one finds the note and writes the record: `.place`, and in the report `start: step 5`. On an Uno, whose loader clears the flags, every start that was cut off counts as such a one.
- **The record of a panic stays until a program has been told.** A start that fails meanwhile writes none over it; it only counts in `starts` (14.7), and the step where it stood is in the note, for a debug probe.
- With a `watchdog` line no start hangs, and none fails without a trace. The chip starts again and again, for many causes pass, such as a cold crystal.

## 15.4 Why the program was started

`board.reset_cause` has the type `ResetCause`. It says what ended the last run of the tasks, however many starts were cut off since:

| Value | The run was ended by |
|---|---|
| `.panic` | the panic path; `board.blackbox` says where |
| `.power` | the supply: it came on, or it was too low |
| `.watchdog` | the watchdog: the tick or the panic path stood still (13.6) |
| `.pin` | the reset pin, or a debug probe |
| `.unknown` | something else, or a boot loader has cleared the flags, as the one of an Uno does |

| What happened | `reset_cause` | `blackbox` |
|---|---|---|
| `fly` is late; in the next start the PLL does not lock; the one after it gets through | `.panic` | `.late`, `starts` 2 |
| the supply comes on; the watchdog ends the first start in step 5 | `.power` | `.place`, `starts` 1 |

- It is `.panic` when the last run left the record; one that a start has left does not change what is told, and `starts` only counts. `panic: reset_system` writes no record: there a G474 says `.panic` for a debug probe too, and an ATmega `.watchdog`, for there the watchdog does the reset.
- If a chip shows several flags, the file of the processor says which one counts (16.6): on a G474 the pin counts only when no other flag is up, for every reset sets it; on an RP2040 the watchdog goes before the supply.

## 15.5 Where things lie

| What | Where | After a reset | After a loss of power |
|---|---|---|---|
| code, constants, tables | flash | there | there |
| the stack of all contexts | the lowest addresses of the RAM | empty | empty |
| the stack of the panic path | RAM, above it | empty | empty |
| `static`, `shared`, events, queues, rings | RAM | first value | first value |
| `retained` values, the record of a panic, the note of the start | RAM | there | first value, `none` |
| the stored record | the last two pages of the flash; on an ATmega the EEPROM | there | there |

- Every object has a fixed place, and the report lists it with its size. There is no heap. What does not fit is `Q88003 region_capacity_exceeded` at its line.
- `runtime { ..board.runtime, stack: 4KiB }` says how large the stack is. The compiler adds up the deepest calls and what each interrupt puts on top; if that is more, it is `Q98001 stack_bound_exceeded` with the path. Recursion is `Q38001 recursion_in_firmware`.
- Below the RAM of a G474 or an RP2040 lies no memory. A stack that gets too deep all the same, by a C function, faults there and spoils no data: a panic, `.stack_full` (to check on each chip). On an ATmega its registers lie there, so its stack is at the upper end, and nothing notices when it grows into the data.

## 15.6 `retained`

```quartzite
task motor(m: Output) {
    retained tries: u8 = 0;
    static begun: bool = false;
    if not begun { tries = tries +| 1; begun = true; }
    m.set(tries <= 5);
}
```

From the sixth start that reaches this task the motor stays off, until the power is lost.

- `retained tries: u8 = 0;` stands where a `static` stands, is read like one, and is stored with `=`, as a whole or a field of it. After any reset it has its last value, after a loss of power the one of the text, after a dip of the supply one of the two.
- **A reset in the middle of a store leaves the old value or the new one.** The value lies in the RAM twice, each time with a check word, and a store renews both (15a.7).
- **It is not lent with `&mut`,** `Q43014 retained_lent`: a function could not renew the check word, and the next start would find the old value. In place of `bump(&mut tries);` write `tries = next(tries);`.
- A new program finds the value when it lies at the same place, under the same name and type, in a task whose run line hands over the same.
- An `Instant` cannot stand here or in the store, for the time begins anew: `Q20001`.

## 15.7 The stored record

- `board.store.claim(Setup)` gives the one store of a program, a `Store<Setup>`. The record is a layout. A program that claims `board.flash` has none (7.7). An RP2040 has no store in 1.0: `Q07009 hardware_absent`.
- `st.load()` has the type `?Setup`. It is `none` when nothing is stored, and when what is stored has other fields.
- `try st.save(s)` ends when the record is there, or with `error.Failed` when the memory reports a fault. It runs to its end like an erase (11.7) and is a transaction of the memory (12.4). The report has its longest time: for a small record on a G474 50ms at the first save and 25ms later, on an ATmega 0.1s and 3.4ms more for each byte.
- **Whatever cuts a save off, a loss of power, a reset or a fault of the memory: `load` gives the record of the last save that returned, or that of a save which was cut off since.** There is one exception, some 50 cuts at the same bad moment (15a.5). Until the next save it can be one of them after one start and the other after the next.
- To save again what this run saved last writes nothing. The report prints how many other saves the memory lasts: 20,000 if a page bears 10,000 erases, 10,000 if each of them is cut off.
- `lithos flash` leaves the record alone. **But a field that is new, gone, renamed or of another range makes another layout, and the stored settings are lost:** `load` gives `none`. A program that needs them has to ask for them again.

## 15.8 How the store keeps its promise

Two pages take turns: chapter 15a has the bytes and the steps.

## 15.9 After a sleep

A core whose clock stood still in a sleep does step 5 again before the first line of a handler runs. 10b.4 says how that time counts. With `idle: wfi` the clock runs on, and waking is part of the entry of an interrupt.

## 15.10 What this rests on

- `ref/start.py` is the reference for 15.2 to 15.4, with 420 programs in `ref/start.txt`: what a program is told after a history of runs and starts, and the order in which a start touches the blocks. Its search goes through every history on four chips, with a reset behind each store: 35,734 states, nothing untrue is told.
- `ref/start_attack.c` gives the same results for 600,000 random programs. On a RAM of bytes, with a reset behind any of them and losses of power that spare a part, 43 million starts told the truth. Each of 40 wrong versions is found.
- `ref/retained.py` goes through every history of 15.6 with a reset behind each store; `ref/retained.txt` has 362 vectors for the starts and the stores.
- To check: which clock the five periods of the watchdog mean (RM0440, independent watchdog); that the loader of an Uno leaves its serial port on, 3.8V at 16MHz, the 3.4ms and the fuses that cannot be read meanwhile (DS40002061); the flags and the watchdog of an RP2040, and that SYSINFO reads as 0 in its reset (its data sheet, 2.12.8, 2.14, 2.17, 2.20 and 4.7).

Not claimed: an end to the tries of a chip that never gets through its start; the right cause when a loss of power leaves a part of the RAM as it was, or when a second reset, in a loader too, comes before step 1 has written its note: then the flags of both lie one over the other.
