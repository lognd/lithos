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
| `Q31105 read_without_eos` | `<channel>` is converted at `<event>`; read it in the task that `<converter>.eos` starts | error | 3 context graph | 12.1 | row |
| `Q31301 stream_element_layout_mismatch` | `<ring>` holds <type>, `<register>` gives <type>, or: a part of <n> does not hold <k> inputs equally often | error | 3 context graph | 22.2 | row |
| `Q32201 storage_write_rate_over_budget` | persistent write rate exceeds wear budget | error | 3 context graph | 25, 27.1 | row |
| `Q32202 storage_write_not_persisted` | write may not be persisted | error, emitted from v1 | 3 context graph | 25 | row |
| `Q33101 handle_unclocked_access` | access on an unclocked handle | error | 3 context graph | 19.1 | row |
| `Q33102 rail_off_access` | access to a part before its rail is on | error | 3 context graph | 12.4, 16.2 | row |
| `Q33103 reg_gated_clock_not_held` | register gated_by a clock the handle lacks | error | 3 context graph | 17.1, 19.1 | row |
| `Q33104 clock_change_live_handle` | clock change with a live dependent handle | error | 3 context graph | 19.1 | row |
| `Q33105 power_transition_live_handle` | power transition with a live dependent handle | error | 3 context graph | 19.1, 31 | row |
| `Q33106 heartbeat_outside_watchdog` | heartbeat net `<net>` written outside the `watchdog` line | error | 3 context graph | 21.4 | B |
| `Q33107 alive_before_validation` | `alive` reachable on a path where the input payload was rejected | error | 3 context graph | 21.4 | A |
| `Q33108 watchdog_time_unreachable` | no load of `<watchdog>` fits `every <d> window <p>`: `<every one ends too early \| the window of every one opens too late>`; `<the nearest d or p that fits>` | error | 3 context graph | 21.4 | row |
| `Q33109 sleep_loses_live_storage` | `<item>` is in `<region>`, which mode `<m>` does not retain, and is live across `<site>`; write `#[place(retained)]` or sleep in a mode that retains `<region>` | error | 3 context graph | 21.1, 24.1a | row |
| `Q33110 region_requires_unmet` | `<item>` is in `<region>`, which requires `<c>`; `<c>` is not established on this path; take `<c>` first | error | 3 context graph | 24.1a | row |
| `Q33301 source_bound_twice` | `<source>` starts `<other>` already, line `<l>` | error | 3 context graph | 22.2 | row |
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
| `Q34001 effect_waits_in_interrupt` | `<call>` `<waits \| holds the bus of <part>>`, and a handler does neither; signal an event here and let a task do it | error | 3 context graph | 15.1, 20.2 | row |
| `Q34002 effect_spins_in_interrupt` | spins in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34003 effect_allocs_in_interrupt` | allocs in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34004 effect_sleeps_in_interrupt` | sleeps in an interrupt context | error | 3 context graph | 15.1, 20.2 | row |
| `Q34006 effect_waits_in_lock` | `<call>` `<waits \| holds the bus of <part>>`, and neither may stand in a lock; do it in front of the lock and store the value inside | error | 3 context graph | 15.1, 21.1 | row |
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
| `Q34030 context_class_not_admitted` | `<handler>` is started by an arrow and by nothing else | error | 3 context graph | 15.1 | row |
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
| `Q34123 error_dropped` | `catch {}` over `T!E`, or an arm of a `match` over `T!E` or `?T!E` that takes an error and does nothing (`error(e) => {}`, `error.Name => {}`, `_ => {}`), in a periodic or interrupt context drops the error and keeps running; a written `catch return`, or an arm that returns, is accepted (decision N14-Q176) | error | 3 context graph | 23.1 | row |
| `Q34124 hold_without_recovery` | `hold` on a bus whose driver has no `recovery` clause | error | 3 context graph | 12.3 | row |
| `Q34125 fifo_on_prioritised_bus` | plain FIFO queue in front of a prioritised bus (CAN arbitration) instead of a keyed `queue .. by` | error | 3 context graph | 12.3 | row |
| `Q34134 shared_rmw_split` | `x.write(e)` with `e` data-dependent on `x.read()` in one release, outside one `lock x`, while another context writes `x`: an update can be lost between the two locks; write `lock x { x = f(x); }` (decision N14-Q174) | error | 3 context graph | 21.1 | row |
| `Q34135 lock_in_lock` | `<y>` is locked inside the lock of `<x>`; write `lock (<x>, <y>) { .. }` | error | 3 context graph | [1.0, page 11](../../../1.0/11_sharing_and_waiting.md) | row |
| `Q34136 aged_object_locked` | `<x>` has an age, and inside a lock nobody asks for it; use `<x>.get()` and `<x>.set(..)` | error | 3 context graph | [1.0, page 13](../../../1.0/13_watchdog_and_age.md) | row |
| `Q34201 await_lost_wake` | flag checked then its pulse awaited (lost wake) | error | 3 context graph | 21.1 | row |
| `Q34202 settle_gated_reader_reenable` | on e reader gated by a settle whose source the reader must re-enable | error | 3 context graph | 12.3 | row |
| `Q34203 loop_without_bound` | nothing says how often this loop runs at most; write `bound <n>` | error | 3 context graph | 21.3 | row |
| `Q34205 loop_unbounded_in_hold` | unbounded loop in a hold body | error | 3 context graph | 21.1, 21.3 | row |
| `Q34206 loop_unbounded_in_atomic` | unbounded loop in an atomic body | error | 3 context graph | 21.1 | row |
| `Q34207 condition_without_limit` | nothing ends this wait if `<condition>` never becomes true; write `within <d>` | error | 3 context graph | 21.1, 21.3 | row |
| `Q34208 wait_without_limit` | nothing ends this wait if `<event or operation>` never comes; write `within <d>` | error | 3 context graph | 21.1 | row |
| `Q34209 settle_gated_source_unclassifiable` | on e source under an async settle neither free-running nor reader-sustained | error | 3 context graph | 12.3 | row |
| `Q34211 wait_cycle_not_token_ring` | untimed wait on a wait cycle that is not a token ring | error | 3 context graph | 21.1 | row |
| `Q34212 sleep_until_writer_below_sleeper` | sleep_until whose cond has a writer other than the sleeper at or below its level | error | 3 context graph | 21.1 | row |
| `Q34214 await_cond_reads_no_shared` | no other context can change `<condition>`, for no shared object stands in it | error | 3 context graph | 21.1 | row |
| `Q34215 event_used_twice` | `<x>` `<wakes <other> already, line <l> \| starts this task>`, and one signal has one use; signal an event for each, or let them wait for a condition | error | 3 context graph | 21.1 | row |
| `Q34216 wait_wake_action_guarded` | untimed wait whose every remaining waker wake action is guarded | error | 3 context graph | 21.1 | row |
| `Q34217 wait_waker_exit_skips_action` | untimed wait whose every remaining waker release has an exit path that skips its action | error | 3 context graph | 21.1 | row |
| `Q34218 await_cond_source_not_shared` | nobody looks at this wait when `<pin, register, now() or object with an age>` changes; write `<poll_until(<condition>, every: <p>) \| sleep(<d>), or within <d> behind the wait>` | error | 3 context graph | 21.1 | row |
| `Q34219 await_cond_only_waiter_writes` | await c cond whose objects only the waiter writes | error | 3 context graph | 21.1 | row |
| `Q34220 wait_no_wake_action` | no other context signals `<x>` again and again: `<nobody does \| <who> does it once, line <l> \| <who> waits first for <y>, line <l>, and only this wait leads there>`; `<signal it in another context \| signal it in each round, or wait for a shared object that nobody else changes \| let a third context begin, or signal in front of the wait and write within <d> at it>` | error | 3 context graph | 21.1 | row |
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
| `Q34240 background_never_suspends` | a way through `<task>` has no wait, line `<l>`, so no other background task gets its turn | error | 3 context graph | 20.1 | row |
| `Q34241 event_coalescing_undeclared` | event whose signals can outpace its waiter, not declared coalesce | error | 3 context graph | 21.1 | row |
| `Q34242 continue_outside_loop` | there is no loop around this `<break \| continue>` | error | 3 context graph | 21.3 | row |
| `Q34243 wait_cycle_timeouts_only` | wait cycle broken only by within timeouts, no token and no waiver | error | 3 context graph | 21.1 | row |
| `Q34244 settle_drop_on_sustained_source` | during_settle .drop on a level or reader-sustained trigger | error | 3 context graph | 12.3 | row |
| `Q34245 loop_bound_hit_unhandled` | after `<n>` rounds this loop ends, finished or not, and nobody would see it; write `orelse { .. }` behind it | error | 3 context graph | 21.3 | B |
| `Q34247 waker_stopped_by_mode` | untimed wait whose every remaining waker context can be stopped by a mode that releases the waiter | error | 3 context graph | 21.1 | row |
| `Q34248 limit_too_short` | what goes on to its end under this limit can take `<t>`, and the limit is `<d>`: `<the operations and cleanups with their times>` | error | 3 context graph | [1.0, page 11](../../../1.0/11_sharing_and_waiting.md) | row |
| `Q34249 await_cond_has_effect` | `<call>` changes `<x>`, and a condition is looked at many times; wait for `<x>` without it, and take the value behind the wait | error | 3 context graph | [1.0, page 11](../../../1.0/11_sharing_and_waiting.md) | row |
| `Q34250 await_event_not_alone` | `<e>` is an event, and it stands alone in an `await`: a condition is looked at, an event is taken; let who changes `<the rest>` signal `<e>` too, or write `poll_until(<condition>, every: <p>)` | error | 3 context graph | [1.0, page 11](../../../1.0/11_sharing_and_waiting.md) | row |
| `Q34301 watch_time_too_short` | `<task>` can go `<t>` without a sign of life, `<its bound \| the sleeps of one round>`, and `within` says `<d>` | error | 3 context graph | 21.4 | row |
| `Q34302 wdt_window_below_restart_gap` | alive bound shorter than the gap across a restart | error | 3 context graph | 21.4, 23.3 | row |
| `Q34303 task_watched_twice` | context named by two `watch` entries | error | 3 context graph | 21.4 | row |
| `Q34304 watchdog_kick_in_program` | a kick here shows that this line runs, and nothing about the tasks; write `watch <task>;` in the `watchdog` block | error | 3 context graph | 21.4 | row |
| `Q34306 wdt_task_sleeps_past_window` | listed task sleeps past d in a mode where the watchdog runs | error | 3 context graph | 21.4 | row |
| `Q34307 watchdog_runs_unnamed` | `<watchdog>` runs from the reset on, and nobody kicks it; name it in a `watchdog` block | error | 3 context graph | 21.4 | row |
| `Q34308 startup_too_long` | the start can take `<t>`, and `startup` says `<d>`; the longest step is `<step>` with `<s>` | error | 3 context graph | 21.4 | row |
| `Q34309 wdt_kick_window_early` | watchdog kick could land early by clock tolerance | error | 3 context graph | 21.4 | row |
| `Q34310 wdt_window_no_max_interarrival` | written alive bound (`watch t within d`) on a task with no derived maximum inter-arrival | error | 3 context graph | 21.4 | row |
| `Q34311 watch_time_missing` | nothing says how often `<task>` runs at least; write `watch <task> within <d> assumed("..", expires: ..);` | error | 3 context graph | 21.4 | row |
| `Q34312 wdt_event_window_below_deferral_gap` | listed on e task written window below its post-deferral gap | error | 3 context graph | 21.4 | row |
| `Q34313 wdt_window_below_errored_gap` | alive bound below (n + 1) * T + J + R under `alive: false` | error | 3 context graph | 21.4 | row |
| `Q34401 runtime_entry_missing` | `<construct>` in `<context>` needs `<entry>` (service `<n>` `<name>`: `<what it takes>`; candidates `<resources>`; or `<listed alternatives>`) | error | 3 context graph | 20.4 | row |
| `Q34402 runtime_entry_unused` | runtime entry <k> is declared and not needed; delete it | error | 3 context graph | 20.4 | row |
| `Q34403 runtime_dispatch_short` | dispatcher vectors fewer than derived levels | error | 3 context graph | 20.1, 20.4 | row |
| `Q34404 float_unit_missing` | `f32` needs a unit for floating point, and `<part>` has none; write `fixed<i32, frac: <n>>` | error | 3 context graph | 20.4 | row |
| `Q34405 priority_constraints_cycle` | priority constraints unsatisfiable | error | 3 context graph | 20.1 | row |
| `Q34407 ceiling_unenforceable` | lock ceiling the architecture's `masking` cannot raise without masking a vector that has no enable bit; fix-it names the vector to move (never widened to a global mask) | error | 3 context graph | 21.1 | row |
| `Q34408 atomic_unsupported` | `lockfree` read-modify-write reachable from two cores on an architecture with `atomic_rmw: none`; use `shared` with `lock` | error, emitted from v1 | 3 context graph | 21.1 | row |
| `Q34414 transition_over_budget` | mode transition latency `L` above `budget { transition: d }` | error | 3 context graph | 20.6, 27.1 | row |
| `Q34416 budget_energy_literal` | `budget { energy: .. }` written as a literal instead of the board port's `capacity` | error | 3 context graph | 27.1 | row |
| `Q34421 idle_mode_stops_source` | in `<sleep>` `<what>` stands still, which `<who>` needs; `<another sleep, or another timer that runs in it>` | error | 3 context graph | 20.4 | row |
| `Q34423 timing_counter_absent` | `timing: measured` on `<arch>` has no cycle counter and no timer to measure with; write `measure_timer: board.<timer>` | error | 3 context graph | 28.4 | row |
| `Q34424 runtime_service_unplaceable` | `<construct>` needs `<service>` and no `<resource class>` is free (`<who holds each>`); free one, or `<listed alternatives>` | error | 3 context graph | 20.0 | row |
| `Q34425 mode_entry_count` | `<n>` modes have the word `entry`, and the program begins in one; `<the modes>` | error | 3 context graph | 20.6 | row |
| `Q34426 mode_power_missing` | mode `<m>` binds no power mode (`case pm.<p>`) and the program writes `budget.duty` or an `energy` claim; add `case pm.<p>` (for the implicit mode `run`: declare the modes) | error | 3 context graph | 20.6 | row |
| `Q34427 tick_timer_not_compare` | `<timer>` has no compare channel; armed needs one (candidates `<list>`), or write periodic | error | 3 context graph | 20.4 | row |
| `Q34428 stall_read_faults` | `<context>` reads `<item>` in `<region>`, which faults while `<site>` programs it; place it in a region the site does not stall (`<candidates>`), or list it in `stops [..]` of the modes that run `<site>` (20.6; not offered for a `background` context, a handler whose source has no `enables` field, or, in the `safe` mode, a holder of a bridge channel, CANON K37 (d)), or put the site in `atomic { }` | error | 3 context graph | 21.3, 24.1a | row |
| `Q34429 runtime_cache_required` | `<cache>` cannot be disabled on `<part>` (`can_disable: false`); list it in `runtime { cache: }` | error | 3 context graph | 20.4 | row |
| `Q34430 stall_starves_dma` | stream `<stream>` reads or writes `<item>` in `<region>`, which `<site>` stalls for `<d>`; place the buffer in a region the site does not stall, or write its arrow in `stops [..]` of the modes that run `<site>` (20.6) | error | 3 context graph | 21.3, 24.1a | row |
| `Q34431 tick_timer_unfit` | `<timer>` has no interrupt for its period; `<those that have one and are free>` have | error | 3 context graph | 20.4 | row |
| `Q34432 tick_policy_cannot_release` | `<construct>` in `<context>` needs a tick with a vector; `tick:` is `<polled or busy>`; write `periodic` or `armed` on `<candidates>` (`periodic` alone for an arrival check, 21.3), or, for a task, run `<context>` as `background` | error, emitted from v0.5 | 3 context graph | 20.4 | row |
| `Q34433 polled_count_wrap_unobserved` | the longest gap between reads of `<counter>` during `<wait>` is `<g>`, not below its wrap period `<w>`; write a slower `at`, or shorten `<the longest segment>` | error, emitted from v0.5 | 3 context graph | 20.4 | row |
| `Q34434 monotonic_clock_unavailable` | `now()` needs the ordered 64-bit clock; `<tick>` is `<n>` bits with no vector; write `periodic` or `armed`, or compare `Instant` values with `before` and `after` | error, emitted from v0.5 | 3 context graph | 13.1, 20.4 | row |
| `Q34435 background_cannot_stop` | `<task>` is in the background and runs in every mode; delete it from `stops` of `<mode>` | error | 3 context graph | 20.6 | row |
| `Q34436 mode_case_duplicate` | a second `case` of one axis on mode `<m>`, or a `case` of a claimed (not program-set) axis on a mode other than `entry` | error | 3 context graph | 20.6 | row |
| `Q34437 mode_case_missing` | the program binds `.program` axis `<a>` and mode `<m>` names no point of it | error | 3 context graph | 20.6 | row |
| `Q34438 handle_live_in_foreign_case` | `<handle>` on `<bus>` is live in mode `<m>`, whose point `<axis>.<point>` gives the bus to `<part>`; write its holder in `stops [..]` there and release the handle | error | 3 context graph | 20.6 | row |
| `Q34439 mode_entry_in_background` | `<x>` belongs to `<task>` in the background, which does not begin anew when a mode does; give the task a period, or fill `<x>` in its body behind an event of its own | error | 3 context graph | [1.0, page 10b](../../../1.0/10b_modes_and_sleep.md) | row |
| `Q34501 rta_deadline_miss` | `<context>` can end <t> after it is due, its deadline is <d>; the note names the three largest terms: <t> `<who>` (<n> releases of <t>), <t> its own work, <t> its waits, <t> the lock `<x>` in `<who>`, <t> the transaction on `<bus or memory>` in `<who>`, <t> waking up. Where it is more than the period: `<context>` does not end before it is due again: <t> of work fall into <period> | error | 3 context graph | 21.3 | row |
| `Q34502 rta_deadline_miss_under_constraint` | deadline missed because of a written priority constraint | error | 3 context graph | 20.1, 21.3 | row |
| `Q34503 hold_wall_clock_exceeds_within` | hold wall-clock bound exceeds its within d | error | 3 context graph | 21.1, 21.3 | row |
| `Q34504 deadline_exceeds_period` | the deadline `<d>` is longer than the <period, least spacing, or time from the last result to the next event> `<t>` | error | 3 context graph | 20.1, 21.3 | row |
| `Q34505 timing_supervisor_not_converge` | restart supervisor row does not converge | error | 3 context graph | 21.3, 23.3 | row |
| `Q34506 rta_deferred_release_lag_exceeds_d` | deferred release (past an async settle) with D < R + L: lag exceeds the deadline | error | 3 context graph | 12.3 | row |
| `Q34511 ring_deadline_too_long` | a release of `<task>` may last `<deadline>`, and `<P - L>` after its event the hardware writes into its part again <; no deadline holds, make the ring longer> | error | 3 context graph | 19 | row |
| `Q34512 bus_pause_too_long` | `<part>` starts anew when the clock of `<bus>` is low for <timeout>, and the contexts above <ceiling> can hold a transaction up for <time>: <the rows with their shares> | error | 3 context graph | [1.0, page 9b](../../../1.0/09b_ports_and_buses.md) | row |
| `Q34601 timing_lock_body_unbounded` | lock body without a bound under a non-static posture | error | 3 context graph | 21.1, 21.3 | row |
| `Q34602 timing_hold_within_missing` | user hold without within d under a non-static posture | error | 3 context graph | 21.1 | row |
| `Q34603 timing_background_hold_budget_missing` | background hold without budget | error | 3 context graph | 21.1 | row |
| `Q34604 timing_atomic_body_unbounded` | atomic body without a bound | error | 3 context graph | 21.1 | row |
| `Q34605 instruction_time_missing` | the file of `<core>` has no time for `<instruction>`, which stands on a way through `<context, section or driver>` | error | 3 context graph | 20.2, 21.3 | row |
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
| `Q34706 task_on_error_missing` | `<task>` can end with `<the errors by name>`, and its run line does not say what happens then | error | 3 context graph | 20.1, 23 | row |
| `Q34707 error_escapes` | `error.<X>` would leave `<task or handler>`, and no run line counts it there; answer it in the body | error | 3 context graph | 20.2, 23 | row |
| `Q34708 consecutive_missing` | `<task>` could <fail in every release \| stay open while `<mode>` waits to stop it>, and nothing would notice; write `consecutive: <n>, then: panic` | error | 3 context graph | 20.1 | row |
| `Q34709 on_error_count_store_mode_not_sat` | on .error -> count(c) counter with a store mode other than sat | error | 3 context graph | 20.1 | row |
| `Q34710 on_error_count_store_mode_missing` | `<c>` counts errors and would begin again at 0 behind its greatest value; write `shared <c>: <T> sat = 0;` | error | 3 context graph | 20.1 | row |
| `Q34711 restart_without_isolation` | isolation .mpu on a part with no MPU; delete the clause (an unfenced restart rests on the ownership proof, 23.3) | error, emitted from v0.5 | 3 context graph | 23.3 | row |
| `Q34712 edge_spacing_missing` | nothing says how often `<source>` comes at most; write `every >= <d>` on the arrow, the time for which it bounces | error | 3 context graph | 21 | A |
| `Q34713 storm_stamp_unavailable` | `on .storm` of `<source>` has no stamp: `<cause>`; `<remedy>` (the causes, the order they are tested in and the remedy of each are in 21.3; a capture-count or `armed` stamp is v1) | error | 3 context graph | 21 | row |
| `Q34714 overrun_skip_not_commit_group` | `on .overrun -> skip_release(..)` on a handler with an actuator write outside one commit group or one `std.pwm3` bundle write | error | 3 context graph | 20.2 | row |
| `Q34716 fire_without_await` | `<sq>` is armed in line `<l>`, and no event is awaited that was cleared behind it, on the way over line `<m>`; write `<go>.clear();` and `await <go> within ..` | error | 3 context graph | 19.4 | row |
| `Q34717 one_shot_armed_outside_mode` | `<task>` arms `<channel>` and runs in `<mode>` too, which has no `arms [<channel>]`; let that mode stop it | error | 3 context graph | 19.4, 20.6 | row |
| `Q34801 age_too_short` | `<x>` is given for `<N ticks>` at most, and the next value can come after `<the period of its task and its longest response>`; write at least `age ..=<d>` | error | 3 context graph | 21.5 | row |
| `Q34803 self_arm_below_min_interval` | self-armed timer re-armed below every >= d | error | 3 context graph | 20.1, 13.1 | row |
| `Q34804 interarrival_unknown_self_armed` | inter-arrival unknown: self-armed vector | error | 3 context graph | 20.1 | row |
| `Q34806 interarrival_unknown_level_source` | inter-arrival unknown: level source | error | 3 context graph | 22.3 | row |
| `Q34807 remask_below_spacing` | remask shorter than the level source's spacing | error | 3 context graph | 22.3 | row |
| `Q34808 period_not_whole_ticks` | `every <d>` is no whole number of ticks of `<t>`; the nearest are `<a>` and `<b>` | error | 3 context graph | 13.1, 20.1 | row |
| `Q34809 sensor_rate_below_reader` | `<task>` reads `<part>` every <period>, and the part measures every <longest>: most reads would give `none` | error | 3 context graph | 12.3 | row |
| `Q34810 spacing_loses_data` | `every >= <d>` closes `<source>` for that time, and what it receives meanwhile is lost; delete it | error | 3 context graph | 20.1 | row |
| `Q34811 rate_enforced_count_unproved` | count fed by a rate-enforced source with no assumed(because:) | error | 3 context graph | 20.1 | row |
| `Q34812 interarrival_spawner_rate_unknown` | spawner with no derived rate | error | 3 context graph | 20.1 | row |
| `Q34813 arm_at_below_min_interval_event` | on e row reader-sustained arm_at(x) with x - e.at not provably >= T | error | 3 context graph | 12.3 | row |
| `Q34815 event_rate_unbounded` | external-edge or event-domain `source` (`domain angle(..)`) without `rate` | error | 3 context graph | 13, 21.3 | B |
| `Q34818 source_lost_unhandled` | `source` whose `rate` band has a lower end and no `on .lost` reaction | error | 3 context graph | 20.1 | row |
| `Q34819 angle_exceeds_mark_pitch` | `at angle a` on a source with no gap and `a` not below `360deg / marks` | error | 3 context graph | 20.1 | row |
| `Q37101 fact_abort_sequence_missing` | in-flight IP operation without an abort sequence (surviving fault) | error | 3 context graph | 23.3 | row |
| `Q37201 budget_missing` | `<context>` has no budget; the compiler counts up to `<t>`: write `budget <t, rounded up>` | error | 3 context graph | 20.1, 27.5 | row |
| `Q37202 watchdog_missing` | `<task>` is an `every` or `on e` task, or a vector whose source has a stated period (21.4), and the program has no `watchdog` line; write `watchdog <watchdog> .. { watch ..; }` (the kick rides `<tick or task>`), or `<listed alternatives>` | error | 3 context graph | 21.4 | B |
| `Q37203 reset_cause_unread` | reset cause never decided; write `let cause = board.reset_cause;` (pass `&cause` to a context that prints or logs it) | error | 3 context graph | 16.2 | row |
| `Q37204 decision_fault_restart_escalate_missing` | bare on .fault -> restart without escalation | error | 3 context graph | 20.1, 23.3 | row |
| `Q37205 decision_error_restart_escalate_missing` | bare on .error -> restart without escalation | error | 3 context graph | 20.1, 23.3 | row |
| `Q37206 decision_on_init_error_missing` | on .init_error undecided | error | 3 context graph | 12.3 | row |
| `Q37207 decision_remask_missing` | remask undecided on a level source with a condition member | error | 3 context graph | 22.3 | row |
| `Q37208 decision_alive_on_error_missing` | watched task with non-empty E under on .error -> ignore/count without `alive: true \| false` in the action | error | 3 context graph | 20.1, 21.4 | row |
| `Q37209 decision_task_deadline_missing` | periodic run line without deadline while policy.task.deadline is unset | error | 3 context graph | 20.1, 27.5 | row |
| `Q37210 task_not_watched` | task `<c>` (an `every` or `on e` task), or a vector `<c>` whose source has a period the program states and whose handler releases no watched task, is named by no `watch` of the program's `watchdog` line under `supervision.watchdog: required`; a handler is watched only by its arrow's `as name` (21.4) (a program without the line is `Q37202 watchdog_missing`) | error | 3 context graph | 21.4 | row |
| `Q37212 decision_level_retries_missing` | level source while policy.input.level_retries is unset | error | 3 context graph | 22.3, 27.5 | row |
| `Q37213 decision_remask_bus_retries_missing` | level source with a remask member while policy.input.remask_bus_retries is unset | error | 3 context graph | 22.3, 27.5 | row |
| `Q37214 decision_during_settle_missing` | on e reader of a part with an async settle without during_settle .drop \| .defer | error | 3 context graph | 12.3 | row |
| `Q37215 decision_eeprom_writes_budget_missing` | eeprom write site with no eeprom_writes budget | error | 3 context graph | 24.1, 27.1 | row |
| `Q37216 decision_cross_core_spin_bound_missing` | cross-core lock without a written spin bound on cores > 1 | error | 3 context graph | 21.3 | row |
| `Q37220 duty_not_total` | energy-ledger mode duties omit a firmware mode or do not sum to 100% | error | 3 context graph | 27.1 | row |
| `Q37222 tick_policy_missing` | `tick` states no time policy; write `periodic` or `armed` | error | 3 context graph | 20.4 | row |
| `Q37223 mode_without_watched_task` | in `<mode>` no task runs that the watchdog watches | error | 3 context graph | 20.6, 21.4 | row |
| `Q37224 decision_unreferenced_part_missing` | `<part>` is on `<bus>`, which the program uses, and is named nowhere; write the policy entry `parts.unused: hold_reset`, `init`, or `leave assumed(..)` | error | 3 context graph | 16.2 | row |
| `Q37225 loaded_part_not_loaded` | the board states `loaded_by: host(<this mcu>)` for `<part>` and no path of the program loads it before its first use | error | 3 context graph | 19.3 | row |
| `Q37226 decision_unloaded_missing` | claim of a loaded part with a `done` signal and no `on .unloaded` reaction | error | 3 context graph | 19.3 | row |
| `Q38001 recursion_in_firmware` | `<fn>` calls itself through <path>, so nobody can say how deep the stack gets | error | 3 context graph | 24.2 | row |
| `Q38002 dynamic_stack_in_firmware` | dynamic stack or alloca in the firmware profile | error | 3 context graph | 24.2 | row |
| `Q38003 hidden_alloc` | `<item>` reserves RAM that no declaration sizes; write `<spelling>` | error | 3 context graph | 24.3, 27.4a | row |
| `Q39001 sys_recursion_variant_missing` | recursion without a declared variant (systems profile) | error | 3 context graph | 37 | row |
| `Q39002 sys_indirect_call_unsealed` | indirect call outside its sealed target set | error | 3 context graph | 37 | row |
| `Q39003 sys_cross_domain_reference` | cross-domain reference not through a typed message | error | 3 context graph | 37 | row |
| `Q39004 priv_op_from_unprivileged` | privileged operation from an unprivileged context | error, emitted from v1 | 3 context graph | 37 | row |
| `Q39101 plain_access_race` | plain access to an object another context can reach, with neither lock nor ownership shown | error | 3 context graph | 41.5 | row |
