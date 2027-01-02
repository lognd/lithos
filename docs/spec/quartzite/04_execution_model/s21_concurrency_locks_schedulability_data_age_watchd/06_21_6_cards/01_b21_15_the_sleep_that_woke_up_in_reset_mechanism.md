# 21.6 Cards (continued)

Status: current

**B21.15 -- the sleep that woke up in reset.** *(mechanism card. That a wake from Standby is a reset is a datasheet fact per part, read from the profile's sleep table: [B] ST RM0090 (STM32F405/407 reference manual), Table 30 "Standby mode entry and exit", wakeup latency "Reset phase", and "All registers are reset after wakeup from Standby except for PWR_CR".)*

C: `HAL_PWR_EnterSTANDBYMode(); after_wake();   // never runs: wake from standby is a reset`

Quartzite: `sleep_until(board.rtc.alarm, mode: standby);` promised to return into the task.

Quartzite: `Q33403 sleep_until_resetting_mode: standby exits through reset; write shutdown(mode: standby, wake: board.rtc.alarm) and handle entry: via(standby_wake) (stage 3)`, beside `Q34604 timing_atomic_body_unbounded` for the `cond` (21.1); correct: `shutdown(mode: standby, wake: board.rtc.alarm);` as the task's last statement, with the next start entering `via(standby_wake)`.

Why: a sleep that resumes needs a spelling distinct from one that does not; the fourth most common firmware shape, the low-power node, needs both.

**B21.16 -- the queue with no pop.** *(mechanism card: a queue that is pushed into and never read.)*

Naive: `ring<T, N>` as both the DMA half-buffer (`take_half`, `Overrun`) and a software FIFO (`push`, `push_overwrite`), with no consumer.

Correct:
```quartzite
shared rx_q: queue<u8, 64> = .empty;
task console(q: shared queue<u8, 64>) { loop { await not q.is_empty(); let b = q.pop() orelse continue; echo(b); } }
```
With one pusher that uses only `push` and one popper the queue lowers lock-free and the report says `rx_q: SPSC, lock-free`; a pusher that calls `push_overwrite` (section 1's) gets a lock (21.1).

Why: lent to hardware and owned under a lock are two ownership stories (30.2), so they are two types; the common firmware structure has an API.

**B21.17 -- the event that ate the second signal.** *(no mined evidence. Keywords: binary semaphore lost give, event flag overwritten, missed notification.)*

C:
```c
volatile bool tick_flag;                    // ISR at 1 kHz sets it; a 100 Hz task clears it; 9 of 10 ticks vanish
```
Quartzite, naive: `event tick_ev;` signalled from a 1 kHz handler, awaited by a 100 Hz task -- `Q34241 event_coalescing_undeclared: tick_ev: 1kHz signals, 100Hz waiter; signals coalesce; use a queue<T, N> or declare event tick_ev coalesce; (stage 3)`.

Quartzite, correct:
```quartzite
event tick_ev coalesce;                      // "the latest tick is all I need", said once
// or, when every signal is work: shared ticks: queue<Instant, 16> = .empty;
```
C, correct: a counting semaphore or a ring buffer, chosen by review.

Why: a one-bit latch loses signals by construction; whether that is a "latest only" design or a lost-work bug is not visible to the compiler, so the declaration says which, and the undeclared case fails instead of printing a line.

**B21.18 -- the cycle that only timed out.** *(no mined evidence.)*

C: two tasks each wait 10 ms for the other's flag, time out, retry; both run forever and neither ever succeeds.

Quartzite, naive: `a: (await gb within 10ms) catch continue; ga.signal();` and the mirror in `b` -- `Q34243 wait_cycle_timeouts_only: wait cycle broken only by timeouts: a -> gb -> b -> ga -> a; its members may never succeed; signal one member in init, or write assumed(because: .., expires: ..) on one wait (stage 3)`.

Quartzite, correct:
```quartzite
init { ga.signal(); }          // one token: a token ring (21.1), live by C1
```
C, correct: a seeded semaphore, by inspection.

Why: every wait in the cycle is bounded, so nothing blocks, and nothing progresses either; a report line was all the program got. One token, or a waiver saying why progress does not matter.

**B21.19 -- the `continue` that became `return`.** *(no mined evidence.)*

C: `if (read(&v) < 0) continue;   // in a task body with no loop: does not compile in C; in a macro-expanded loop it silently skips the rest`

Quartzite, naive: `let v = imu.gyro.read() catch continue;` at the top of a periodic body -- `Q34242 continue_outside_loop: continue outside a loop in thermo: write catch return to give up this release (stage 3)`.

Quartzite, correct: `let v = imu.gyro.read() catch return;`

Why: a compiler that silently substituted `return` would run a program the author did not write. A machine-applicable fix-it costs the same keystrokes once.

**B21.20 -- the spin the analysis left out.** *(no mined evidence.)*

C: a cross-core spinlock held by core 1 for 40 us while core 0's 50 us handler spins; the RTA per core says 12 us.

Quartzite, naive: `lock (shared_cfg) { .. }` on a `cores: 2` profile -- `Q37216 decision_cross_core_spin_bound_missing: lock (shared_cfg) is cross-core and states no spin bound; write spin <= d (stage 3)`.

Quartzite, correct:
```quartzite
lock (shared_cfg) spin <= 40us { }     // charged in this context's budget; still under A11
```
C, correct: a measured worst-case hold time, written in a review note.

Why: the spin is outside the RTA (A11); writing its bound puts the assumption at the lock where a reviewer sees it and makes the budget pay for it.

Conformance cases and bug-class cards for the codes this section emits (`Q34712 edge_spacing_missing`, `Q34245 loop_bound_hit_unhandled`, `Q33106 heartbeat_outside_watchdog`, `Q33107 alive_before_validation`, `C53807 panic_path_slow`, `C53809 heartbeat_contract_unmet`, and the rest of the quartzite code table) are in [cards/CARDS.md](../../../cards/CARDS.md).

