# 7b. Rings and one-shots

Status: current | checked

A *ring* is memory that the copy hardware fills round and round without waiting for the program. A *one-shot* is an output that acts once and cannot be taken back, such as an igniter. This page says when a part of a ring may be read, and when the switches of a one-shot close and open.

## 7b.1 A ring

```quartzite
let adc = board.adc.claim(rate: 10kHz, inputs: [board.ain0]);
adc.data -> samples: ring<u16, 64>;

shared mean: u16 = 0;

task average(part: &[32]u16, mean: shared u16) {
    var sum: u32 = 0;
    for x in part { sum = sum +| x; }
    mean.set((sum /_ 32).to(u16, .sat));
}

samples.part -> run average(samples, mean) budget 200us;
```

The ring has two parts of 32 values. When one is full the hardware goes on in the other, and `average` reads the full one until it comes back, 3.2ms later. More is refused:

```text
Q34511 ring_deadline_too_long: a release of `average` may last 3.2ms, and 3.18ms after its event the hardware writes into its part again
  --> meter.qz:12:44
12 | samples.part -> run average(samples, mean) deadline 3.2ms budget 200us;
   |                                            ^^^^^^^^^^^^^^
   = fix: deadline 3.18ms
```

## 7b.2 The rules of a ring

- `source.data -> samples: ring<T, N>;` makes a ring of `N` values in two equal parts. In 1.0 the converter of an RP2040 fills one (9a.3, 9.7), and a ring takes two channels of the copy hardware, which call each other without a handler.
- `N` is even, else it is `Q25514 range_invalid`. `T` is the type that the source gives, else `Q31301 stream_element_layout_mismatch`, and plain data, `Q43201 dma_buffer_not_plain_bit`. Each part holds every input equally often (9a.3).
- **One task reads it**, the one that `samples.part -> run ..` starts. A second arrow is `Q33301 source_bound_twice`. The name of the ring stands nowhere else, `Q43005 linear_value_used_twice`.
- In the task the ring is the part just filled, the oldest value first: `part: &[32]u16` or `&[]u16`. Another length is `Q20327 arguments_mismatch`. This is the only `&` in the header of a task (7.7): here the ring lends.
- **Each part is given to one release, in order, and stands still while it is open.** For that the deadline is at most `P - L`, else it is `Q34511 ring_deadline_too_long`. `P` is the least time in which a part fills, by the clock of the program. `L` is the longest time until the driver has taken the event of a full part, the `J + R` of its handler in the table of chapter 12. The time of a release runs from there. Without a written deadline it is `P - L`. If `L` is not below `P` the message asks for a longer ring.
- A late release is a panic, whatever the run line says (14.4). The event of the next part finds one that is still open.
- The hardware begins at step 9 of 15.2, not at the claim.
- An error of the copy hardware is a panic of its driver.
- In a mode that stops the task the hardware goes on, and the parts are passed over. No sleep of any mode may stop its source: `Q34421 idle_mode_stops_source`.
- A ring of more than two parts, or one that the program fills and the hardware empties, is `R10213 form_of_later_version`.

*Why `P - L`.* Part `j` is full at the time `F(j)`, and `F(j + 1)` is at least `F(j) + P`. The release starts at `F(j) + e`, with `0 <= e <= L`, and ends by `F(j) + e + D`, which is at most `F(j + 1)`. So no two releases are open and no part is left out.

## 7b.3 A one-shot

```quartzite
event launch;
event landed;
event ready;
event open_now;
shared missed: bool = false;
let drogue = board.pyro_a.claim();

mode pad entry { stops [deploy]; on .launch -> flight; }
mode flight { arms [drogue]; on .landed -> ground; }
mode ground { stops [deploy]; }

task deploy(sq: OneShot[Safe], go: event, missed: shared bool) {
    retained tries: u8 = 0;
    if tries >= 2 { sleep(1s); }
    sq.arm(hold: 11s) catch return;
    defer sq.disarm();
    go.clear();
    await go within 10s catch return;
    tries = tries +| 1;
    sq.fire(for: 50ms) catch { missed.set(true); };
    tries = 0;
}

ready -> run deploy(drogue, open_now, missed) every >= 12s deadline 12s budget 50us;
```

A one-shot has two switches in series, *arm* and *fire*, and current flows when both are closed. `deploy` closes the first, waits for a second signal, and closes the other one for 50ms; `tries` is for a reset (7b.5). A signal that came before the `arm` does not count, so whoever gives it repeats it. Without the line `go.clear();`, or without the `await`:

```text
Q34716 fire_without_await: `sq` is armed in line 15, and no event is awaited that was cleared behind it
  --> flight.qz:19:5
19 |     sq.fire(for: 50ms) catch { missed.set(true); };
   |     ^^^^^^^
```

## 7b.4 Its states and operations

```text
arm    (s: &mut OneShot[Safe -> Armed, on error -> Safe], const hold: duration) -> void!Used
fire   (s: &mut OneShot[Armed -> Safe, on error -> Safe], const for: duration) -> void!Lapsed waits to its end
disarm (s: &mut OneShot[_ -> Safe])
```

Chapter 7 does the rest. A `fire` where the channel may not be armed is `Q43101 handle_op_wrong_typestate`. A body that can be left with an armed channel is `Q43103 typestate_exit_state_mismatch`: in 7b.3 the line `defer` opens it on every way out. **A task, a handler and a `shared` have a channel as `OneShot[Safe]` only**, else it is `Q20001 type_not_allowed_here`: no release begins or ends with an armed one.

- **Both times are counted in ticks, `ceil(d * f_max) + 1` of them, like every wait (4.6).** So each lasts at least as long as it says, on a clock at either end of its band, and at most so many of the longest ticks, the lateness of one and some instructions. At 1kHz +/- 1% `for: 50ms` is 52 ticks, 50ms to 52.6ms.
- **`arm(hold: d)`** closes the arm switch for the *hold time*, in which `fire` may come. The tick that ends it opens the switch.
- **`fire(for: d)`** asks whether the hold time is over. If not it closes the fire switch and waits; the tick that ends the shot opens both. Else it is `error.Lapsed`, and the fire switch does not move. No interrupt divides the two.
- A shot that began in the hold time lasts as long as it says. An `await` with the same limit can end behind it, so `hold:` is the longer one.
- **A channel fires once.** After that `arm` ends in `error.Used` and moves nothing, until the next reset.
- No limit stops a shot. A limit that is shorter than its 52 ticks is `Q34248 limit_too_short` (11.7).
- `for:` is at least the time that the load needs by the board file, and both nets have the safe level at which their switch is open. Else it is `C53816 one_shot_unsafe`.

## 7b.5 Who may fire

- **On every way from an `arm` to a `fire` an event is cleared and then awaited**, else it is `Q34716 fire_without_await`. So no single wrong start or branch and no old signal fires. What does not count: a `sleep`; a condition, for it can be true already, so let another task look at it and signal; an event that this body, or a function that gets it, may have signalled since. When the limit of the `await` has passed a program may still fire.
- A call that takes the channel `Armed`, but for one through `&`, counts as a `fire`. One that gives it back `Armed` counts as an `arm`.
- **It is armed in named modes only.** A context that arms and runs in a mode without `arms` for the channel is `Q34717 one_shot_armed_outside_mode`, and the `entry` mode allows none (10b.3). That holds for a channel by value, behind `&mut` and in the `lock` of a `shared` too. So nothing is armed after a reset before an event has changed the mode, nor in a program without modes.
- **A change of the mode waits for the open releases of the contexts that the next mode stops (10b.3)**, up to 12s and four ticks for `deploy` and `ground`; the report prints it. If `landed` comes while `deploy` waits, its second signal still fires. The change does not wait for a context that goes on, whose channel the next mode names too.
- **A flight program names all charges in `arms` of every flight mode and stops none of their tasks there.** With `coast { stops [fire_b]; arms [drogue]; .. }` and `descent { stops [fire_a]; arms [main]; .. }` the change waits for an open `fire_a`, and a start of `fire_b` meanwhile is forgotten (10b.3): the main charge never fires.
- Both nets belong to the channel alone. One of them as an output is `Q43019 one_shot_as_output`. A second channel with the same arm switch is `Q43001 claimed_twice`: two loads behind one key need two in 1.0.
- `arm` does not ask whether a load is there. The program measures the bridge before it arms (9a) and tells: an open one has fired or is broken. Where the shot saves something it tries anyway: a sense wire can break too.
- Where a person closes the arm switch, a key or a plug, `arm` only gives the leave to fire.

**A reset in flight.** The program begins in the `entry` mode, and no launch comes twice. A program that has to go on keeps its phase in a `retained` value (15.6) and signals the change itself at its start. The channel has forgotten whether it fired, so `deploy` fires again. For a parachute that is right: a second shot harms nobody, one that does not come loses the rocket. But an igniter that burnt to a short pulls the supply down, and each shot is a new reset. `tries` counts the shots that did not come to their end. From the third try in a row on `deploy` waits 1s before it arms, and the other charges get that time. It never leaves a shot out: a count left over from the bench makes one shot 1s late.

**Where a second shot does harm**, as with a valve, the task has `retained fired: bool = false;`, stores `fired = true;` in front of the `fire`, and does not arm when it finds the mark. It means *perhaps fired*: a lapse or a reset leaves it too. The task has to tell when it refuses. A person clears the mark: they look at the load, then take the power off (15.6).

## 7b.6 What is promised

Whenever a tick comes, an event asks for another mode, a limit ends the `await`, or a panic stops everything:

1. The fire switch is closed only by a `fire` that came in the hold time of its `arm`, and only to the tick that ends the shot.
2. An arm switch that the program moves is closed only from an `arm` to the end of its shot, to `disarm`, or to the tick that ends the hold time.
3. No release ends while one of them is closed, and no change finds a channel armed that the next mode does not name. A panic opens the arm switch first and then the other, before the reset (14.6).
4. A channel fires at most once between two resets.

## 7b.7 What this rests on

- The proof of 7b.2 is above. `ref/ring.py` has a machine that writes and one that reads: for every `P` up to 8 units, each `L` and each allowed deadline it read no value of another round, and with one unit more it did.
- `ref/one_shot.py` is the reference for 7b.4: from the calls, the tick with its band, a change of mode and a fault it gives the times of both switches and the end of each call. `ref/one_shot.txt` has 329 programs, some with hours. A clock with two pins that counts ticks agrees on 300,000 random ones, none with a shot or a hold time too short, and sees each of 32 wrong versions.
- `ref/one_shot_walk.c` cuts the three operations, the tick, the change of a mode and the panic path into single stores and looks, and lets a clock that wanders in its band go on between any two. It has one channel, and a next mode that stops the task or names the channel too. 7b.6 holds in each of 5,734,590 states, and with each of 24 wrong pieces of code it does not.
- `ref/one_shot_bodies.py` is the judge of chapter 7, `ref/handles.py`, with the headers of 7b.4 and the rules of 7b.5; `ref/one_shot_bodies.txt` has 353 programs. The second judge of chapter 7, with the same added, accepts the same of 12,000 random programs and sees each of 42 wrong versions.
- No step of the start closes a switch: 8.4 and the pulls of the board.

Not claimed: that the load fires; that the two switches fail apart from each other; that a switch opens while the core stands still, before the watchdog resets it (13.6), where the watchdog is waived, or while a debugger holds it; what a boot loader does to the pins before the start (8.4); that every reset lets go of both pins, on an RP2040 to check; that the second signal is right.
