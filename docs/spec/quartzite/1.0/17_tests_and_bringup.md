# 17. Tests and the bring-up of a board

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

A *test* runs the image that ships on a simulated board and says what has to happen there. The *bring-up* leads a person through the first hour with the real board and leaves a record. This page says how both are written, how a run is judged, and what a test that has passed does not say.

## 17.1 What you write and what you read

`tests/blinks.qz` beside the program `blink`:

```quartzite
probe falls: board.led.fell();

test blinks {
    duration 5s;
    expect period: count(falls) in 4..=5;
}
```

`lithos test` answers `1 test: 1 passed`. With `every 400ms` in the program it answers:

```text
blinks: failed
  period: `falls` came 6 times from 0s to 5s, asked are 4 to 5; the last one came at 4.8s
  --> tests/blinks.qz:5:5
5 |     expect period: count(falls) in 4..=5;
  |     ^^^^^^
  = note: the nets of this run are drawn in derived/test/blinks.vcd
```

## 17.2 A test

- A test belongs to the program in whose directory `tests/` lies, and sees its names. `test idle skip assumed("no source yet", expires: 2027-06) { .. }` is left out and counts as a waiver (18.6), but `lithos test idle` runs it; without the reason it is `T10101 skip_without_waiver`.
- It begins with its length, `duration 5s;`, else `T10103 duration_missing`. Each `expect` has a name, else `T10102 expect_without_name`, and is a row of the report.
- **A test has to be able to fail.** Each one runs a second time with the processor held in reset. If it passes there too, it is `T10105 test_cannot_fail`: `expect no_fire: count(fires) in 0..=0;` alone also passes for a program that never starts. A second line, such as `expect started: count(beeps) in 1..=2;`, repairs it.
- A test looks at the board from outside: at nets, at parts and at what a function gives back. `expect zero: count == 0;` for a name inside the program is `Q18212 expect_inside_program`.
- In a board file `test two_drivers expects driver_contention { board t rev a { .. } }` passes when the small board is refused by this rule.

## 17.3 What happens to the board

`drive` sets a supply, a net, a quantity of a part, a switch or a `shared` object of the program; an object that is locked is set when the lock is over. What nobody drives has the value that the board states.

| `drive <what>: ..` | |
|---|---|
| `drive board.vbat: 3.7V;` | this value from the start |
| `step(0A -> 5A, at: 1ms)` | the first value, from this moment on the second |
| `ramp(4.2V -> 3.0V, over: 2s)` | a straight line from the start, then the second value |
| `pulse(closed, at: 1s, for: 200ms)` | this value for a time, before and after it the old one; several stand behind each other with a `,` |
| `trace("flight.csv")` | a recording with the columns `t[s],pressure[kPa]`, straight between its samples |
| `text("go\n", 115_200, at: 1s)` | bytes on a serial line; a sender that is 2% fast is written with its true speed, `117_504` |

`fault <place>: <kind> at 20ms for 5ms;` breaks something; without `at` from the start, without `for` to the end. A net can be `stuck_low`, `stuck_high` or `open`, a part `absent`, a sender on a serial line `silent`, and `board` can have a `power_cut`. Another kind is `T20101 fault_not_possible_here`. A place has one fault at a time.

**A switch bounces.** At each change it shows its new state for a fifth of its bounce time `B`, the old one until four fifths, then the new one. `B` is that of its part, else the policy's `input.bounce`. A program that looks every 5ms at a key with `B = 10ms` and does not debounce it takes two presses out of five for double ones.

## 17.4 What is expected

| `expect <name>: ..` | Holds when |
|---|---|
| `count(falls) in 4..=5` | the probe fired so often |
| `high(board.led) in 11.9%..=12.1%` | the net was at high level for this part of the time |
| `i_dq.d in 4.5A..=5.5A`, also `<=` `>=` `==` | the quantity was inside at every moment |
| `text(board.tx, 115_200) == "hello\n"` | a terminal with this speed read these bytes and no others |
| `holds(board.clamp)` | the requirement of the board held |
| `mix(0V, 1V) == 50%` | the function of the program gives this back, in the simulated processor |
| `mix matches table("mix.csv")` | the same for each line of a table, with the columns `a[V],b[V],mix[%]` |

A probe is `rose()`, `fell()` or `edges()` of a net, or an event of the program. They and `high` speak of the voltage, not of the light: an LED that is `active_low` shines when its net is low.

**The window.** An expectation is judged in one window or in several:

| Behind it stands | Windows |
|---|---|
| nothing | the whole run |
| `after 3ms`, `during 1s..2s`, `within 10ms` | from 3ms to the end; from 1s to 2s; the first 10ms |
| `within 125us after over` | the 125us after each time that the probe `over` fired |

- What happens at the first moment of a window is in it, what happens at its end is not. So the event that opens a window counts in it: `expect once: count(fires) in 1..=1 within 1s after fires;`.
- It passes when it holds in every window, and fails when it does not hold in one of them.
- A window that ends after the run is not judged. If no window is left, because the event never came or came too late, the expectation is *open* and its test has not passed (18.4).
- The terminal is on all the time, with a clock of its own. It looks at the middle of each bit, 8 bits and one stop bit. A byte belongs to the window in which it begins. A byte with a broken stop bit is equal to none.

## 17.5 The simulated board

- **The image runs that ships**, instruction by instruction, with its real interrupts. The drivers store into models of the blocks, which are written from the manual of the chip by somebody who did not write the driver. The parts answer from their part files.
- **Time** is the sum of the clock cycles of the part file and of the times of the blocks. It begins at 0 with the end of the reset. A run shows how long one release took, never how long a release can take: that is chapter 12, and the bench.
- **Every number of the board has its nominal value,** or the middle of its band. Tolerances are the matter of the checks, which look at both ends.
- The RAM begins with a pattern that is not zero, so a value that nobody set shows.
- The board watches by itself. Two outputs against each other, a read of a net that nothing holds, a store that the manual forbids, a C function that breaks its contract (19.5): the test fails with all that it expects. A register without a model ends the test as *not run*, `T50503 no_model`. That is no pass.
- Two runs print the same bytes. `lithos test --trace <file>` keeps every edge, byte and verdict of a run.

## 17.6 The bring-up

```quartzite
test bringup first_hour {
    step blinks observe "the green LED blinks once a second";
    step period measure "time of 20 blinks" in 19.8s..=20.2s;
}
```

`lithos test --bench` asks for the serial number, a name and the day, for no tool reads the clock, and then one step after the other. To `observe` a person answers yes or no, to `measure` a number with its unit; an empty text is `Q18215 observe_text_missing`. The steps have no code: what runs is the image that ships. The tools put steps of their own around them:

| Step | Who | What |
|---|---|---|
| supplies | a person | without power the resistance of each one to ground; then its voltage in the band of the board, each after the one that feeds it |
| written | the tool | the image, read back |
| start | the tool, by a probe | the registers have the reset values of the fact file; after the supply was off the cause of the reset is `.power` |
| *yours* | a person | in the order in which they stand |
| times | the tool, by a probe | the longest run and answer of each task under its budget and its bound (chapter 12) |
| panic | the tool, by a probe | the pins go to their safe levels and the record is right (chapter 14) |
| alone | a person | without the probe, after the supply was off: your first `observe` once more |

- **A failed step ends the run.** Those behind it have no answer. The next try is a new record.
- Without a probe, as on an Arduino Uno, a small program prints what the tool would have read.
- The last step is there because a probe can stop the watchdog and keep clocks running: a program that works beside it may not work alone.
- Measure at least one time with a clock that is not the chip's: a chip that runs at the wrong speed finds itself right.

The record is a text file in `bench/`, and a review can read it:

```text
board blink_board@a  serial 17  by L. Miller  2027-01-14
image 3f9ac1d2  netlist 77c10b4e  steps 5b20e9f1
supplies  passed  v3v3 4.1 kohm to ground, 3.31 V, asked 3.0 V to 3.6 V
written   passed
start     passed  212 registers, cause .power
blinks    passed  yes
period    passed  20.02 s, asked 19.8 s to 20.2 s
times     passed  blink ran 3 us of 20 us, was done after 9 us of 23 us
panic     passed  led low after 2 us, record right
alone     passed  yes
```

A step that failed is its last line: `period failed 21.4 s, asked 19.8 s to 20.2 s`. If the board is not to blame, the person writes `discarded "the stopwatch was started late"` behind it, and the run no longer speaks (18.5).

A program without a `test bringup` cannot close the row "brought up on a board": the tools do not know what it is for.

## 17.7 What a test that has passed does not say

- It is one run, with one value for each part and one moment for each input. Move an input by a millisecond and it is another run.
- Driver and model can share a mistake of the manual, or a wrong reading of it. Small programs that ran on real parts are compared with the models, register by register.
- It says nothing about heat, noise, supplies that rise slowly, or the time that a release can take.
- A record says that this board worked on this day. The next one can have a cold joint.

## 17.8 What this rests on

`ref/expect.py` is the reference for 17.3 (the bounce) and 17.4: it takes the nets, quantities and events of a run and says for each expectation passed, failed or open. `ref/expect.txt` has 330 runs. `ref/expect_ticks.c` walks through a run moment by moment and looks at the nets; it agrees on 300,000 random runs, and each of 41 wrong versions was seen.

Not claimed: that a model does everything that its block does; that the simulated time is that of the chip to the cycle; that a person who answers the steps looked.
