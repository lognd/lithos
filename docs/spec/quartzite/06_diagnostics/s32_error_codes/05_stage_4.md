# 32. Error codes -- stage 4

Status: current

**Stage 4.** Layer: stage 4, QMIR (linearity, typestate, claims, DMA buffers, refinement, release relation, secrets, kernel objects). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q40001 tier_obligation_not_in_tier` | proof obligation outside tier (e.g. refinement) | error | 4 QMIR | 0.5, 3.1 | row |
| `Q41201 snapshot_incoherent_refinement` | refinement across members of an incoherent snapshot group | error | 4 QMIR | 17.2 | row |
| `Q43001 claimed_twice` | <r> claimed twice (first claim at <site>); use the first handle, or `release` it before the second claim | error | 4 QMIR | 19.1 | row |
| `Q43002 resource_consumed_by_runtime` | `<r>` belongs to the runtime, entry `<entry>`; free are `<those that would do>` | error | 4 QMIR | 20.3, 20.4 | row |
| `Q43003 resource_complementary_pair_split` | complementary pair claimed separately | error | 4 QMIR | 5.1 | row |
| `Q43004 sensor_shared_by_two_contexts` | one sensor wanted by two contexts | error | 4 QMIR | 12.1 | row |
| `Q43005 linear_value_used_twice` | linear value used more than once | error | 4 QMIR | 19.1 | row |
| `Q43006 static_lent_twice` | `<x>` stands here under two names, `<a>` and `<b>`, and one of them can change it; hand it over once | error | 4 QMIR | 20.1 | row |
| `Q43007 handle_not_given_back` | `<t>` is still there, in <states>, when this block is left | error | 4 QMIR | 19.1 | row |
| `Q43008 linear_value_live_across_try` | `<t>` is still there, in <states>, when this `try` leaves | error | 4 QMIR | 19.1, 23.2 | row |
| `Q43009 linear_value_live_across_wait` | `<t>` is still there, in <states>, when this wait is stopped | error | 4 QMIR | 19.1 | row |
| `Q43012 state_unassigned_in_init` | linear `static` item not assigned on every path of its `init` | error | 4 QMIR | 10.2 | row |
| `Q43013 lend_unreachable` | lend of a buffer outside a DMA-reachable region, or in an `incoherent` region with no cache-maintenance operation | error | 4 QMIR | 19.1 | row |
| `Q43014 retained_lent` | `<name>` is `retained` and cannot be lent with `&mut`: nobody would renew its check word; let the function give the new value back, `<name> = <fn>(<name>);` | error | 4 QMIR | 25.2 | row |
| `Q43015 dead_time_missing` | PWM channel claim with `out_n:` and no `dead_time:` | error | 4 QMIR | 5.1, 19.1 | B |
| `Q43016 rate_unreachable` | no representable PWM frequency of timer `<t>` inside `at: <interval>` | error | 4 QMIR | 19.1 | B |
| `Q43017 dead_time_unrepresentable` | no representable dead time inside `dead_time: <interval>` | error | 4 QMIR | 19.1 | B |
| `Q43018 sample_time_too_long` | ADC claim `min_sample_time:` not one of the facet's `t_sample_options` | error | 4 QMIR | 12, 19.1 | B |
| `Q43019 one_shot_as_output` | `<net>` is the `<arm or fire>` switch of `<channel>`; claim the channel, `board.<channel>.claim()` | error | 4 QMIR | 19.4 | row |
| `Q43021 claim_not_at_top_level` | `board.<path>.claim` in `<fn>` would run at every call: a claim stands at the top level | error | 4 QMIR | [1.0, page 7](../../1.0/07_handles.md) | row |
| `Q43022 outputs_never_enabled` | the outputs of `<timer>` stay off until `enable()`, and no line of the program calls it | error | 4 QMIR | [1.0, page 9c](../../1.0/09c_bridges_steps_encoders.md) | row |
| `Q43101 handle_op_wrong_typestate` | `<operation>` wants `<f>` in <states>; here it <is or may be> in <states> | error | 4 QMIR | 19.1 | row |
| `Q43102 part_used_before_init` | part used before its init completes | error | 4 QMIR | 12.3 | row |
| `Q43103 typestate_exit_state_mismatch` | `<fn>` leaves `<f>` <states or gone> on <ways out>, promised is <states> | error | 4 QMIR | 19.1 | row |
| `Q43104 exit_state_unspecified` | the header of `<fn>` does not say how it leaves `<f>` on <ways out>: write `on <ways out> -> ..` | error | 4 QMIR | [1.0, page 7](../../1.0/07_handles.md) | row |
| `Q43105 another_handle_in_name` | `<t>` stands for <handle> in the whole body, and this is <handle>: give it a name of its own | error | 4 QMIR | [1.0, page 7](../../1.0/07_handles.md) | row |
| `Q43201 dma_buffer_not_plain_bit` | `<T>` is no plain data, so the copy hardware cannot write it; it takes `u8`, `u16`, `u32`, their signed forms and arrays and layouts of them | error | 4 QMIR | 19.2 | row |
| `Q43202 dma_buffer_region_not_dma` | `buf is in sram1; bdma (serving lpuart1.rxd) reaches only sram4; place it there: #[place(sram4)]` | error | 4 QMIR | 19.2 | row |
| `Q43203 dma_buffer_cacheable` | DMA buffer in a cacheable region without fencing | error | 4 QMIR | 19.2 | row |
| `Q43204 dma_buffer_in_stack_frame` | the hardware works in a `static` array or in memory that came as a parameter, and `<buf>` is neither | error | 4 QMIR | 19.2 | row |
| `Q43205 dma_half_not_frame_aligned` | DMA half not frame-aligned | error | 4 QMIR | 19.2 | row |
| `Q43206 stream_element_not_plain_bit` | stream element not plain-bit | error | 4 QMIR | 22.2 | row |
| `Q43207 dma_buffer_device_owned` | read of a streaming DMA buffer while DeviceOwned | error | 4 QMIR | 41.9 | row |
| `Q43301 level_task_member_uncleared` | level-source task leaves a found-set member uncleared | error | 4 QMIR | 22.3 | row |
| `Q43302 handler_returns_flag_set` | handler can return with an observed enabled flag still set | error | 4 QMIR | 20.2 | row |
| `Q44101 shared_refinement_outside_lock` | refinement of a shared value outside its lock | error | 4 QMIR | 3.1, 21.1 | row |
| `Q44102 shared_copy_out` | copy of a `shared` value out of its lock for a type that is not plain data | error | 4 QMIR | 21.1 | row |
| `Q44201 reader_sustained_exit_no_rearm` | reader-sustained release has an exit path (error exits included) that does not perform the reader action | error | 4 QMIR | 12.3 | row |
| `Q44301 refines_counterexample` | counterexample to `impl <program> refines <model>` on observable `<o>` | error, emitted from v0.5 | 4 QMIR | 35 | C (v0.5) |
| `Q44302 release_eps_breach` | release image differs from the host build by more than the `<eps>` terms allow | error | 4 QMIR | 39 | B |
| `Q44303 model_mode_unreachable` | model mode `<m>` unreachable in `impl <program> refines <model>` | error, emitted from v0.5 | 4 QMIR | 35 | C (v0.5) |
| `Q44801 age_across_snapshots` | Instant difference across different snapshots | error | 4 QMIR | 13.1, 21.5 | row |
| `Q44802 age_across_reset` | `.rebase(..)` of a retained `Instant` across a reset epoch | error | 4 QMIR | 25 | A |
| `Q45201 noreturn_fn_returns` | return in a fn declared -> noreturn | error | 4 QMIR | 3.0 | row |
| `Q45202 noreturn_fn_path_completes` | path of a -> noreturn fn that can complete | error | 4 QMIR | 3.0 | row |
| `Q45301 divisor_may_be_zero` | divisor interval may contain zero; stage 4, reported only after a clean stage 2; a division word divisor that may be zero | error | 4 QMIR | 3.2 | row |
| `Q45302 index_may_be_out_of_range` | index `<i>` is `<lo>..=<hi>`, not inside `0..<n>` of `<a>`; prove it (`if i < a.len`), iterate (`for x in a`), or use `a.get(i)` | error | 4 QMIR | 14.0 | row |
| `Q45801 fallible_unconsumed` | `<e>` can be `<none and the errors by name>`, and nobody asks on the way over line `<l>`; take it with `<try, orelse, catch or match>` | error | 4 QMIR | 23.1 | row |
| `Q45802 must_use_field_unread` | must-use field never read on some path | error | 4 QMIR | 2.1, 20.2 | row |
| `Q45901 dispatch_subset_to_wildcard` | subset sent to a wildcard arm (not exhaustive with exact patterns) | error | 4 QMIR | 6.1 | row |
| `Q45902 dispatch_exit_skips_test` | early exit skips a later member test | error | 4 QMIR | 6.1 | row |
| `Q45903 dispatch_member_untested` | dispatch member not tested on some path | error | 4 QMIR | 6.1, 20.2 | row |
| `Q45904 dispatch_second_read` | second read of the status register in one dispatch | error | 4 QMIR | 6.1 | row |
| `Q45905 dispatch_snapshot_escapes` | snapshot escapes the dispatch body | error | 4 QMIR | 6.1 | row |
| `Q45906 dispatch_loop_exit_undispatched` | return/break in for x in f leaves members undispatched | error | 4 QMIR | 6.1 | row |
| `Q45907 dispatch_clear_inside` | program clear of a dispatch member inside its dispatch | error | 4 QMIR | 6.1 | row |
| `Q45908 dispatch_clear_unobserved` | clear of a member the path did not observe (level-source task) | error | 4 QMIR | 20.2, 22.3 | row |
| `Q45909 dispatch_open_set_pattern` | open set pattern | error | 4 QMIR | 6.1 | row |
| `Q45910 errata_rev_uncovered` | part revision in the cuprite part facet not covered by an errata row | error | 4 QMIR | 16.1 | row |
| `Q47201 decision_dma_coherence_missing` | #[place(dma)] on a part offering both a non-cacheable region and fences, no coherent: written | error | 4 QMIR | 19 | row |
| `Q48101 unreachable_unproved` | unreachable the compiler cannot prove, with no unreachable(because:) | error | 4 QMIR | 23.2 | row |
| `Q48501 secret_branch` | branch on a secret | error | 4 QMIR | 26 | row |
| `Q48502 secret_index` | index by a secret | error | 4 QMIR | 26 | row |
| `Q48503 secret_equality` | == on a secret | error | 4 QMIR | 26 | row |
| `Q48504 secret_trap` | trap on a secret | error | 4 QMIR | 26 | row |
| `Q48505 secret_division` | division on a secret | error | 4 QMIR | 26 | row |
| `Q48506 secret_non_ct_op` | non-constant-time operation on a secret | error | 4 QMIR | 26 | row |
| `Q48507 secret_load_not_debug_locked` | secret load not dominated by DebugLocked | error | 4 QMIR | 26 | row |
| `Q48508 secret_copied_out` | secret copied out of secret storage | error | 4 QMIR | 26 | row |
| `Q48509 unverified_used` | unverified value used as verified | error | 4 QMIR | 26 | row |
| `Q48511 unauthenticated_update` | `Slots` with no `anchor` or no `rollback` in a `--release` build | error, emitted from v1 | 4 QMIR | 26 | row |
| `Q48512 rollback_counter_written` | rollback counter, or a flash or OTP write, reachable from a context other than the update path (including any context live in `safe_hold`) | error, emitted from v1 | 4 QMIR | 26 | row |
| `Q48513 secret_to_plain_place` | `secret` value flows into a binding or buffer outside `#[place(secret)]` (a plain copy, a port, a print) | error | 4 QMIR | 26 | row |
| `Q48514 secure_boot_debug_open` | release of a program whose `Slots` has an `anchor` keeps `debug: .open` | error, emitted from v1 | 4 QMIR | 26 | row |
| `Q48515 version_beyond_counter` | image version above the rollback counter's capacity | error, emitted from v1 | 4 QMIR | 26 | row |
| `Q48516 handoff_by_jump` | application image whose `Slots` has an `anchor` exits to an image slot of the same `Slots` | error, emitted from v1 | 4 QMIR | 26 | row |
| `Q48517 secret_variable_time` | variable-time operation on a `secret` value | error | 4 QMIR | 26 | row |
| `Q48518 double_check_missing` | `hardened if` without its redundant double check | error | 4 QMIR | 26 | row |
| `Q48519 image_version_not_increased` | image version `<v>` is not above the locked `<w>`; raise it | error, emitted from v0 | 4 QMIR | 25 | row |
| `Q49001 sys_mmu_maintenance_unproved` | page-table or MPU object mutated with no proved maintenance | error | 4 QMIR | 37 | row |
| `Q49002 arena_value_escapes` | arena value escapes its block | error, emitted from v1 | 4 QMIR | 41 | row |
| `Q49101 dependency_chain_broken` | address or data dependency of a Dep value broken before the dependent access | error | 4 QMIR | 41.5 | row |
| `Q49103 rcu_borrow_escapes_read` | borrow from an rcu_read region outlives it | error | 4 QMIR | 41.7 | row |
| `Q49104 rcu_retired_released_early` | retired RCU object released without its grace period | error | 4 QMIR | 41.7 | row |
| `Q49105 percpu_borrow_escapes` | borrow from a percpu region outlives it | error | 4 QMIR | 41.6 | row |
| `Q49201 intrusive_released_while_linked` | node released while still linked in an intrusive list | error | 4 QMIR | 41.8 | row |
