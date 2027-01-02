# 9. Blocks of the chip: claims and timers

Status: current | checked

A *block* is a part of the processor that works beside the core: a timer, a converter, a serial port. A program claims a block once, says in the units of the thing itself what it wants, and gets a handle. This page says what all claims have in common, which rates a block makes, and how a timer gives duties. Page 9a has the converters and the sensors, page 9b the ports and I2C, page 9d CAN, SPI and memories, page 9c bridges, steppers and encoders.

## 9.1 What you write and what you read

A key changes the speed of a fan in steps:

```quartzite
let tim2 = board.tim2.claim(at: 20kHz);
let fan = tim2.ch(1).pwm(out: board.fan);

task cool(key: Input, fan: Pwm) {
    static speed: Duty = 0%;
    static down: bool debounce(20ms) = false;
    let was = down;
    down = key.pressed();
    if down and not was {
        speed = if speed < 100% { (speed + 25%).to(Duty, .sat) } else { 0% };
        fan.duty(speed) commit at tim2.update;
    }
}

run cool(board.key, fan) every 5ms budget 10us;
```

The commonest mistake is a duty that does not say when it counts:

```text
T20202 commit_point_missing: `fan.duty(speed)` does not say when the new duty begins
  --> fan.qz:11:9
11 |         fan.duty(speed);
   |         ^^^^^^^^^^^^^^^
   = fix: fan.duty(speed) commit at tim2.update;
```

## 9.2 Claims

- **A claim stands at the top level and holds for the whole program.** In a body it is `Q43021 claim_not_at_top_level`. A second claim of a block or of a channel is `Q43001 claimed_twice`, with both places; a block that the runtime has is `Q43002 resource_consumed_by_runtime`, with those that are free.
- **It names no pin.** The board file says which net has which function, `u2.pa2 as usart2.tx`. `board.usart2.claim(tx: board.pa2, ..)` is `Q20327 arguments_mismatch`, without the `tx:` it is accepted. A block whose functions no net has is `Q07009 hardware_absent`, and the message names pins that could have them.
- What only you can decide has to be written, such as the speed of a port. Where a key can be left out, the tables say what then holds.
- The start sets every claimed block up before the first task runs (15.2). No program names a register: a block without a driver gets a file of its own (chapter 16).
- A key that a claim does not know is `Q20327` too, and the message lists those that it knows.
- **A block hides nothing.** Each flag by which it tells of an error or a loss has an answer on these pages, or the driver sets the block so that it cannot rise: a fault line `tripped()`, a counter of edges `lost()` (page 9c), a converter `Timeout`, `none` or a panic (page 9a), a port or a bus its errors (pages 9b and 9d).

## 9.3 Rates and times

1. **A rate is what can be measured at the pin.** With `at: 20kHz +/- 1.5%` the true rate lies in this interval, with the clock of the board at either end of its band. Without an interval 2 percent on either side are meant, for a time too: `dead_time: 100ns` is 98ns to 102ns.
2. Of the settings that keep to it the compiler takes the one with the rate nearest to the middle; of equal ones the one with the smallest divider. **For duties the steps go first:** it takes the smallest divider whose count nearest to the wanted rate fits into the counter and keeps to the interval. So `at: 600Hz` from 170MHz has 56,667 steps, and not 673 for a rate that is better by five millionths, and `at: 50Hz` has 65,385 and is right to 6 millionths. Only if no divider has such a count, the smallest one counts that keeps to the interval at all.
3. If there is none, it is `Q43016 rate_unreachable`, for a serial port `Q06101 clock_baud_unreachable`, with the nearest one. No setting is better than the clock: on an oscillator that is good to 1 percent `at: 20kHz +/- 0.5%` is refused and `+/- 1.5%` accepted.
4. The band of the clock stands in the file of the chip or of the crystal, over all temperatures that the board allows, and may be wider on one side. Where only its two ends are known, *nearest* counts from the middle between them.
5. A time counts at the end of the clock that is worse for it: a least time at the fast end, a greatest one at the slow end. An interval such as `dead_time: 95ns..=105ns` gets the length nearest to its middle, a least time the shortest length that lasts long enough.
6. The ends of an interval belong to it. The report prints each rate and time at both ends of the clock.

## 9.4 Duties

| Claim of a timer | Without it | |
|---|---|---|
| `at:` | must be there | how many periods a second |
| `count: .center` | `.edge`, on an ATmega `.center` | `.edge`: each pulse begins with the period. `.center`: it lies around the middle of the period |
| `repeat: 4` | 1 | `update` comes with every fourth period |
| `break: .outputs_disabled` | a panic sets the pins one by one | a fault line and a panic switch all outputs off at once (9c.2) |

| Channel, `tim2.ch(1).pwm(..)` | Without it | |
|---|---|---|
| `out:` | must be there | the net, which the board gives to this channel, `as tim2.ch1`; else `Q07101 pin_use_missing`, with its channel |
| `out_n:`, `dead_time:` | one output | the second switch of a half bridge (9c.2) |
| `max: 88%` | 100% | no duty is greater: one above it is held there, and nobody is told. It is rounded down to a step. Give the controller in front of it the same limits (21.3) |

- **The duty is the share of each period in which the net is on**, as the board file means it (8.2). 0% and 100% hold it for the whole period, without a spike, on every chip. Between them it is rounded to a step of the timer, a half up; the report prints how many there are, 8,500 for 20kHz from 170MHz.
- `duty` takes a `Duty`, 0% to 100%. `fan.duty(50%)` is accepted, `fan.duty(0.5)` and `fan.duty(128)` are `Q25512 percent_sign_missing`. A type that goes further is `R25001`: `.to(Duty, .sat)` brings it inside (3.5).
- A time becomes a duty by its period: a servo that wants 1ms to 2ms in each 20ms gets `servo.duty((t / 20ms * 100%).to(Duty, .round))` from a timer with `at: 50Hz`.
- **`commit at tim2.update`: the running period ends as it began, and the new duty begins with the next `update`.** The write does not wait. Without it `T20202`, with the event of another timer `Q03301`. `tim2.update` is also a source: `tim2.update -> run f(..) budget 20us;` (10.2).
- With `.center` an `update` comes once in a period, in the middle of the gap between two pulses. There the current of a coil is at its mean, and a converter that this timer triggers reads it (9a.3).
- A channel with one output drives from the start of the program, at 0% until the first write. With `dead_time:` or `break:` it is off until `enable()` (9c.2). The net needs a safe level (`Q07103`, 14.6).
- `std.pwm3(a, b, c, max: 88%)` makes one handle, a `Pwm3`, of three channels of one timer; `pwm.duty(Duty3(a: x, b: y, c: z))` writes all three. A field that is missing, unknown or there twice is `Q25522 fields_mismatch`. A task that this timer starts, directly or through a converter, ends before the next `update` (9a.3), so all three begin together. **For a task that writes duties a late release is a panic,** also when its run line has a `count`. From any other task an `update` can fall between the three stores, and one or two phases have their old duty for one period more.

## 9.5 Which block is driven where

| | STM32G474 | RP2040 | ATmega328P, 32U4 |
|---|---|---|---|
| duties with `.edge` | yes | yes | no: at 0% the pin would still be on for one clock in each period |
| duties with `.center` | timers 1, 8 and 20 | yes | timer 1; on the 32U4 timer 3 too |
| `repeat:`, `out_n:`, `break:` | timers 1, 8 and 20 | no | no |
| most steps in a period | 65,535, with `.center` 65,534 | the same | 65,534 |
| steps, encoder (9c) | encoder, in the timer | no | both, by handlers |
| converter (9a) | when it is read, by a trigger, without a pause | at a rate, into a ring | when it is read |
| serial ports (9b) | yes | yes | yes |
| I2C (9b), SPI, CAN (9d) | yes | no | no |
| copy hardware (9d) | yes | yes | there is none |

- A claim that this table denies is `R10213 form_of_later_version`, one of a block that the chip has not `Q07009`. On an Uno the tick has timer 0 and timer 2 has no driver: a PWM on d5 or d3 is refused, and the message names d9 and d10.
- The timers 2 to 5 of the G474 have no counter for `repeat:`. With `.center` they would give two updates in a period, one of them in the middle of a pulse.
- One step less than the register holds: 100% needs a compare value that the counter never reaches.
- To measure the length of a pulse or the time between two edges with a timer is not in 1.0. An edge can start a task (10.2), and `now()` is good to a tick.

## 9.6 What this rests on

- `ref/rates.py` is the reference for 9.3: from the clock of a block, its dividers, counters and lengths it gives the setting that a claim takes, or why there is none; `ref/rates.txt` has 592 questions. `ref/rates_attack.c` knows no formula and tries every setting of a small block one after the other. Both agree on 120,000 random questions, and each of 37 wrong versions was found.
- `ref/timers.py` is the reference for 9.4, with the pulses and updates of a channel; page 9c says more about it.
- To check: RM0440, chapters TIM1/TIM8/TIM20 (the repetition counter, the compare value at the top with `.center`) and TIM2 to TIM5 (that they have none); the data sheet of the RP2040, 4.5 (0% and 100%, and `.center`, where the driver turns the output round so that the compare value is taken over in the gap); DS40002061, timer 1 (fast PWM with the compare value 0; phase correct PWM at both ends, and the flag at its top); DS12288, the inner oscillator (its drift over temperature comes on top of its error at 30 degC).

Not claimed: that a net on a slow driver follows a pulse of one step; anything about the clock beyond the band of its file.
