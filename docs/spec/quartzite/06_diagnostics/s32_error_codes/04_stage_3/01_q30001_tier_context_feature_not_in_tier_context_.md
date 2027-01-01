# 32. Error codes -- stage 3 rows

Status: current

**Stage 3.** Layer: stage 3, the context graph (contexts, ports, modes, timing, routing and DMA ownership, clocks, locks, supervision, response-time analysis). Columns and card letters: [00_intro_and_rules.md](../00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q30001 tier_context_feature_not_in_tier` | context or timing feature outside tier | error | 3 context graph | 0.5 | row |
| `Q31101 periph_start_owned_by_route` | peripheral start owned by a route | error | 3 context graph | 22.2 | row |
| `Q31102 data_reg_owned_by_stream` | data register owned by a stream | error | 3 context graph | 22.2 | row |
| `Q31103 event_mux_owned_by_allocation` | event mux owned by route allocation | error | 3 context graph | 22.2 | row |
| `Q31104 clock_gate_owned_by_clock_manager` | clock gate owned by the clock manager | error | 3 context graph | 19.1 | row |
| `Q31105 routed_channel_read_without_stream` | read() on a routed channel with no stream | error | 3 context graph | 12.1 | row |
| `Q31301 stream_element_layout_mismatch` | stream element layout does not match the data register | error | 3 context graph | 22.2 | row |
| `Q32201 storage_write_rate_over_budget` | persistent write rate exceeds wear budget | error | 3 context graph | 25, 27.1 | row |
| `Q32202 storage_write_not_persisted` | write may not be persisted | error, emitted from v1 | 3 context graph | 25 | row |
| `Q33101 handle_unclocked_access` | access on an unclocked handle | error | 3 context graph | 19.1 | row |
| `Q33102 rail_off_access` | access to a part before its rail is on | error | 3 context graph | 12.4, 16.2 | row |
| `Q33103 reg_gated_clock_not_held` | register gated_by a clock the handle lacks | error | 3 context graph | 17.1, 19.1 | row |
| `Q33104 clock_change_live_handle` | clock change with a live dependent handle | error | 3 context graph | 19.1 | row |
| `Q33105 power_transition_live_handle` | power transition with a live dependent handle | error | 3 context graph | 19.1, 31 | row |
| `Q33106 heartbeat_outside_watchdog` | heartbeat net `<net>` written outside the `watchdog` line | error | 3 context graph | 21.4 | B |
| `Q33107 alive_before_validation` | `alive` reachable on a path where the input payload was rejected | error | 3 context graph | 21.4 | A |
| `Q33108 kick_period_unreachable` | no hardware timeout `T_hw` in the watchdog band satisfies both the kick period `d` plus kick jitter and the `window p%` bound | error | 3 context graph | 21.4 | row |
| `Q33109 sleep_loses_live_storage` | `<item>` is in `<region>`, which mode `<m>` does not retain, and is live across `<site>`; write `#[place(retained)]` or sleep in a mode that retains `<region>` | error | 3 context graph | 21.1, 24.1a | row |
| `Q33110 region_requires_unmet` | `<item>` is in `<region>`, which requires `<c>`; `<c>` is not established on this path; take `<c>` first | error | 3 context graph | 24.1a | row |
| `Q33301 event_source_bound_twice` | event source consumed by a second arrow | error | 3 context graph | 22.2 | row |
| `Q33304 level_source_bus_cleared_handler` | handler on a level source whose flags are cleared over a bus | error | 3 context graph | 22.3 | row |
| `Q33305 level_task_driver_unread` | level-source task does not read every level driver of its net | error | 3 context graph | 22.3 | row |
| `Q33306 vector_source_driver_owned` | user arrow on a driver-owned source | error | 3 context graph | 20.2 | row |
| `Q33307 vector_shared_level_conflict` | shared-vector sources constrained to different levels | error | 3 context graph | 20.2 | row |
| `Q33308 min_gap_missing` | vector source with no rate fact and no `min_gap d` on its arrow, or a `min_gap` shorter than the source's rate fact | error | 3 context graph | 22.3, 12.7 | row |
| `Q33309 supply_event_unhandled` | cuprite `supply_event` `brownout` exported with no `fuses { bod: }` level (12.7) | error | 3 context graph | 12 | B |
| `Q33310 source_unbound` | enabled source bound to no arrow | error | 3 context graph | 22.1 | row |
| `Q33401 route_stops_in_sleep_mode` | route does not run in the named sleep mode | error | 3 context graph | 22.2 | row |
| `Q33402 periph_stops_in_sleep_mode` | peripheral does not run in the named sleep mode | error | 3 context graph | 21.2 | row |
| `Q33403 sleep_until_resetting_mode` | sleep_until on a mode that exits through reset | error | 3 context graph | 21.2 | row |
| `Q33601 commit_group_split` | partial write of commit group `<g>`, or one channel of a `std.pwm3` bundle written on its own | error | 3 context graph | 13, 20 | A |
| `Q33602 commit_after_event` | `<writer>` may end `<t>` after `<event>`; its commit lands one period late; tighten the deadline to `<d>` | error | 3 context graph | 20.1 | row |
| `Q34001 effect_waits_in_interrupt` | waits in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34002 effect_spins_in_interrupt` | spins in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34003 effect_allocs_in_interrupt` | allocs in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34004 effect_sleeps_in_interrupt` | sleeps in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34005 effect_fpu_in_interrupt_unsaved` | fpu effect in an interrupt without save_in_isr | error | 3 context graph | 15.1, 20.4 | row |
| `Q34006 effect_waits_in_lock` | waits in a lock body | error | 3 context graph | 15.1, 21.1 | row |
| `Q34007 effect_sleeps_in_lock` | sleeps in a lock body | error | 3 context graph | 15.1, 21.1 | row |
| `Q34008 effect_spins_in_lock` | spins in a lock body | error | 3 context graph | 15.1, 21.1 | row |
| `Q34009 effect_waits_in_atomic` | waits in an atomic body (incl. hold) | error | 3 context graph | 15.1, 21.1 | row |
| `Q34010 effect_sleeps_in_atomic` | sleeps in an atomic body | error | 3 context graph | 15.1, 21.1 | row |
| `Q34011 effect_spins_in_atomic` | spins in an atomic body | error | 3 context graph | 15.1, 21.1 | row |
| `Q34012 settle_in_no_wait_context` | required settle in a no_wait context | error | 3 context graph | 12.3, 16.4 | row |
| `Q34013 effect_traps_in_no_trap` | traps in a no_trap context | error | 3 context graph | 15.1, 26 | row |
| `Q34014 effect_sleeps_in_budgeted_task` | sleeps in a budgeted task; write await <cond> within d (a task wait), sleep_until stops the CPU | error | 3 context graph | 15.1, 21.1 | row |
| `Q34015 effect_sleeps_in_budgeted_hold` | sleeps in a background hold body with budget c | error | 3 context graph | 15.1, 21.1 | row |
| `Q34016 effect_sleeps_in_anytime_step` | sleeps in an anytime step | error | 3 context graph | 15.1, 21.1 | row |
| `Q34017 effect_in_pure_stage` | effect in a pipeline stage | error | 3 context graph | 15.3 | row |
| `Q34018 context_resource_not_parameter` | context <c> touches <r>, which is not in its parameter list; add a parameter and pass <r> on the run line or arrow | error | 3 context graph | 20.1 | row |
| `Q34019 effect_waits_in_deferred` | waits in a deferred context | error | 3 context graph | 41.2 | row |
| `Q34020 effect_sleeps_in_deferred` | sleeps in a deferred context | error | 3 context graph | 41.2 | row |
| `Q34021 effect_waits_in_nmi` | waits in an nmi context | error | 3 context graph | 41.2 | row |
| `Q34022 effect_sleeps_in_nmi` | sleeps in an nmi context | error | 3 context graph | 41.2 | row |
| `Q34023 effect_spins_in_nmi` | spins in an nmi context | error | 3 context graph | 41.2 | row |
| `Q34024 effect_allocs_in_nmi` | allocs in an nmi context | error | 3 context graph | 41.2 | row |
| `Q34025 effect_waits_in_percpu` | waits in a percpu region | error | 3 context graph | 41.2, 41.6 | row |
| `Q34026 effect_sleeps_in_percpu` | sleeps in a percpu region | error | 3 context graph | 41.2, 41.6 | row |
| `Q34027 effect_waits_in_rcu_read` | waits in an rcu_read region of a non-srcu domain | error | 3 context graph | 41.2, 41.7 | row |
| `Q34028 effect_sleeps_in_rcu_read` | sleeps in an rcu_read region of a non-srcu domain | error | 3 context graph | 41.2, 41.7 | row |
| `Q34029 fnptr_effect_exceeds_type` | implementation's inferred effects exceed the effects written on the function-pointer type | error | 3 context graph | 41.3 | row |
| `Q34030 context_class_not_admitted` | function `<f>` is bound or called from context class `<c>`, which its written `inside` list lacks | error | 3 context graph | 15.1 | row |
| `Q34101 shared_access_outside_lock` | shared object touched outside its lock | error | 3 context graph | 21.1 | row |
| `Q34102 hold_on_isr_shared` | hold on an ISR-touched object | error | 3 context graph | 21.1 | row |
| `Q34103 stateful_fn_two_contexts` | stateful function called from two contexts | error | 3 context graph | 15.1 | row |
| `Q34104 irq_enable_in_atomic` | interrupts enabled inside a masked region | error | 3 context graph | 21.1 | row |
| `Q34106 hold_order_violated` | holds nested out of declaration order | error | 3 context graph | 21.1 | row |
| `Q34107 hold_await_writer_holds_same` | await in a hold on a condition only its holders can satisfy | error | 3 context graph | 21.1 | row |
| `Q34108 hold_await_waker_below_ceiling` | await in a hold woken only by contexts at or below its ceiling | error | 3 context graph | 21.1 | row |
| `Q34109 cross_core_resources_nested` | nested cross-core resources | error | 3 context graph | 21.1 | row |
| `Q34110 hold_suspend_tick_below_ceiling` | suspension in a hold whose timeout source (the tick) is at or below the hold ceiling | error | 3 context graph | 21.1 | row |
| `Q34111 hold_untimed_suspension` | untimed await, await c or sleep_until inside a hold body | error | 3 context graph | 21.1 | row |
| `Q34112 hold_wait_waker_above_ceiling` | wait inside a hold with a direct waker above the hold ceiling (transitive) | error | 3 context graph | 21.1 | row |
| `Q34113 hold_on_cross_core_resource` | hold on a cross-core resource | error | 3 context graph | 21.1 | row |
| `Q34114 hold_waits_completion_below_ceiling` | waits call inside a hold whose completion handler is at or below the ceiling | error | 3 context graph | 21.1 | row |
| `Q34115 nmi_shared_not_lockfree` | shared object named by an `inside nmi` fn that is not lockfree | error | 3 context graph | 41.2 | row |
| `Q34116 lock_order_cycle` | lock-class graph has a cycle, grace-period edges included, or contradicts a declared inside order | error | 3 context graph | 41.4 | row |
| `Q34117 lock_class_undeclared_nesting` | lock of a class nested in another without a declared inside edge | error | 3 context graph | 41.4 | row |
| `Q34118 lock_same_class_unordered` | two objects of one lock class locked without by .addr | error | 3 context graph | 41.4 | row |
| `Q34119 fnptr_acquires_undeclared` | callback takes a lock class its function-pointer type did not write | error | 3 context graph | 41.3, 41.4 | row |
| `Q34120 nmi_lockfree_too_wide` | lockfree object named by an `inside nmi` fn wider than one instruction or accessed by a multi-instruction RMW | error | 3 context graph | 41.2, 41.5 | row |
| `Q34121 cross_profile_lock_protocol` | lock or hold of a shared object declared in a module of the other profile, firmware MSRP against the kernel class rule | error | 3 context graph | 21.1, 41.4 | row |
| `Q34122 fnptr_called_outside_inside_list` | call through a function-pointer type from a context class its inside list, written or defaulted, does not contain | error | 3 context graph | 41.3 | row |
| `Q34123 error_dropped_on_return` | `catch {}` over `T!E`, or an arm of a `match` over `T!E` or `?T!E` that takes an error and does nothing (`error(e) => {}`, `error.Name => {}`, `_ => {}`), in a periodic or interrupt context drops the error and keeps running; a written `catch return`, or an arm that returns, is accepted (decision N14-Q176) | error | 3 context graph | 23.1 | row |
| `Q34124 hold_without_recovery` | `hold` on a bus whose driver has no `recovery` clause | error | 3 context graph | 12.3 | row |
| `Q34125 fifo_on_prioritised_bus` | plain FIFO queue in front of a prioritised bus (CAN arbitration) instead of a keyed `queue .. by` | error | 3 context graph | 12.3 | row |
| `Q34134 shared_rmw_split` | `x.write(e)` with `e` data-dependent on `x.read()` in one release, outside one `lock x`, while another context writes `x`: an update can be lost between the two locks; write `lock x { x = f(x); }` (decision N14-Q174) | error | 3 context graph | 21.1 | row |
| `Q34201 await_lost_wake` | flag checked then its pulse awaited (lost wake) | error | 3 context graph | 21.1 | row |
| `Q34202 settle_gated_reader_reenable` | on e reader gated by a settle whose source the reader must re-enable | error | 3 context graph | 12.3 | row |
| `Q34203 loop_unbounded_in_budgeted` | unbounded loop in a budgeted context | error | 3 context graph | 21.3 | row |
| `Q34204 loop_unbounded_in_lock` | unbounded loop in a lock body | error | 3 context graph | 21.1, 21.3 | row |
| `Q34205 loop_unbounded_in_hold` | unbounded loop in a hold body | error | 3 context graph | 21.1, 21.3 | row |
| `Q34206 loop_unbounded_in_atomic` | unbounded loop in an atomic body | error | 3 context graph | 21.1 | row |
| `Q34207 await_until_unbounded_in_budgeted` | await_until without within in a budgeted context | error | 3 context graph | 21.1, 21.3 | row |
| `Q34208 await_event_unbounded_in_budgeted` | await e without within in a budgeted context | error | 3 context graph | 21.1 | row |
| `Q34209 settle_gated_source_unclassifiable` | on e source under an async settle neither free-running nor reader-sustained | error | 3 context graph | 12.3 | row |
| `Q34210 release_cycle_unanchored` | release cycle among on e rows with no every row, hardware source or enforced member | error | 3 context graph | 20.1 | row |
| `Q34211 wait_cycle_not_token_ring` | untimed wait on a wait cycle that is not a token ring | error | 3 context graph | 21.1 | row |
| `Q34212 sleep_until_writer_below_sleeper` | sleep_until whose cond has a writer other than the sleeper at or below its level | error | 3 context graph | 21.1 | row |
| `Q34213 loop_suspending_unbounded_in_budget` | suspending loop with no trip bound in a budgeted context | error | 3 context graph | 21.3 | row |
| `Q34214 await_cond_reads_no_shared` | await c cond that reads no shared object | error | 3 context graph | 21.1 | row |
| `Q34215 wait_object_two_waiters` | two contexts that can wait on one event, queue or await c object | error | 3 context graph | 21.1 | row |
| `Q34216 wait_wake_action_guarded` | untimed wait whose every remaining waker wake action is guarded | error | 3 context graph | 21.1 | row |
| `Q34217 wait_waker_exit_skips_action` | untimed wait whose every remaining waker release has an exit path that skips its action | error | 3 context graph | 21.1 | row |
| `Q34218 await_cond_source_not_shared` | await c cond reading a mutable source that is not shared | error | 3 context graph | 21.1 | row |
| `Q34219 await_cond_only_waiter_writes` | await c cond whose objects only the waiter writes | error | 3 context graph | 21.1 | row |
| `Q34220 wait_no_wake_action` | untimed wait whose object has no wake action at all | error | 3 context graph | 21.1 | row |
| `Q34221 wait_started_source_no_token` | untimed wait whose remaining waker is a started source with no start token or closed-class start | error | 3 context graph | 21.1 | row |
| `Q34222 wait_cond_store_not_true` | untimed await c whose remaining wakers are stores that do not fold the cond true | error | 3 context graph | 21.1 | row |
| `Q34223 wait_waker_context_not_total` | untimed wait whose every remaining waker context is not total | error | 3 context graph | 21.1 | row |
| `Q34224 wait_start_error_path_reaches_wait` | untimed wait whose started-source waker has a start error path that reaches the wait | error | 3 context graph | 21.1 | row |
| `Q34225 wait_waker_loop_polls_software` | untimed wait whose every remaining waker release can run forever in a loop with no trip bound that polls a software value | error | 3 context graph | 21.1 | row |
| `Q34226 wait_waker_stopped_by_escalation` | untimed wait whose every remaining waker context can be stopped for good by a then: safe_state without the waiter | error | 3 context graph | 21.1 | row |
| `Q34227 wait_waker_acts_after_timed_wait` | untimed wait whose every remaining waker acts only after a timed wait that can time out | error | 3 context graph | 21.1 | row |
| `Q34228 wait_waker_action_after_panic` | untimed wait whose every remaining waker action follows an explicit panic or unreachable | error | 3 context graph | 21.1 | row |
| `Q34229 wait_cond_made_false_by_other` | untimed await c whose every remaining waker is a store whose cond another context makes false | error | 3 context graph | 21.1 | row |
| `Q34230 wait_starter_exit_leaves_unstarted` | untimed wait whose started source is started only by a closed-class starter other than the waiter whose start error path merely exits, leaving the source unstarted | error | 3 context graph | 21.1 | row |
| `Q34231 wait_start_retry_unbounded` | untimed wait whose started-source waker has a start retried without a trip bound | error | 3 context graph | 21.1 | row |
| `Q34232 wait_waker_loop_polls_hardware` | untimed wait whose every remaining waker release can run forever in a loop with no trip bound that polls a hardware status | error | 3 context graph | 21.1 | row |
| `Q34233 wait_waker_loop_retries_call` | untimed wait whose every remaining waker release can run forever in a loop with no trip bound that retries a fallible call other than a start of the waited source | error | 3 context graph | 21.1 | row |
| `Q34234 wait_waker_loop_retries_wait` | untimed wait whose every remaining waker release can run forever in an inner retry loop with no trip bound whose exit is a wait outcome on an object with no closed-class wake action | error | 3 context graph | 21.1 | row |
| `Q34235 wait_waker_stopped_by_init_degrade` | untimed wait whose every remaining waker context can be stopped for good by on .init_error -> degrade, without the waiter | error | 3 context graph | 21.1 | row |
| `Q34236 wait_waker_stopped_by_mask_source` | untimed wait whose every remaining waker context can be stopped for good by on .fault -> mask_source, without the waiter | error | 3 context graph | 21.1 | row |
| `Q34237 wait_waker_silenced_by_enable_write` | untimed wait whose every remaining waker source is silenced by a write to its enables field whose value can clear the enable | error | 3 context graph | 21.1 | row |
| `Q34238 wait_waker_silenced_by_peripheral_stop` | untimed wait whose every remaining waker source is silenced by a release or stop of the peripheral that owns it, not re-enabled in the same function | error | 3 context graph | 21.1 | row |
| `Q34239 wait_waker_silenced_by_callee` | untimed wait whose every remaining waker source is silenced by a call of a function whose inferred effects write its enables field or release or stop its peripheral | error | 3 context graph | 21.1 | row |
| `Q34240 background_never_suspends` | background body with a path through its loop that never suspends | error | 3 context graph | 20.1 | row |
| `Q34241 event_coalescing_undeclared` | event whose signals can outpace its waiter, not declared coalesce | error | 3 context graph | 21.1 | row |
| `Q34242 continue_outside_loop` | continue after `orelse` or `catch` outside any loop in a task body | error | 3 context graph | 21.3 | row |
| `Q34243 wait_cycle_timeouts_only` | wait cycle broken only by within timeouts, no token and no waiver | error | 3 context graph | 21.1 | row |
| `Q34244 settle_drop_on_sustained_source` | during_settle .drop on a level or reader-sustained trigger | error | 3 context graph | 12.3 | row |
| `Q34245 loop_bound_hit_unhandled` | bounded loop in a deadline task whose bound-hit exit is neither handled nor waived | error | 3 context graph | 21.3 | B |
| `Q34247 waker_stopped_by_mode` | untimed wait whose every remaining waker context can be stopped by a mode that releases the waiter | error | 3 context graph | 21.1 | row |
| `Q34301 wdt_window_below_alive_gap` | alive bound shorter than the gap between alive reports in some mode | error | 3 context graph | 21.4 | row |
| `Q34302 wdt_window_below_restart_gap` | alive bound shorter than the gap across a restart | error | 3 context graph | 21.4, 23.3 | row |
| `Q34303 wdt_task_listed_twice` | context named by two `watch` entries | error | 3 context graph | 21.4 | row |
| `Q34304 wdt_manual_kick` | manual watchdog kick | error | 3 context graph | 21.4 | row |
| `Q34305 wdt_kick_from_handler` | watchdog kick from a handler | error | 3 context graph | 21.4 | row |
| `Q34306 wdt_task_sleeps_past_window` | listed task sleeps past d in a mode where the watchdog runs | error | 3 context graph | 21.4 | row |
| `Q34307 wdt_unstoppable_undeclared` | `<wdt>` can be running at reset (`<option bytes \| entry state>`) and cannot be stopped; name it in `watchdog <wdt> ..` | error | 3 context graph | 21.4 | row |
| `Q34308 wdt_startup_exceeds_window` | startup time exceeds the watchdog startup window | error | 3 context graph | 21.4 | row |
| `Q34309 wdt_kick_window_early` | watchdog kick could land early by clock tolerance | error | 3 context graph | 21.4 | row |
| `Q34310 wdt_window_no_max_interarrival` | written alive bound (`watch t within d`) on a task with no derived maximum inter-arrival | error | 3 context graph | 21.4 | row |
| `Q34311 wdt_event_task_window_missing` | watched `on e` task without a written alive bound | error | 3 context graph | 21.4 | row |
| `Q34312 wdt_event_window_below_deferral_gap` | listed on e task written window below its post-deferral gap | error | 3 context graph | 21.4 | row |
| `Q34313 wdt_window_below_errored_gap` | alive bound below (n + 1) * T + J + R under `alive: false` | error | 3 context graph | 21.4 | row |
| `Q34401 runtime_entry_missing` | `<construct>` in `<context>` needs `<entry>` (service `<n>` `<name>`: `<what it takes>`; candidates `<resources>`; or `<listed alternatives>`) | error | 3 context graph | 20.4 | row |
| `Q34402 runtime_entry_unused` | runtime entry <k> is declared and not needed; delete it | error | 3 context graph | 20.4 | row |
| `Q34403 runtime_dispatch_short` | dispatcher vectors fewer than derived levels | error | 3 context graph | 20.1, 20.4 | row |
| `Q34404 runtime_fpu_on_core_without_fpu` | fpu entry on a core without an FPU | error | 3 context graph | 20.4 | row |
| `Q34405 priority_constraints_cycle` | priority constraints unsatisfiable | error | 3 context graph | 20.1 | row |
| `Q34406 priority_levels_exhausted` | the expiry level, a handler level and one dispatcher level need `<n>` levels; `<part>` has `<m>` (derived levels beyond the hardware are merged, 20.1) | error | 3 context graph | 20.2, 20.4 | row |
| `Q34407 ceiling_unenforceable` | lock ceiling the architecture's `masking` cannot raise without masking a vector that has no enable bit; fix-it names the vector to move (never widened to a global mask) | error | 3 context graph | 21.1 | row |
| `Q34408 atomic_unsupported` | `lockfree` read-modify-write reachable from two cores on an architecture with `atomic_rmw: none`; use `shared` with `lock` | error, emitted from v1 | 3 context graph | 21.1 | row |
| `Q34414 transition_over_budget` | mode transition latency `L` above `budget { transition: d }` | error | 3 context graph | 20.6, 27.1 | row |
| `Q34416 budget_energy_literal` | `budget { energy: .. }` written as a literal instead of the board port's `capacity` | error | 3 context graph | 27.1 | row |
| `Q34421 idle_mode_stops_source` | `<sleep site>` stops `<source>`, `<its role>`; write `<the entry that survives m>`, or `<the site with no mode>` | error | 3 context graph | 20.4 | row |
| `Q34423 timing_counter_absent` | `timing: measured` on `<arch>` has no cycle counter and no timer to measure with; write `measure_timer: board.<timer>` | error | 3 context graph | 28.4 | row |
| `Q34424 runtime_service_unplaceable` | `<construct>` needs `<service>` and no `<resource class>` is free (`<who holds each>`); free one, or `<listed alternatives>` | error | 3 context graph | 20.0 | row |
| `Q34425 mode_entry_count` | `<n>` modes are marked `entry` (or `safe`); exactly one `entry` and at most one `safe`; remove the word from `<list>` | error | 3 context graph | 20.6 | row |
| `Q34426 mode_power_missing` | mode `<m>` binds no power mode (`case pm.<p>`) and the program writes `budget.duty` or an `energy` claim; add `case pm.<p>` (for the implicit mode `run`: declare the modes) | error | 3 context graph | 20.6 | row |
| `Q34427 tick_timer_not_compare` | `<timer>` has no compare channel; armed needs one (candidates `<list>`), or write periodic | error | 3 context graph | 20.4 | row |
| `Q34428 stall_read_faults` | `<context>` reads `<item>` in `<region>`, which faults while `<site>` programs it; place it in a region the site does not stall (`<candidates>`), or list it in `stops [..]` of the modes that run `<site>` (20.6; not offered for a `background` context, a handler whose source has no `enables` field, or, in the `safe` mode, a holder of a bridge channel, CANON K37 (d)), or put the site in `atomic { }` | error | 3 context graph | 21.3, 24.1a | row |
| `Q34429 runtime_cache_required` | `<cache>` cannot be disabled on `<part>` (`can_disable: false`); list it in `runtime { cache: }` | error | 3 context graph | 20.4 | row |
| `Q34430 stall_starves_dma` | stream `<stream>` reads or writes `<item>` in `<region>`, which `<site>` stalls for `<d>`; place the buffer in a region the site does not stall, or write its arrow in `stops [..]` of the modes that run `<site>` (20.6) | error | 3 context graph | 21.3, 24.1a | row |
| `Q34431 time_source_capability_missing` | `<object>` publishes no `<capability>`; `<policy>` needs one (candidates `<list>`), or write `<a policy the object supports>` | error | 3 context graph | 20.4 | row |
| `Q34432 tick_policy_cannot_release` | `<construct>` in `<context>` needs a tick with a vector; `tick:` is `<polled or busy>`; write `periodic` or `armed` on `<candidates>` (`periodic` alone for an arrival check, 21.3), or, for a task, run `<context>` as `background` | error, emitted from v0.5 | 3 context graph | 20.4 | row |
| `Q34433 polled_count_wrap_unobserved` | the longest gap between reads of `<counter>` during `<wait>` is `<g>`, not below its wrap period `<w>`; write a slower `at`, or shorten `<the longest segment>` | error, emitted from v0.5 | 3 context graph | 20.4 | row |
| `Q34434 monotonic_clock_unavailable` | `now()` needs the ordered 64-bit clock; `<tick>` is `<n>` bits with no vector; write `periodic` or `armed`, or compare `Instant` values with `before` and `after` | error, emitted from v0.5 | 3 context graph | 13.1, 20.4 | row |
| `Q34435 mode_stops_background` | `<context>` is released in every mode (a `background` task, or a handler whose source has no `enables` field, 17.1); delete it from `stops [..]` in mode `<m>` | error | 3 context graph | 20.6 | row |
| `Q34436 mode_case_duplicate` | a second `case` of one axis on mode `<m>`, or a `case` of a claimed (not program-set) axis on a mode other than `entry` | error | 3 context graph | 20.6 | row |
| `Q34437 mode_case_missing` | the program binds `.program` axis `<a>` and mode `<m>` names no point of it | error | 3 context graph | 20.6 | row |
| `Q34438 handle_live_in_foreign_case` | `<handle>` on `<bus>` is live in mode `<m>`, whose point `<axis>.<point>` gives the bus to `<part>`; write its holder in `stops [..]` there and release the handle | error | 3 context graph | 20.6 | row |
| `Q34501 rta_deadline_miss` | response time plus release jitter exceeds the deadline (declared budgets); the message prints `R + J`, the three largest terms of the last iterate and the source of each (`program`, `profile <package>` with its grade, `bus`), and says so when the row fits on program numbers alone (N14-Q198) | error | 3 context graph | 21.3 | row |
| `Q34502 rta_deadline_miss_under_constraint` | deadline missed because of a written priority constraint | error | 3 context graph | 20.1, 21.3 | row |
| `Q34503 hold_wall_clock_exceeds_within` | hold wall-clock bound exceeds its within d | error | 3 context graph | 21.1, 21.3 | row |
| `Q34504 deadline_exceeds_period` | written deadline longer than the period or inter-arrival | error | 3 context graph | 20.1, 21.3 | row |
| `Q34505 timing_supervisor_not_converge` | restart supervisor row does not converge | error | 3 context graph | 21.3, 23.3 | row |
| `Q34506 rta_deferred_release_lag_exceeds_d` | deferred release (past an async settle) with D < R + L: lag exceeds the deadline | error | 3 context graph | 12.3 | row |
| `Q34511 ring_hold_exceeds_half_period` | a held DMA ring part: the holder's `R + J` is not below `(k - 1)` part periods (one half period for the two-part ring) minus the position jitter, or the slice is live across a wait, so the engine can overwrite it (decision N14-Q173) | error | 3 context graph | 19 | row |
| `Q34601 timing_lock_body_unbounded` | lock body without a bound under a non-static posture | error | 3 context graph | 21.1, 21.3 | row |
| `Q34602 timing_hold_within_missing` | user hold without within d under a non-static posture | error | 3 context graph | 21.1 | row |
| `Q34603 timing_background_hold_budget_missing` | background hold without budget | error | 3 context graph | 21.1 | row |
| `Q34604 timing_atomic_body_unbounded` | atomic body without a bound | error | 3 context graph | 21.1 | row |
| `Q34605 timing_runtime_handler_budget_missing` | runtime handler without a profile budget | error | 3 context graph | 20.2, 21.3 | row |
| `Q34606 timing_driver_handler_budget_missing` | driver handler without a profile budget | error | 3 context graph | 20.2, 21.3 | row |
| `Q34607 timing_runtime_handler_arrival_missing` | runtime handler without arrival | error | 3 context graph | 20.2, 21.3 | row |
| `Q34608 timing_driver_handler_arrival_missing` | driver handler without arrival | error | 3 context graph | 20.2, 21.3 | row |
| `Q34609 timing_runtime_handler_deadline_missing` | runtime handler without deadline | error | 3 context graph | 20.2, 21.3 | row |
| `Q34610 timing_driver_handler_deadline_missing` | driver handler without deadline | error | 3 context graph | 20.2, 21.3 | row |
| `Q34611 timing_dispatcher_cost_missing` | dispatcher or mode transition step without a profile cost (`c_dispatch`, 20.2; `c_mode`, 20.0) | error | 3 context graph | 20.2 | row |
| `Q34612 timing_demux_cost_missing` | demultiplexer without a profile cost | error | 3 context graph | 20.2 | row |
| `Q34613 timing_on_panic_region_unbounded` | masked on_panic region without a bound | error | 3 context graph | 23.3 | row |
| `Q34614 timing_budget_timer_cost_missing` | budget timer without per-entry save-and-restore cost | error | 3 context graph | 20.4 | row |
| `Q34615 timing_entry_skew_missing` | budget timer without entry-skew interval | error | 3 context graph | 20.4 | row |
| `Q34616 timing_expiry_cost_missing` | expiry handler without its routing cost | error | 3 context graph | 20.4 | row |
| `Q34617 timing_count_quantum_missing` | arming range without its count quantum | error | 3 context graph | 20.4, 21.3 | row |
| `Q34618 timing_section_mask_level_missing` | generated critical section without its mask level | error | 3 context graph | 21.3 | row |
| `Q34619 timing_entry_interval_not_per_path` | entry interval not stated per path | error | 3 context graph | 20.4 | row |
| `Q34620 timing_demux_mask_level_missing` | shared vector demultiplexer without its mask level | error | 3 context graph | 20.4 | row |
| `Q34621 timing_handler_entry_exit_missing` | handler hardware entry/exit (stacking) cost missing | error | 3 context graph | 20.4 | row |
| `Q34622 timing_spawn_slot_budget_missing` | spawn pool slot without a budget | error | 3 context graph | 20.1 | row |
| `Q34623 timing_helper_interval_missing` | `<routine>` called at `<site>` has no cycle interval in `<arch>`; add it to the architecture profile | report in v0 (27.1, 27.4); error from v0.5 | 3 context graph | 27.1 | row |
| `Q34624 timing_arm_cost_missing` | the profile states no per-deadline cost `c_arm` for the armed tick `<timer>`; add it to the part facet | error | 3 context graph | 20.4, 21.3 | row |
| `Q34625 timing_mpu_cost_missing` | `<arch>` states no `c_mpu` and `<task>` is fenced; add the fact, or delete `isolation .mpu` | error, emitted from v0.5 | 3 context graph | 31.1.44 | row |
| `Q34701 restart_shared_not_reinit` | restartable task writes a shared not on .fault -> init, or calls a foreign block with writable data or writes a declared data symbol (41.10a) | error | 3 context graph | 23.3, 41.10a | row |
| `Q34702 mask_source_shared_not_reinit` | mask_source task writes a shared not on .fault -> init, or calls a foreign block with writable data or writes a declared data symbol (41.10a) | error | 3 context graph | 22.3, 23.3, 41.10a | row |
| `Q34703 restart_on_non_every_task` | restart on a task that is not every | error | 3 context graph | 20.1, 23.3 | row |
| `Q34704 mask_source_on_non_level_task` | mask_source on a task not released by a level source | error | 3 context graph | 22.3 | row |
| `Q34705 every_body_never_ends` | every body never reaches its end | error | 3 context graph | 20.1 | row |
| `Q34706 task_on_error_missing` | fallible task without on .error | error | 3 context graph | 20.1, 23 | row |
| `Q34707 error_escapes` | `inside interrupt` fn with an escaping error | error | 3 context graph | 20.2, 23 | row |
| `Q34708 on_error_consecutive_limit_missing` | watched task whose on .error -> ignore/count has no consecutive: n limit | error | 3 context graph | 20.1 | row |
| `Q34709 on_error_count_store_mode_not_sat` | on .error -> count(c) counter with a store mode other than sat | error | 3 context graph | 20.1 | row |
| `Q34710 on_error_count_store_mode_missing` | on .error -> count(c) counter with no store mode | error | 3 context graph | 20.1 | row |
| `Q34711 restart_without_isolation` | isolation .mpu on a part with no MPU; delete the clause (an unfenced restart rests on the ownership proof, 23.3) | error, emitted from v0.5 | 3 context graph | 23.3 | row |
| `Q34712 storm_unhandled` | external-edge source `<s>` has no `on .storm` clause, or external-edge arrow `<a>` has none of the three rate forms (22.3); write `on .storm -> mask_for(d) \| count \| escalate` on the source (a `rate` alone handles no storm), or `every >= d` on the arrow (`every >= d assumed(..)` on a source a mask would lose data from) | error | 3 context graph | 21 | A |
| `Q34713 storm_stamp_unavailable` | `on .storm` of `<source>` has no stamp: `<cause>`; `<remedy>` (the causes, the order they are tested in and the remedy of each are in 21.3; a capture-count or `armed` stamp is v1) | error | 3 context graph | 21 | row |
| `Q34714 overrun_skip_not_commit_group` | `on .overrun -> skip_release(..)` on a handler with an actuator write outside one commit group or one `std.pwm3` bundle write | error | 3 context graph | 20.2 | row |
| `Q34715 one_shot_holder_restartable` | a context that holds a `OneShot` writes a `restart` reaction | error | 3 context graph | 19.4 | row |
| `Q34716 arm_and_fire_one_release` | `arm()` and `fire()` of one `OneShot` reachable with no suspension between them | error | 3 context graph | 19.4 | row |
| `Q34717 one_shot_armed_outside_mode` | `arm()` in a context released in a mode that does not list the handle in `arms [..]`, or `arms` on the `entry` or `safe` mode | error | 3 context graph | 19.4, 20.6 | row |
| `Q34801 data_age_exceeded` | data age bound exceeded | error | 3 context graph | 21.5 | row |
| `Q34802 data_age_background_reader` | age-bounded object read by a background context | error | 3 context graph | 21.5 | row |
| `Q34803 self_arm_below_min_interval` | self-armed timer re-armed below every >= d | error | 3 context graph | 20.1, 13.1 | row |
| `Q34804 interarrival_unknown_self_armed` | inter-arrival unknown: self-armed vector | error | 3 context graph | 20.1 | row |
| `Q34805 interarrival_unknown_event_task` | inter-arrival unknown: on e task | error | 3 context graph | 20.1 | row |
| `Q34806 interarrival_unknown_level_source` | inter-arrival unknown: level source | error | 3 context graph | 22.3 | row |
| `Q34807 remask_below_spacing` | remask shorter than the level source's spacing | error | 3 context graph | 22.3 | row |
| `Q34808 tick_resolution_rounds_deadline` | deadline not resolved by any live tick, or an every >= d spacing not resolved by tick: (never fine_tick:) | error | 3 context graph | 13.1, 20.1 | row |
| `Q34809 sensor_rate_below_reader` | sensor produces slower than its reader | error | 3 context graph | 12.3 | row |
| `Q34810 rate_enforcement_loses_data` | written every >= d on a source that cannot be rate-enforced without losing data | error | 3 context graph | 20.1 | row |
| `Q34811 rate_enforced_count_unproved` | count fed by a rate-enforced source with no assumed(because:) | error | 3 context graph | 20.1 | row |
| `Q34812 interarrival_spawner_rate_unknown` | spawner with no derived rate | error | 3 context graph | 20.1 | row |
| `Q34813 arm_at_below_min_interval_event` | on e row reader-sustained arm_at(x) with x - e.at not provably >= T | error | 3 context graph | 12.3 | row |
| `Q34815 event_rate_unbounded` | external-edge or event-domain `source` (`domain angle(..)`) without `rate` | error | 3 context graph | 13, 21.3 | B |
| `Q34818 source_lost_unhandled` | `source` whose `rate` band has a lower end and no `on .lost` reaction | error | 3 context graph | 20.1 | row |
| `Q34819 angle_exceeds_mark_pitch` | `at angle a` on a source with no gap and `a` not below `360deg / marks` | error | 3 context graph | 20.1 | row |
| `Q37101 fact_abort_sequence_missing` | in-flight IP operation without an abort sequence (surviving fault) | error | 3 context graph | 23.3 | row |
| `Q37201 decision_task_budget_missing` | task budget undecided | error | 3 context graph | 20.1, 27.5 | row |
| `Q37202 decision_watchdog_missing` | `<task>` is an `every` or `on e` task, or a vector whose source has a stated period (21.4), and the program has no `watchdog` line; write `watchdog <watchdog> .. { watch ..; }` (the kick rides `<tick or task>`), or `<listed alternatives>` | error | 3 context graph | 21.4 | B |
| `Q37203 decision_reset_cause_unread` | reset cause never decided; write `let cause = board.reset_cause;` (pass `&cause` to a context that prints or logs it) | error | 3 context graph | 16.2 | row |
| `Q37204 decision_fault_restart_escalate_missing` | bare on .fault -> restart without escalation | error | 3 context graph | 20.1, 23.3 | row |
| `Q37205 decision_error_restart_escalate_missing` | bare on .error -> restart without escalation | error | 3 context graph | 20.1, 23.3 | row |
| `Q37206 decision_on_init_error_missing` | on .init_error undecided | error | 3 context graph | 12.3 | row |
| `Q37207 decision_remask_missing` | remask undecided on a level source with a condition member | error | 3 context graph | 22.3 | row |
| `Q37208 decision_alive_on_error_missing` | watched task with non-empty E under on .error -> ignore/count without `alive: true \| false` in the action | error | 3 context graph | 20.1, 21.4 | row |
| `Q37209 decision_task_deadline_missing` | periodic run line without deadline while policy.task.deadline is unset | error | 3 context graph | 20.1, 27.5 | row |
| `Q37210 unsupervised_context` | task `<c>` (an `every` or `on e` task), or a vector `<c>` whose source has a period the program states and whose handler releases no watched task, is named by no `watch` of the program's `watchdog` line under `supervision.watchdog: required`; a handler is watched only by its arrow's `as name` (21.4) (a program without the line is `Q37202 decision_watchdog_missing`) | error | 3 context graph | 21.4 | row |
| `Q37212 decision_level_retries_missing` | level source while policy.input.level_retries is unset | error | 3 context graph | 22.3, 27.5 | row |
| `Q37213 decision_remask_bus_retries_missing` | level source with a remask member while policy.input.remask_bus_retries is unset | error | 3 context graph | 22.3, 27.5 | row |
| `Q37214 decision_during_settle_missing` | on e reader of a part with an async settle without during_settle .drop \| .defer | error | 3 context graph | 12.3 | row |
| `Q37215 decision_eeprom_writes_budget_missing` | eeprom write site with no eeprom_writes budget | error | 3 context graph | 24.1, 27.1 | row |
| `Q37216 decision_cross_core_spin_bound_missing` | cross-core lock without a written spin bound on cores > 1 | error | 3 context graph | 21.3 | row |
| `Q37220 duty_not_total` | energy-ledger mode duties omit a firmware mode or do not sum to 100% | error | 3 context graph | 27.1 | row |
| `Q37222 tick_policy_missing` | `tick` states no time policy; write `periodic` or `armed` | error | 3 context graph | 20.4 | row |
| `Q37223 mode_without_watched_task` | mode `<m>`'s `stops [..]` names every watched context; leave one out that runs in `<m>` | error | 3 context graph | 20.6, 21.4 | row |
| `Q37224 decision_unreferenced_part_missing` | `<part>` is on `<bus>`, which the program uses, and is named nowhere; write the policy entry `parts.unused: hold_reset`, `init`, or `leave assumed(..)` | error | 3 context graph | 16.2 | row |
| `Q37225 loaded_part_not_loaded` | the board states `loaded_by: host(<this mcu>)` for `<part>` and no path of the program loads it before its first use | error | 3 context graph | 19.3 | row |
| `Q37226 decision_unloaded_missing` | claim of a loaded part with a `done` signal and no `on .unloaded` reaction | error | 3 context graph | 19.3 | row |
| `Q38001 recursion_in_firmware` | recursion in the firmware profile | error | 3 context graph | 24.2 | row |
| `Q38002 dynamic_stack_in_firmware` | dynamic stack or alloca in the firmware profile | error | 3 context graph | 24.2 | row |
| `Q38003 hidden_alloc` | `<item>` reserves RAM that no declaration sizes; write `<spelling>` | error | 3 context graph | 24.3, 27.4a | row |
| `Q39001 sys_recursion_variant_missing` | recursion without a declared variant (systems profile) | error | 3 context graph | 37 | row |
| `Q39002 sys_indirect_call_unsealed` | indirect call outside its sealed target set | error | 3 context graph | 37 | row |
| `Q39003 sys_cross_domain_reference` | cross-domain reference not through a typed message | error | 3 context graph | 37 | row |
| `Q39004 priv_op_from_unprivileged` | privileged operation from an unprivileged context | error, emitted from v1 | 3 context graph | 37 | row |
| `Q39101 plain_access_race` | plain access to an object another context can reach, with neither lock nor ownership shown | error | 3 context graph | 41.5 | row |
