# 23.5 Panic path to the power stage (CANON K37)

Status: current

Since 1.0: [14. Errors, cleanups and panics](../../1.0/14_errors_and_panics.md) goes before this text.

Cuprite's CU-B2 obligation has two rows (CANON K37): row 1 `require hard_fault: off(<bridge>, ..) within t_bridge_off_max` over every bridge, and row 2 `require heartbeat: beats(board.<net>, interval: <= t, hold_off: >= t)` when row 2 is due (the row forms are cuprite 7.3a) (CANON K37). This section states the quartzite side of both; the rows, their bounds and the cases are CANON K37 and are not restated here.

**Row 1, PWM on an MCU timer.** When a bridge's PWM is an MCU timer, quartzite is the K6a commit owner and the prover of row 1: it returns `Proof@1 panic_path` whose `proves` is row 1's `expr_hash`.

- The generated panic prologue's first action is the software break of every timer claimed with `break:` (the break-generation register write; generated, never hand-written; the PWM timer claim and its `break:` argument are in [section 5](../../01_core_language/s05_logic_levels_polarity_pins_and_ports.md)). It is the first action for every panic response (`runtime { panic: halt | reset_system | reset_after(blackbox) }`, a fault in a handler, an escalation to `panic`, kind 3 of 23.2), so every architecture exception no context survives reaches it. A fault the system survives (a restartable or `mask_source` context, 23.3) makes no break write, so a restart leaves the power stage running, as B23.2 requires; a context holding a channel handle that drives a bridge the row covers (s05 rule 4) refutes row 1 where its run line or arrow, or the program's `safe` mode, lets it stop or pause with that timer unbroken (CANON K37 (d); `C53807 panic_path_slow`).
- Bound, case (a), panic response: facet `exception.entry.hi` + the prologue's cycles to its last break write x core period.hi + max over the timers of every bridge the row covers of `break.latency.hi` (CANON K37). The prologue up to its last break write is straight-line code that writes no stack (no push, no spill: the break writes need only registers), so that cycle count is read from the emitted code and the writes do not depend on the stack that may have overflowed.
- The break path is admitted only when the claim writes `break: .outputs_disabled` (outputs high-Z, the facet reset state); a claim with `break: .idle_levels` is legal but not admitted, and its cases take case (c).
- Case (b), lockup: facet `lockup_to_break.latency.hi`, admitted when the part routes LOCKUP to the break input and the program enables that route.
- Case (c), every case not admitted: the IWDG fallback `T_hw.hi + reset.t_pin_release.hi` (facet fact `iwdg.independent`).
- That the bridge is off at pin reset state is cuprite's `firmware_absent` safe-load rule; quartzite does not read it.
- A row-1 inequality that fails is `C53807 panic_path_slow` (cuprite-owned, CANON K37; emitted here as the K6a commit owner, only in this configuration).
- A static fault line asserted in the prologue is permitted and enters no proof.

**Row 2, the heartbeat (PWM in RTL).** When row 2 is due (CANON K37), the `watchdog` line proves it and returns `Proof@1 heartbeat_ceases`, whose `proves` is row 2's `expr_hash`. The `heartbeat` clause, the live definition, `watchdog.heartbeat`, `hb_jitter`, the beat definition, the proof, `C53809 heartbeat_contract_unmet` and `Q33106 heartbeat_outside_watchdog` are stated once, in [21.4 Heartbeat](../s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md). The prologue order is fixed: the timer break writes of row 1, then the heartbeat pin parked at its pulled level, then the `Pin[Output]` safe states of 23.3 (no wait, and no PWM write; cuprite `C53721 sleep_with_inputs_high` states what it counts), then the black box.

**Missing proof.** A CU-B2 row with no `proved` or `refuted(..)` proof from its prover is the kernel's `C53808 panic_path_unproved` (kernel ledger join, CANON K3).

**Re-arm after a reset or a trip (PWM in RTL).** The bridge starts tripped after every reset and returns to tripped after a missed beat: the `enable` field of the bridge's galena `regmap` has the reset value `.disabled` and is `reset_on` the watchdog's trip (galena regmap and `std.heartbeat_watchdog`). The program reads both facts from the `regmap` carry it `use`s (CANON K8), never from a firmware constant, and re-arms by an explicit write `regs.enable := .enabled` once its supervision is live. A write before the first beat is harmless (the trip clears only on an `.enabled` write while the fabric counter is below `t_wd`, so the outputs stay off), and a program that never re-arms leaves the bridge off, which is the safe direction; quartzite emits no diagnostic for re-arm order.

Conformance cases: `C53807 panic_path_slow`, `C53809 heartbeat_contract_unmet`, `Q33106 heartbeat_outside_watchdog` and `C53808 panic_path_unproved` are in [cards/CARDS.md](../../cards/CARDS.md).

**Stack-guard site in v0 (decision N14-Q172).** Exception entry on an overflowed stack can lock up before the prologue runs, so the K37 proof never routes the stack-guard site through case (a); it uses case (c) in v0 and case (b) or (c) from v0.5, when the LOCKUP-to-break facet fact ships; neither needs a stack (decision N14-L727). A dedicated fault stack, a reserve below the guard and the LOCKUP-to-break facet fact are v0.5.
