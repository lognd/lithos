# 20.5 Cards (continued)

Status: current

**B20.11 -- the dog fed by failures.** *(no mined commit; rule from 20.1; the shape of hubris@4cb9edd (B20.7) with `count` in place of `restart`.)*

C:
```c
for (;;) { if (read_sensor(&v) == 0) use(v); else errs++; wdt_kick(); vTaskDelay(100); }   // kicks whether or not anything worked
```
Quartzite, naive: `run monitor(..) every 1s deadline 1s budget 3ms on .error -> count(errs, consecutive: 5, then: panic);` with `monitor` named by a `watch` of the `watchdog` line -- `Q37208 decision_alive_on_error_missing: monitor is a watched task and can fail with Timeout; write alive: true or alive: false in the on .error action (stage 3)`.

Quartzite, correct:
```quartzite
run monitor(batt, batt_mv, board.buzzer) every 1s deadline 1s budget 3ms on .error -> count(errs, consecutive: 5, then: panic, alive: false);      // the alive bound covers (5 + 1) * 1s + J + R, checked (21.4)
```
C, correct: kick only on a successful iteration, with a separate failure counter that escalates.

Why: if an errored release counted as alive by default, a task that did nothing but fail would keep the watchdog quiet until its limit; whether a failure is "alive" is the program's statement about its own health, and both answers are one written word.

**B20.12 -- the background loop that never yields.** *(no mined commit; rule from 20.1.)*

C:
```c
void loop() { filter_step(); }               // cooperative scheduler: the console task never runs
```
Quartzite, naive: `task filt(..) { loop { filter_step(); } }` with `run filt(..) background;` beside `run console(..) background;` -- `Q34240 background_never_suspends: background filt never suspends on the path through line 1: other background tasks starve; add a suspension on every path, or write background assumed(because: .., expires: ..) (stage 3)`.

Quartzite, correct:
```quartzite
task filt() { loop { filter_step(); sleep(1ms); } }   // or: await samples_ready within 10ms
```
C, correct: `yield()` or a delay in every cooperative loop, by convention.

Why: background has no progress bound (39), so a loop that never suspends silently removes every other background task; a report line would be a warning in all but name. One suspension per path is the fix; a sole background task, where nothing starves, writes the waiver.

**B20.13 -- the deadline that was the period by default.** *(no mined commit; rule from 20.1.)*

C: a 100 ms task whose output a control loop needs within 20 ms; the RTOS checks nothing, and the analysis in the design doc assumed the deadline equals the period.

Quartzite, naive: `run thermo(..) every 100ms budget 400us;` with no `task.deadline` in the policy -- `Q37209 decision_task_deadline_missing: thermo has no deadline and policy.task.deadline is unset; write deadline d, or name task.deadline: period in the policy (stage 3)`.

Quartzite, correct:
```quartzite
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: check }   // or, per task:
run thermo(imu, temp_c) every 100ms deadline 20ms budget 400us;
```
C, correct: the deadline in a comment and a hand RTA.

Why: deadline = period is the loosest legal deadline, so a default there accepts the most programs, the optimistic side; priority is derived from deadlines (rule 18), so it is a decision. Naming `task.deadline: period` once keeps the common case one line long and counted.

**B20.14 -- the interrupt the profile forgave.** *(no mined commit; rule from 20.2.)*

C: `void EXTI9_5_IRQHandler(void) { EXTI->PR = 0x3E0; }   // "spurious": clears every line, including the one that was not`

Quartzite, naive: a vector the profile marks `spurious_ok` and the program never names -- the generated `panic(.unexpected_interrupt(..))` stays, and the report lists `board.exti9: spurious_ok in profile, not accepted by program`.

Quartzite, correct:
```quartzite
spurious_ok board.exti9;      // this program accepts that EXTI9 can fire without cause
```
C, correct: the same handler, written after reading the errata.

Why: a profile fact says the hardware can do it; whether this program may ignore it is the program's decision, one counted line.

**B20.15 -- the counter whose mode was inferred.** *(no mined commit; rule from 20.1.)*

C: `uint16_t errs;   // incremented with saturation in one place, with ++ in another`

Quartzite, naive: `shared errs: u16 = 0;` with `on .error -> count(errs)` -- `Q34710 on_error_count_store_mode_missing: errs has no store mode; on .error -> count(errs) saturates; declare it sat (stage 3)`.

Quartzite, correct:
```quartzite
shared errs: u16 sat = 0;
```
C, correct: one increment macro used everywhere.

Why: reading a missing mode as `sat` for every writer would be an inference about every other site from one; the one word makes every writer agree by declaration.

---

