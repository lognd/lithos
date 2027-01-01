# F.5-F.7 Kernel capability, pessimistic defaults, control and the fidelity ladder

Status: current

## F.5 Kernel capability and the memory model (section 41)

Up: [08 Appendices](../README.md). Prev: [Appendix F](00_appendix_f_design_decisions_and_alternatives.md). Next: [Appendix G](../app_g_worked_examples.md).

Kernel-profile acceptance is v1 (0.5); the reservations of section 41 (parsed, typed, refused) and the MCU memory-model subset (41.5) are v0.

- **Target A (a module inside the C Linux kernel) is specified first, target B (a Quartzite-native kernel) on top of it** (41.0), both in v1. Alternative: one combined gate for both targets.
- **Weak orderings are a counted waiver,** `assume(ordering, because: "..", expires: "..")`, with a CI-run litmus test as evidence, not confined to `trusted` modules. Alternative: refuse them outside `trusted`.
- **Context-class words are `thread deferred nmi entry`** (Linux words), and `inside deferred` fn is not available to firmware before v1. Alternative: neutral words and an earlier gate.
- **One `hold` keyword** with the protocol fixed by the profile (immediate ceiling in firmware, priority-inheriting sleeping mutex in the kernel profile). Alternative: a second keyword `mutex`.
- **Lock classes are per module** with an exported interface; the program's order is the union of the declared `inside` edges. Alternative: one global declaration.
- **`extern` in firmware is the contract form of 41.10a (v0 by decision N14-Q217; first v0.5); the binding generator, status conventions and C callers are the kernel profile's (v1, 41.10)** (decision [33.58](../../05_build_policy_and_semantics/s33_decision_index.md), N14-Q14). Alternative: an early firmware `extern` with status conventions, rejected because the conventions need their own typing rules.
- **Best-effort contexts do not forfeit the guarantees of the analysed ones;** the report counts them.
- **No reserved word; 14 clause words;** `effects(..)` is the one clause for effects on function-pointer types.
- **Waivers use `assume(ordering, ..)` and `assume(bound: n, ..)`.**
- **One code per effect and class** (the `Q340xx` family: `Q34019 effect_waits_in_deferred` to `Q34028 effect_sleeps_in_rcu_read`). Alternative: one code for "effect forbidden in context class".
- **`cas` returns the previous value** (as `cmpxchg`); `.once` stands for the relaxed form; the non-returning `add`, `or` and `and` take no ordering word.
- **`percpu` is a new storage declaration;** `percore T` stays the firmware type and is not sugar for it.
- **One spelling per operation:** `slot.get()` and `replace` are the RCU surface; `subscribe` and `publish` are written directly only on a bare `lockfree` pointer slot; `x.read()` and `x.write(v)` are plain accesses and are refused on a `lockfree` object (`Q29103 mixed_plain_marked_access`).
- **A11 stays in the kernel-profile guarantee line for its spin clause** (41.4), though the rest of A11 is replaced per module. Alternative: move the spin clause to A10.
- **Conservative detection of hand protocols** counts a `lockfree` object touched by a `.once` as a waiver even when it relies on no ordering (41.5). Alternative: a flow-sensitive detection.

## F.6 Pessimistic defaults

The rule (section 0, rule 17): a default may produce false-positive errors only. Each entry is a default the language does not have, with the alternative weighed.

- **No representation defaults** (`R20102 kind_ambiguous_type`, `R20103 angle_untyped`, `R20104 rotation_representation_missing`; 7, 14.3). Alternative: a lexical bin (`Hz` = `Hz<u32>`, angles `wrapping u16` in `rev`, `rot3` as `quat`), shorter and a width the program never chose.
- **Inexact literal stores are errors** (`Q25008 literal_inexact_float_store`, `R25009 fixed_precision_lost`; 2.3). Alternative: round to nearest with `.exact` opt-in; the one place loss was not written.
- **`int.compound_assign` has no std value** (`Q27202 decision_compound_assign_mode_missing`; 3.1). Alternative: std `trap`, a panic site the program never wrote.
- **Decided comparisons are errors** (`Q29901 lint_decided_compare`; 4.2), waived per item. Alternative: report only, which lets B4.2's layout bug compile.
- **A gained, absorbed error member is an error** (`Q29903 error_set_gained_member_absorbed`; 23.1). Alternative: the `lint.error_absorb` report line. Cost: the check reads the previous accepted report as its baseline.
- **Whether an errored release reports alive is written** (`alive: true | false` in the `on .error` action, `Q37208 decision_alive_on_error_missing`, `Q34313 wdt_window_below_errored_gap`; 20.1, 21.4). Alternatives: default no alive report (pessimistic but changes every alive bound silently), or a default alive report.
- **Background must suspend on every path** (`Q34240 background_never_suspends`). Alternative: a starvation report line.
- **Coalescing events are declared** (`event e coalesce`, `Q34241 event_coalescing_undeclared`). Alternative: a report line.
- **The settle gate's behaviour is written** (`during_settle`, `Q37214 decision_during_settle_missing`, `Q34244 settle_drop_on_sustained_source`; 12.3). Alternative: the compiler choosing drop or defer by source class and rewriting `arm_at`.
- **`continue` outside a loop is refused** (`Q34242 continue_outside_loop`). Alternative: silent replacement by `return`.
- **Every pin is in the netlist** (`Q03529 elec_output_on_undeclared_pin`), **parasitics on critical nets** (cuprite `C50901 missing_parasitic`, 16.3), **thresholds in the Vil..Vih band** (`Q03528 elec_digital_read_in_threshold_band`), **`Q03505 elec_internal_pull_redundant` unconditional**. Alternatives: "pin to nothing", skipped checks with a report line, an unchecked case listed among the limits of 31, "silent unless budgeted".
- **The part's operating mode is the program's** (`mode .imu`, `Q27209 decision_part_mode_missing`, `Q27212 part_mode_not_legal`). Alternative: a profile `default`.
- **Searches state an objective** (`Q07214 decision_search_objective_missing`; 29). Alternative: an unstated, version-dependent choice among legal solutions. The chosen result is pinned as an artifact (27.6).
- **Std opinion numbers removed**: `adc.alias_margin`, `rot3.err_bound`, `anytime.diverges_after`, `input.level_retries`, `input.remask_bus_retries` (`Q07215 decision_adc_alias_margin_missing`, `Q27203 decision_rot3_err_bound_missing`, `Q27205 decision_anytime_diverges_after_missing`, `Q37212 decision_level_retries_missing`, `Q37213 decision_remask_bus_retries_missing`); `time.tick_tolerance` std 0%. Alternative: std values (40 dB, 8 ulp, 3, 4, 24, 1%).
- **Deadlines have no default** (`Q37209 decision_task_deadline_missing`), with `task.deadline: period` as a program-named policy value. Alternative: default to the period, the loosest legal deadline. `on .fault` keeps inheriting the `runtime` block's `panic:` (a program-written fact, so derived, not defaulted).
- **`count(c)` counters declare `sat`** (`Q34710 on_error_count_store_mode_missing`). Alternative: an unspecified mode read as `sat` (F.1).
- **A v0 restart rests on the ownership proof** (23.3; the MPU fence and `Q34711 restart_without_isolation` are v0.5). Alternative: a counted waiver on every v0 restart (decision N14-Q81).
- **Bus parameters and queue sizes are written** (`Q07206 decision_uart_frame_missing`-`Q07211 decision_tx_queue_missing`). Alternative: 8N1, the part's max SCK, the profile's queue size.
- **Debounce rounding, oversample path, ready path, DMA coherence, store strategy, EEPROM budget, cross-core spin bound, `spurious_ok` acceptance** are written (`Q27206 decision_debounce_rounding_missing`, `Q27207 decision_oversample_path_missing`, `Q27208 decision_sensor_ready_path_missing`, `Q47201 decision_dma_coherence_missing`, `Q27210 decision_store_strategy_missing`, `Q37215 decision_eeprom_writes_budget_missing`, `Q37216 decision_cross_core_spin_bound_missing`, 20.2). Alternative in each: the compiler or the profile picking.
- **A wait cycle broken only by timeouts is refused** (`Q34243 wait_cycle_timeouts_only`). Alternative: a report line.
- **`hyst` on a bounded value states `trip_within`** (`Q27211 decision_hyst_trip_tolerance_missing`, `Q25611 hyst_trip_outside_tolerance`; decision [33.69](../../05_build_policy_and_semantics/s33_decision_index.md)). Alternative: print the dead zone only.
- **`assume` is checked in every variant** (23.2). Alternative: per-variant checking, which removed a check.
- **A relaxed std policy entry is a counted waiver** (`Q17203 policy_relaxation_unwaived`; 27.5). Alternative: a `policy relaxed:` line beside the waivers but outside the count.
- **`timing.overrun` and `lint.decided_compare` deleted** (`Q10321 spelling_deleted_policy_entry`; 27.5). Alternative: keep `timing.overrun: report`, a measured budget exceeded with a log line only.
- **`time.tick_tolerance` std is 0%** (27.5). Alternative: 1%, a deadline silently rounded by up to 1%.
- **No lexical defaults** (27.5). Alternative: `Hz<u32>`, `quat`, binary angles by spelling.
- **Single-core ordering lowering is a profile fact; fence-table rows need litmus evidence** (`Q29107 ordering_single_core_lowering_missing`, `Q29106 ordering_table_row_unverified`; 41.5). Alternative: the compiler barrier and the kernel fence tables as defaults, every row unchecked.
- **Every producer result is an artifact; the compiler runs only checkers** (27.6). Alternative: inline solvers. A search with a total tie-break stays a const evaluation and is pinned by the baseline (`Q00811 search_not_total_unpinned`), so not every search needs an artifact.
- **Locking is optional, its absence is stated** (`baseline: none`, the board carry hash printed; 27.6). Alternative: require a seal and an accepted report on every build, which refuses every first build.
- **Test results are graded artifacts with a three-valued verdict and no pass-on-retry** (28.1, 28.2). Alternative: boolean pass/fail and retries.
- **Kept as definitions, not defaults**: `ema`'s backward Euler (10.2), the preload of `duty(..)` (13.1). Alternative: a written discretization or preload word on each use.
- **Every filter word is written** (`realization`, `rounding` in fixed point, `sat`, `output`, `sections`; `Q26401 filter_realization_missing`-`Q26405 filter_output_timing_missing`; 34.3). Alternative: std `filter.realization` and `filter.rounding` and implied `sat`, right in the usual case and chosen by nobody; the pairing computed inline.
- **Discretization arguments are written** (`prewarp: f | none`, `dc_correct: yes | no`; `Q26406 lti_tustin_prewarp_missing`, `Q26407 lti_matched_dc_correct_missing`; 34.2). Alternative: Tustin without prewarp and an automatic DC correction on `.matched`.
- **Margins are written at the assert and loops include the board** (`Q26408 control_margin_bound_missing`, `Q26409 control_loop_without_net`; 34.5). Alternative: std `control.phase_margin`/`gain_margin` and an off-by-default `loop_must_include_net`.
- **Sample-rate heuristics are report-only non-claims** (34.2). Alternative: let a policy turn them into errors, which makes an opinion a gate.
- **Solvers are producers** (`derived`, `Q26411 lti_roots_inline`, `Q26412 control_producer_inline`; 34.0, 34.1, 34.4). Alternative: `lqr`, `invariant_set` and `.poles()` as const fns whose float output could differ by host.
- **`dft` requires `ts:` and `window:`** (`Q26410 dft_sample_interval_missing`, `Q26414 dft_window_missing`; 34.7). Alternative: bins in index units and an implicit rectangular window.
- **Scenarios state a seed, a noise model and bounded expectations** (`R26612 seed_missing`, `R26613 noise_model_missing`, `R26615 expect_unbounded`; 36.8). Alternative: a clock seed, ideal signals, unbounded `eventually`.
- **One interval spelling, the range** `a..=b` (or `x +/- r`) (`R10317 bracket_as_interval`; 11, 36.5; CANON K15). Alternative: the bracket form `[a, b]` lithos-wide, rejected because it would rewrite every quartzite tolerance and CANON K15 fixes the range spellings for every product.
- **`std.pwm3`'s `max:` defaults to `100%`**, no clamp (5). A duty the board cannot settle then refutes `C53701 settle_window`, so the default can only fail a build. Alternative: a std clamp such as 95%, a number no board chose.
- **A heartbeat's `every d_hb` defaults to the kick period `d`** (21.4). The heartbeat proof `2 * d_hb + hb_jitter <= t_hb_max` only gets harder as `d_hb` grows, so the default can only fail a build. Alternative: a std heartbeat period, a number no board chose.

## F.7 Control, power stage and the fidelity ladder

- **PWM and ADC are configured by claims** (`board.<tim>.claim(..)`, `<tim>.ch(n).pwm(..)`, `board.<adc>.claim(..)`; 5). The compiler owns prescaler, reload, compare resolution, the dead-time grid and the break mode, which are the facts the carrier, dead-time and panic-path rows read (CANON K2, K6b, K37). Alternative: configuration by register writes interpreted through the part-facet register map; rejected because inferring alignment, dead time and break mode from arbitrary register writes is a decompiler that fails on a write in a loop or from a table and gives refusals nobody can explain.
- **`std.pwm3(.., max: m)` is both the duty clamp and the `duty_max` the commit owner proves** against the board's `duty_max_allowed` (5; CANON K2). Alternative: a separate `duty_max` constant, which can disagree with the clamp actually applied.
- **Writing one channel of a `std.pwm3` bundle on its own is `Q33601 commit_group_split`** (5). Alternative: permit it, which leaves the bundle's atomicity unenforceable.
- **A register write through a claimed timer is a second claim, `Q43001 claimed_twice`** (5, 19.1). Alternative: permit side writes, which would falsify the claim's facts that the carrier, dead-time and break rows read.
- **A state has one initial value, its `= expr`, and `init` in a reaction names it** (10.2, N14-Q189). Alternative: an initializer and a separate lifecycle `init`, two initial values that can disagree; the earlier `lifecycle { }` block avoided that by forbidding one of them, and the reaction form needs no such rule.
- **`carry_over` of controller state across a mode change is a counted waiver** (10.2, 27.4). Alternative: carry over silently unless a reaction lists the event, the default that produced the stale-integrator bugs of card `Q26501 state_lifecycle_incomplete`.
- **Anti-windup kinds are `clamp` and `back_calc(kb)`; `conditional` is reserved** (`Q26503 aw_kind_reserved`; 34.5; CANON K28). `clamp` bounds the integrator to `limits`, not the output, and the text says so because public stacks differ on which one a clamp means. Alternative: admit `conditional` integration now, for which no certificate is defined.
- **`ts` of `std.control.pid` is the run-line period, never a measured `dt`** (34.5). Alternative: a measured `dt`, which brings back the clamp patches of hand-rolled loops for jitter and the first call.
- **`on .storm` is a clause of the `source` declaration** (13, 20.2). Alternative: a storm handler declared apart from its source, whose absence the source declaration would not show.
- **A calibration relaxation expires only `on mode_exit`** (`Q17204 cal_relaxation_unexpired`; 25). Alternative: a dated expiry, which lets the relaxation outlive the calibration mode.
- **An age across a reset is refused at `.rebase(..)` of a retained `Instant`** (`Q44802 age_across_reset`; 13, 25). Alternative: an age relative to a boot count, which gives the compiler no site to refuse: `now()` is the only time source and mixing epochs is already `R25216 epoch_mismatch`.
- **No code for the order of re-arming a tripped bridge** (17, 23.5). An early or missing `regs.enable := .enabled` leaves the outputs off, the safe direction. Alternative: a code for a re-arm before the supervision is live, which refuses a harmless program.
- **The heartbeat toggles unconditionally while the supervision is live** (21.4; CANON K37): live from the first kick until a kick instant at which the kick predicate fails, or a panic response or lockup. Alternative: toggle only when the kick predicate holds at each `d_hb` instant; rejected because one late sample produces a `3 * d_hb` beat gap in a healthy system, so the heartbeat bound would be refuted or written with an unexplained factor. A watched task that fails between kick instants is caught by the IWDG window, not by the beat.
- **The derived heartbeat step is named `watchdog.heartbeat`**, a path under the `watchdog` line, so it cannot collide with a user context (21.4). Alternative: a short reserved name, which collides with a user context of the same name.
- **The release relation lists A1a-A7 as named terms of `unmodelled rel_eps`, each with a band and one retire level** (39). Alternative: a fixed guarantee line with no bands, which cannot show which premises a test has closed.
- **A5 (worst-case time) retires at `twin` on every core in v0, and at `proof` from v0.5 on Cortex-M0+, M3 and M4 only** (39). Alternative: static timing on every core, which an analysis of the emitted program cannot make sound on a cached or out-of-order core; M7 and cached cores stay at `twin`.
- **A6 on a recurrent observable has no fallback band** (28): the term is unbounded (`unproved: envelope(a6)`) unless the author writes a band with an error-analysis source, closed only by a `twin` run in back-to-back compare mode. Alternative: an ulp band on recurrent state, which is unsound because the error accumulates across steps.
- **Replay stands in for a bench test only open-loop, and each stand-in is a `retire` waiver** (28). Alternative: closed-loop replay, in which the recorded plant does not respond to the new image.
- **Program mutation suites are in v0** (28; decision Q675). Alternative: mutation as a later evidence tier; rejected because a weakened limit that no test kills is the failure the safety claims exist to catch.
- **A required check that ran zero times fails the build** (`Q18209 check_not_run`; 28). Alternative: trust the configuration that requested the check, which lets a skipped b2b run or an unarmed trap pass silently.
