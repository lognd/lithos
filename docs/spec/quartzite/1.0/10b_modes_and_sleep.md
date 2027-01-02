# 10b. Modes and sleep

Status: draft | not checked. An audit found faults that are being repaired: do not build from this page yet.

A program that behaves in one way on the ground and in another in flight has *modes*. This page says what a mode changes, when the change happens, and how a program sleeps without losing what it waits for.

## 10b.1 What you write and what you read

```quartzite
event launch;
event landed;

mode pad entry { on .launch -> flight; }
mode flight { stops [report]; arms [drogue]; on .landed -> ground; }
mode ground { stops [control]; idle: sleep(stop1); }
```

The program begins in `pad`. After `launch.signal();` it goes to `flight`: `report` does not run there, and the drogue may be armed. **Everything that a mode does not name goes on running, and a release that is under way ends first.** The commonest mistake is a mode in which nothing is left to show that the program lives:

```text
Q37223 mode_without_watched_task: in `ground` no task runs that the watchdog watches
  --> flight.qz:6:1
6 | mode ground { stops [control]; idle: sleep(stop1); }
  | ^^^^
  = note: `watch` names `control` only; let one more task run here and watch it
```

## 10b.2 Modes

- One mode has the word `entry`, and the program begins in it. None or two are `Q34425 mode_entry_count`. A program without a mode has one, in which everything runs.
- `stops [report, on_btn]` names tasks and handlers that do not start while the mode is active. A task of the background runs in every mode: `Q34435 background_cannot_stop`.
- `on .launch -> flight;` names an event of the program and the next mode. The modes are the one that waits for such an event: a task that awaits it too is `Q34215 event_used_twice`.
- An event that the active mode does not name is dropped. If two that it names are there, the one that stands first in the mode counts, and the other one waits. Events that come while a change waits for a release wait too. The next mode decides about all of them.

## 10b.3 The change

- **The tick changes the mode, and only when no release is open that the next mode stops.** From the first tick after the event on these contexts begin no new release. So the change comes at most four ticks later than the longest of their deadlines, and none of them is cut off in the middle.
- A task that counts its errors may be late, and its open release holds the change up. If a mode stops it, its run line has `consecutive: n`, else it is `Q34708 consecutive_missing` (14.3): the change could wait for ever, and nobody would know.
- **A context that a mode starts again keeps its beat.** A task with a period is due at the next moment at which it would have been due without the stop. The line of an edge is opened when its spacing allows it (10.5). An edge or a signal that came while the context was stopped is forgotten, and so is a start that was kept for it. For the watchdog the change is a sign of life (13.3).
- A stopped task writes nothing any more. Its pins keep their levels and its timers their duty. So the release that signals the event writes the values that shall stand meanwhile.
- **A variable that begins anew with a mode is filled by the context that has it.** With `static n: u16 = 0 on [mode.flight.entry] -> init;` the first release that begins after the change to `flight` sets `n` to 0 before its first statement. A release that is open across the change keeps what it has, so nobody writes into memory that it uses or has lent. A task of the background does not begin anew when a mode does: there it is `Q34439 mode_entry_in_background`.
- A condition that cannot wait for a tick is no matter for a mode: the break input of a timer opens a bridge at once (chapter 9), a panic stops everything.
- All modes share one table of response times (chapter 12), because releases of both can be open around a change. What runs is always a part of what the table counts, so no change makes a release late.
- `arms [drogue]` names the one-shot outputs that may be armed in this mode. A context that arms one and runs in a mode without that line is `Q34717 one_shot_armed_outside_mode`, and the `entry` mode names none. **So no change finds a channel armed that the next mode does not name:** that mode stops each context that arms it, the change waits for the open release of such a context, and no release ends with an armed channel (7b.6).
- A change waits for the open release of a context that the next mode stops, an armed one too, and an event that comes meanwhile for a task stopped in the active mode is not kept. Flight programs therefore stop no such task (7b.5). The report prints how long each change can wait.

## 10b.4 Sleep

- When nothing has to run the processor waits as `idle` says. `idle: wfi` stops the core until the next interrupt, and all blocks go on. `idle: sleep(stop1)` names a sleep of the part file, which says what still runs in it, what wakes the core and how long that takes. An unknown one is `Q20318 fact_unknown`, one without a time to wake `Q07117 fact_wake_latency_missing`.
- A mode may have an `idle:` of its own; elsewhere the one of `runtime` holds.
- **What a mode needs runs in its sleep**: the timer of the tick with its clock, the watchdog, the source of each context that runs in it, and each block that such a context uses and that works by itself: the timer of an output or of an encoder, a converter that is `continuous`. Else it is `Q34421 idle_mode_stops_source`, and the message names what would stand still. `idle: sleep(stop1)` with the tick on `tim6` is refused; with the tick on `lptim1`, which runs in that sleep, it is accepted.
- If the mode stops the context that drives an output, and its sleep the timer, the output goes to its safe level before the first sleep and comes back with the context. Only a timer with a pair or a `break:` stays off until the program calls `enable()` (9c.2). A program that remembers that its bridge is on forgets it with the mode: `static on: bool = false on [mode.run.entry] -> init;`. A timer that stands still with its output high would keep a heater on.
- The clock is back before the first line of a handler runs (15.9). The time that the wake-up takes counts in the table of chapter 12 like a section of the background that nobody can interrupt: whoever wakes the core has to wait for it.
- An interrupt that comes between the look for work and the sleep is not slept over: the look, the decision and the sleep are one step.

## 10b.5 What this rests on

- The change waits for open releases, because a transfer or a lock that is cut off leaves a block or an object that nobody can use. It is made in the tick, because then two events cannot change the mode at the same time.
- The four ticks: the tick sees the event after at most two, one to the next tick and one by which its handler can be late. A release that the next mode stops has begun by then, so it ends at most one deadline later. The tick sees the end after at most two more.
- Why a context keeps its beat: let `a` take 3.5ms every 10ms and `b`, below it, 6ms every 11ms. The table of chapter 12 says that both are in time. If `a` were due at once after a change, two events that follow each other could give it two releases 5ms apart, and `b` would be late.
- `ref/modes.py` is the reference for 10b.2 and 10b.3: for a program with modes it gives the tick of each change and the moments at which releases begin. `ref/modes.txt` has 350 programs. A processor with nested interrupts and a runtime of bits and counters (`ref/modes_run.c`) gives the same for 40,000 random ones, also for the releases that fill a variable. Then the tick came late in each of them: no stopped context had a release, none came closer to the last one than its period, no change was later than promised, and the watchdog found no healthy task. Where the table says that all is in time nothing was late. Each of 35 wrong versions and 15 wrong runtimes shows.

Not claimed: how long an event waits when the releases that the next mode stops are late themselves; what parts on a bus do in a sleep; the current that a sleep takes.
