# 9c. Bridges, steppers and encoders

Status: current | checked

Three uses of a timer or of a pin in which a wrong moment breaks something or loses a place: two switches that must never be on together, pulses that a motor counts, edges that tell where a shaft stands. Claims, rates and duties are on page 9.

## 9c.1 What you write and what you read

A bridge for three phases that runs when another task wants it to, and that gives up after three short circuits:

```quartzite
layout Want { run: bool, duties: Duty3 }

let tim1 = board.tim1.claim(at: 20kHz, count: .center, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns);
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);

task drive(want: shared Want, pwm: Pwm3) {
    static on: bool = false;
    static trips: int<0..=3> = 0;
    let w = want.get();
    if on and pwm.tripped() {
        if trips == 3 { panic(.bridge_shorted); }
        trips += 1;
        on = false;
    }
    if not w.run {
        pwm.disable();
        on = false;
    } else if not on {
        on = pwm.enable();
    }
    pwm.duty(w.duties) commit at tim1.update;
}

tim1.update -> run drive(want, pwm) budget 15us;
```

The commonest mistake is a bridge that nobody switches on:

```text
Q43022 outputs_never_enabled: the outputs of `tim1` stay off until `enable()`, and no line of the program calls it
  --> drive.qz:3:12
3 | let tim1 = board.tim1.claim(at: 20kHz, count: .center, break: .outputs_disabled);
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  = fix: if not on { on = pwm.enable(); }
```

## 9c.2 Bridges

- `out_n` is on while `out` is off. At each change both are off for the dead time, so the two switches of a half bridge are never on together, whatever duties the program writes and whenever.
- A pulse of `out` is therefore shorter than its duty by one dead time, and a duty that is no longer than the dead time gives none. At 0% the lower switch is on for the whole period, at 100% the upper one.
- `out_n:` without `dead_time:` is `Q43015 dead_time_missing`, an interval that no setting meets `Q43017 dead_time_unrepresentable`, with the nearest. That it is long enough for the bridge is a row of the board, `C53703 dead_time_short`.
- To drive one net of the pair in another way is `Q43003 resource_complementary_pair_split`.

**A timer with a pair or with `break:` starts with all its outputs off**, and the pulls of the board hold the safe levels. Three calls speak of all channels of the timer, whichever handle makes them:

| Call | What it does |
|---|---|
| `pwm.enable()` | lets the outputs through and gives `true`. While the fault line is active, or a gate may still be charged, it does nothing and gives `false` |
| `pwm.disable()` | switches all outputs off: of each pair both switches are open. A break does the same |
| `pwm.tripped()` | `true` from the moment at which the fault line was active until an `enable()` that works. Only with `break:` |

- **Off is driven.** The timer holds each gate input at the level that the board calls off, and does not leave it to the pull of the board. The pull is for the time before the start, and for a chip without supply.
- **`enable()` waits for the gates.** It gives `false` until the longest time that a gate of the bridge needs to empty (`gate_fall` of the netlist) and the dead time have passed since the outputs went off. Behind a fault this runs from the first call that could see it. So call it in the next release again, as the example does; the report prints the time, 176ns for the bridge of cuprite 6.3.
- **Both act at once, not at the next `update`.** Behind `enable()` the outputs follow the running period, with the duties that were written before. So write the duties while the outputs are off, too; before the first one they are 0%.
- While the outputs are off the timer runs on: `update` comes, a converter is triggered, and the offsets of a current can be measured.

`break: .outputs_disabled` is the way out that needs no core:

1. When the net that the board binds `as tim1.bkin` is active, the timer switches all its outputs off by itself. Without such a net the report says that no line is watched. For a timer without such an input `break:` is `Q07009`.
2. In a panic (14.6) the outputs go the same way. When the core locks up they do so where the timer takes that as a break (to check); elsewhere the watchdog ends it (13.4).
3. They stay off when the line is quiet again. Nothing but `enable()` switches them on, also behind a sleep that stopped the timer (10b.4). There a program that remembers `on` forgets it with the mode: `static on: bool = false on [mode.run.entry] -> init;`.

A short circuit is still there after `enable()`, so count the tries as 9c.1 does. There `trips` counts bridges that were on and fell, not releases: a gate driver that holds its line low for 4ms uses up no try, and the fourth short circuit ends in the panic.

## 9c.3 Steps

```quartzite
let guide = board.tim3.steps(out: board.guide_step, dir: board.guide_dir, rate: 50Hz..=8kHz);

task move_guide(way: shared u32, guide: Steps) {
    guide.stop_at(way.get());
    guide.rate(1kHz);
    _ = guide.start(.forward);
}
```

| Call | What it does |
|---|---|
| `s.rate(r)` | from the end of the running pulse on the pulses come at the rate `r`, which lies in the range of the claim. It starts nothing. Before the first one the lowest rate of the claim holds |
| `s.stop_at(c)` | names the end: the motor rests when `s.done()` is `c`. A place up to 2,147,483,648 pulses behind counts as reached: no more pulse |
| `s.stop_after(n)` | names the end `n` pulses from here. A pulse that has begun is none of them |
| `s.start()`, `s.start(.back)` | the first pulse comes at once. With `dir:` it takes `.forward` or `.back`. It gives `true` if the motor turns that way now, `false` if it is at its end or still turns the other way |
| `s.start_endless()` | the same without an end, until one is named |
| `s.done()` | the pulses begun since the start of the program, a `u32` that goes round |

- `s.stop_after(200); s.rate(1kHz); _ = s.start();` makes exactly 200 pulses from rest.
- **An end that was reached stays.** Behind it neither `start()` nor `rate(..)` gives another pulse, until `stop_at` or `stop_after` names a new one. Before the first one the motor stands at its end. So no motor runs away because its end came between two lines; one that shall turn without an end says so with `start_endless()`.
- **In motion take `stop_at`.** In `s.stop_after(target - s.done())` a pulse can begin between the two calls, and then there is one too many; `s.stop_at(target)` cannot miss.
- No pulse is cut, left out or made twice. None, and no gap, is shorter than the part file of the motor driver asks, `step_high` and `step_low`; a range that is too fast for it is `Q43016`.
- The direction changes when the last pulse and its gap are over, and the next pulse waits for the `dir_setup` of the driver.

## 9c.4 Encoders

```quartzite
let shaft = board.enc_a.count(dir: board.enc_b, per_rev: 1200, fastest: 6kHz);
```

- `board.enc_a.count(..)` counts both edges of one line in a handler, up or down by the level of the other. `per_rev` is the number of counted edges in a turn, two for each line of the disc; `fastest` is how many come in a second at most.
- On an STM32G474 a timer counts the edges of both lines without a handler: `board.tim3.count(per_rev: 4096)`, four for each line of the disc.
- It counts up when the first line leads, the one in front of `.count` or on channel 1. `reverse: true` turns it round.
- `enc.read()` gives the angle now, a `rot2<u16>`. It always has one, so it needs no `try`, and two calls may give the same. It is 0 at the start, wherever the shaft stands. `per_rev` is at most 65,536.
- `enc.count()`, for the form with a handler, gives all counted edges since the start, an `i32` that goes round: at 6kHz after four days in one direction.
- `enc.lost()`, for the form with a timer, is `true` if since the last call both lines changed in one step: the place is no longer right.

**The form with a handler has a deadline that follows from the disc.** The handler looks at the second line, so it has to come before that line changes. The part file of the encoder states `edge: 25% +/- 12.5%`, which share of a period of a line lies between two neighbouring edges of both lines. A period lasts `2 / fastest`, 333us here. At 12.5% of it the second line may change 41us behind the edge, so this is the deadline of the handler in chapter 12, and two edges of the first line can be 83us apart. With an exact disc it would be 83us. Without the number the row is open.

- Inside this deadline the count is exact, in both directions and at each turn back.
- **Spikes do not add up.** The handler knows the last level that it counted and passes over an equal one. A line that shakes on one edge moves the count by one and back.
- What the handler cannot know: a spike on the second line that is there when it looks; a spike on the first line that ends less than its deadline in front of an edge of the second one, such as in the moment of a start; edges that come faster than `fastest`. Each such spike can leave the count wrong by two. Chapter 12 counts only what `fastest` allows, so a line that shakes faster takes time that no table has: give it a filter.

## 9c.5 What this rests on

- `ref/timers.py` is the reference for 9.4 and this page: what the outputs of a channel do for given writes, calls and a fault line, which pulses a motor gets, what an encoder counts. `ref/timers.txt` has 436 questions. `ref/timers_attack.c` is the block itself, moment by moment, with its holding register, its counters for the dead time, gates that empty slowly and its interrupt flag. Without the wait of `enable()` it finds both gates of a pair charged at once, with it never. Both agree on 120,000 random questions, and each of 39 wrong versions was found.
- 12,000 random shafts that stop, turn back and carry spikes at rest: with each answer inside the deadline no count was wrong, and with answers up to 2.2 times as late most were.
- `enable()` takes the mark of the fault away, sets the switch, looks at the mark again and opens the switch if it stands, with interrupts held from the first step to the last. A search moves the fault line between any two of these steps: when the call has ended the outputs are never on while `tripped()` is `true`. The loop of 9c.1 goes through 177,147 patterns of a line: never more than four closed bridges, and no panic without them.
- In 9c.2 the timer makes the pause and opens the outputs, not the program. The start stores the dead time before any output is let through, so no later order of stores can close both switches.
- To check: RM0440, chapter TIM1/TIM8/TIM20 (that with `OSSI` 1 the outputs hold their off level behind a break and with `MOE` 0, and come back with a dead time; that a store into `MOE` acts at once and is refused while the line is active, with `AOE` 0; the lock-up of the core as a cause), and the flag for a wrong transition in the encoder mode of TIM2 to TIM5.

Not claimed: that a dead time is long enough for the bridge without the row of the board; that a program gives up after some tries, which is its own business; that a motor follows its steps, which only an encoder shows.
