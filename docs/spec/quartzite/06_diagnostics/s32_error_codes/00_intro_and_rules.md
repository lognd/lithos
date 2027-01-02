# 32. Error codes

Status: current

One code, one failure path: one predicate, one message, one fix, one stage. A code that would list several mechanisms, spellings or error-path kinds under one number is split, one code each; a spelling row of 2.6 with several spellings that need different fixes has one code per spelling. Numbers are `Q<stage><family><seq>` (stage one digit, family two digits, seq two digits) and are allocated, kept stable and retired by CANON K30 ([CANON.md](../../../lithos/registry/CANON.md)): within one edition a code means one thing; a number is never reused for another meaning; the slug is the stable name a waiver cites (`#[allow(<slug>, because: "..", expires: "..")]`, `assumed(<slug>, because: "..", expires: "..")`). A code is always written with its slug, `Q43001 claimed_twice`, in prose, tables, messages and reports; a bare number is a lint error of the handoff text.

This file holds the rules and the codes quartzite emits for another owner; the quartzite codes are one table per stage:

| Stage | Layer | File | Codes |
|---|---|---|---|
| 0 | fact DB | [01_stage_0.md](01_stage_0.md) | 109 |
| 1 | CST/AST | [02_stage_1.md](02_stage_1.md) | 75 |
| 2 | THIR | [03_stage_2/](03_stage_2/00_stage_2.md) | 195 |
| 3 | context graph | [04_stage_3/](04_stage_3/00_stage_3.md) | 246 |
| 4 | QMIR | [05_stage_4.md](05_stage_4.md) | 83 |
| 5 | HAIR | [06_stage_5.md](06_stage_5.md) | 25 |
| 6 | LIR | [07_stage_6.md](07_stage_6.md) | 3 |
| 7 | C emission | -- | 0 |
| 8 | link | [08_stage_8.md](08_stage_8.md) | 25 |
| 9 | binary verifier | [09_stage_9.md](09_stage_9.md) | 6 |

The stage names are the compiler pipeline of section 29 (0 fact DB, 1 CST/AST, 2 THIR, 3 context graph, 4 QMIR, 5 HAIR, 6 LIR, 7 C emission, 8 link, 9 binary verifier); a check lives at the earliest stage where its information exists, and its code carries that stage digit.

## Columns

- **Code**: number and slug. The slug is lower snake case.
- **Message**: the head of the rendered message. The diagnostic prints the primary span, this text with each `<placeholder>` filled from the span (the name, value or bound it refers to), the witness fields the code defines, and a one-line fix (the fix-it the row names, else the one the registry fills from the row's owning section, lithos 4.11 Templates and fix-its). Severity classes and the JSON stream are the ones of `lithos check --format json` (`"v": 1` objects with `severity`).
- **Severity**: `error` refuses the build. `lint (std: report)` and `lint (std: error)` are lints at the level `std.policy` gives them; a program sets a lint's level in `policy { lint.<name>: off | report | error }` (27.5). `error, emitted from v0.5` (or `v1`) is a code whose construct belongs to that tier (Tiers, below); a v0 compiler meets the construct first and reports the tier code of its stage (`Q00001 tier_profile_feature_not_in_tier`, `Q10001 tier_construct_not_in_tier`, `Q20001 type_not_allowed_here`, `Q30001 tier_context_feature_not_in_tier`, `Q40001 tier_obligation_not_in_tier`).
- **Layer**: the emitting stage (above).
- **Sec**: the section that owns the rule. A number (`27.6`) is a section of this specification; a letter (`G.1`) is an appendix.
- **Card**: the conformance case. Every code has a case directory at `conformance/quartzite/<code>_<slug>/`, `full` or a generated stub (lithos 11.11); a full case holds (`refuse/`, `accept/`, `expect.toml`, `card.md`; format and runner rule in [cards/CARDS.md](../../cards/CARDS.md), Case layout and conventions). `A`: the bug-class card of [cards/CARDS.md](../../cards/CARDS.md) Part A is the case's `card.md`. `B`: the three-line card of Part B. `row`: the case's `card.md` is the three-line card built from this row (rule = the Message, the refusing line, the fixing line), written with the case. `C (v0.5)`: the case ships with the tier that emits the code (Part C note); no v0 workspace can emit it.

## Codes downgraded by the bringup profile

`bringup: report` (27.3a): under `#![profile(bringup)]` these codes are emitted at level `report` (and, decisions N14-Q187, N14-Q188, N14-Q198, `Q37209 decision_task_deadline_missing`, `Q27201 decision_adc_rails_missing` and `Q07202 decision_adc_bandwidth_missing` on a `sense` claim with no chain, `Q34401 runtime_entry_missing` where `board.runtime` supplies the entry, and `Q34501 rta_deadline_miss` and `Q34502 rta_deadline_miss_under_constraint` only where the row fits once profile costs below grade `measured` are at their `lo`, each with the default printed): `Q88101 size_budget_exceeded`, `Q88103 helper_call_unbudgeted`, `Q68201 panic_site_over_budget`, `R25104 intermediate_over_budget`, `Q37202 watchdog_missing`, `Q37210 task_not_watched`, `Q37203 reset_cause_unread`, `Q07104 fact_unused_pin_policy_missing`, `Q07216 startup_identity_undecided`, `Q37224 decision_unreferenced_part_missing`, `Q07001 erratum_unhandled`, `Q45910 errata_rev_uncovered`, `T50501 sim_obligation_open`. No other code is affected.

## Tiers

Tiers are v0, v0.5 and v1. A code is emitted from v0 unless its Severity names a later tier (`error, emitted from v0.5` or `error, emitted from v1`; for example `Q22202 storage_non_transactional_store` (v1) and `Q44301 refines_counterexample` (v0.5)). The rows are the list; no second list is kept.

## Codes quartzite emits for another owner

A cross-product code keeps its owner's number and slug (CANON K3); quartzite emits it in the role named. Severity is `error` for each. Layer is the quartzite proving step of that role (the code's stage digit is the owner's).

| Code | Message | Role in which quartzite emits it | Sec | Card |
|---|---|---|---|---|
| `T20202 commit_point_missing` | parameter written from a slower context into a timer or PWM block, or into a faster task, without `commit at <event>` (CANON K25) | writer, stage 2; galena emits it for fabric writers | 13, 20 | A |
| `C53701 current_sampled_early` | the K2 `duty_max` row is refuted: the ADC window at the clamped duty is shorter than settle plus sample plus dead time; note `carrier_mismatch` when the claim's `at:` / `count:` differ from the board's `drive(f_pwm, align)` mode (CANON K2) | CANON K6a commit owner when PWM is an MCU timer | 12 | A |
| `C53702 regen_latency` | the H14 `progress` row is refuted: detect plus clamp latency above the row's bound (CANON K4) | prover of the H14 `progress` row | 12 | A |
| `C53703 dead_time_short` | the K6b dead-time row of bridge `<b>` is refuted by the solved `t_dead_ctl` (CANON K6b) | CANON K6a commit owner when PWM is an MCU timer | 12 | A |
| `C53706 sense_fact_restated` | firmware authors a `sense_chain` fact (`lsb`, `range`, `offset`, `gain_err`, `noise_floor`, `bw`, `latency`, `t_valid`, `map`, `rails`, `terms`) of a chain it reads | reader of the chain (CANON K3) | 12 | B |
| `C53807 panic_path_slow` | CU-B2 row 1 `hard_fault` refuted: the generated panic prologue's break bound exceeds the row's bound, or a bridge-channel holder's run line, arrow or `safe` mode lets it stop or pause with its timer unbroken (CANON K37 (d)) | CANON K6a commit owner when PWM is an MCU timer | 21.4 | B |
| `C53809 heartbeat_contract_unmet` | CU-B2 row 2 `heartbeat` refuted: `2 * d_hb + hb_jitter > t_hb_max`, `startup < t_hb_hold_off`, or note `iwdg_option_bytes` (CANON K37) | the `watchdog` line | 21.4 | B |
| `F50607 speed_sync_refuted` | the fluorite `speed_sync` row is refuted: the listed pump speed inputs are not driven from one port live in every named mode, or a mode outside `in_modes` drives a listed speed input (CANON K65, N14-F21) | prover of the `speed_sync` row | 12 | B |
| `T50403 induced_delay_exceeded` | a co-simulation whose master-induced loop delay exceeds the delay the design was proved against (lithos 11.5) | the product whose loop it is (lithos 11.5) | 21.3 | C |

## Codes cited by quartzite and emitted elsewhere

Their cases live under `conformance/lithos/<code>_<slug>/` and use a quartzite program as the triggering workspace where the trigger is quartzite's ([cards/CARDS.md](../../cards/CARDS.md) Part C).

- Kernel: `R26320 relation_direction`, `R26324 eps_unaccounted`, `R26325 claim_not_transferable`, `R26326 fit_escapes_envelope`, `R26327 widening_unretirable`, `R26328 widening_zero`, `R26329 structure_change_in_fit_chain`, `R26330 narrow_not_enclosed`, `R26310 proof_stale`, `R26204 proof_hand_written`, `R26331 fit_serials_short`, `R26332 fit_unpinned`, `R26333 plant_edit_same_fit`, `R26336 premise_reason_unchecked`, `R26205 carry_cycle`, `R26337 computed_from_missing`. `R26322 progress_missing` is not emitted for quartzite in v0 (CANON K18).
- Kernel checks of declarations and numerics that quartzite source meets (no `Q` code exists for these predicates): `R25006 check_missing`, `R25009 fixed_precision_lost`, `R25210 wire_int_arithmetic`, `R25211 byte_order_store`, `R25214 angle_goes_round`, `R25216 epoch_mismatch`, `R25217 polarity_mixed`, `R25218 bare_int_to_port`.
- Kernel ledger join (absence of a proof, CANON K3): `C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `F50608 speed_sync_unproved`.
- Test runner (`lithos test`): `T50503 no_model` (28.1), `T50404 residual_open_at_level`, `T50405 fidelity_requirement_unmet`, `T50407 b2b_mismatch`, `T50408 tick_overflow`, `T50409 cross_check_absent`, `T50504 p_claim_inexact_variates`, `T50603 spent_data_leak`, `T50801 replay_closed_loop`, `T50802 retire_unreproduced`, `T50803 retire_uncovered`, `T50804 engine_unpinned_for_retire`, `T50805 lowering_field_missing`.

## Retired numbers

A retired number is never reused. Each predicate below has exactly one code, the one on the right; `lithos explain` prints it for the retired number for one edition (CANON K30 rule 8).

- `Q03523 elec_dead_time_below_switching` -> `C53703 dead_time_short`
- Board ERC rows owned by cuprite (16.3, N14-Q149): `Q03502 elec_push_pull_contention` -> `C50301 driver_contention`; `Q03503 elec_open_drain_no_pull_up` -> `C50302 pull_wrong`; `Q03506 elec_net_over_pin_voltage` and `Q03520 elec_adc_input_overvoltage` -> `C50501 pin_voltage`; `Q03508 elec_led_pin_current_exceeded`, `Q03509 elec_led_if_max_exceeded` and `Q03510 elec_port_current_exceeded` -> `C50601 current_rating`; `Q03507 elec_output_over_input_voltage` and `Q03521 elec_gate_drive_below_rating` -> `C50801 logic_level`; `Q03515 elec_i2c_address_collision` -> `C51001 bus_conflict`; `Q07212 decision_net_parasitics_missing` -> `C50901 missing_parasitic`
- `Q03522 elec_gate_ringing`, `Q03524 elec_rail_droop`, `Q03525 elec_ldo_stability`, `Q03527 elec_rail_settle` -> (no successor code: cuprite network and rail claims, PDN analysis a later cuprite tier; 16.3, N14-Q149)
- `Q07107 fact_fet_rds_on_rating_missing` -> (no successor code: the rating voltage is a cuprite part facet the E8 `C50801 logic_level` row reads; 16.3, N14-Q149)
- `Q07201 decision_dead_time_missing` -> `Q43015 dead_time_missing`
- `Q07213 decision_net_edge_rate_missing` -> (no successor: the cuprite `edge` clause is optional)
- `Q25006 restricted_from_raw` -> `R25006 check_missing`
- `Q25210 wire_int_arithmetic` -> `R25210 wire_int_arithmetic`
- `Q25211 wire_int_plain_store` -> `R25211 byte_order_store`
- `Q25214 wrapping_order` -> `R25214 angle_goes_round`
- `Q25217 signal_polarity_mixed` -> `R25217 polarity_mixed`
- `Q25218 port_write_bare_int` -> `R25218 bare_int_to_port`
- `Q00801 artifact_hand_edited` -> `R26004 carry_hand_edited`
- `Q00802 artifact_malformed` -> `R26004 carry_hand_edited`
- `Q00803 artifact_stale` -> `R26005 carry_stale`
- `Q00804 artifact_orphaned` -> `R26003 subject_unresolved`
- `Q00805 artifact_claim_refuted` -> `R26006 claim_refuted`
- `Q00806 artifact_producer_failed` -> `R26007 carry_failed`
- `Q00810 artifact_outside_platform_scope` -> `R00813 platform_scope_mismatch`
- `Q18101 waiver_review_expired` -> `R25904 waiver_expired`
- `Q18201 ladder_result_missing` -> `T50202 level_not_satisfied`
- `Q18202 ladder_result_sim_only` -> `T50202 level_not_satisfied`
- `Q18203 ladder_result_not_passed` -> `T50202 level_not_satisfied`
- `Q18205 ladder_bench_before_sim_twin` -> `T50201 level_order`
- `Q18206 sim_obligation_open` -> `T50501 sim_obligation_open`
- `Q18207 test_skip_unwaived` -> `T10101 skip_without_waiver`
- `Q20101 unit_suffix_unknown` -> `R25313 unit_unknown`
- `Q20102 quantity_representation_missing` -> `R20102 unit_without_number`
- `Q20103 angle_representation_missing` -> `R20103 angle_untyped`
- `Q20104 rot3_repr_missing` -> `R20104 rotation_representation_missing`
- `Q20317 spelling_interval_bracket_literal` -> `R10317 bracket_as_interval`
- `Q10101 unit_bare_si_prefix` -> `R10103 unit_bare_si_prefix`
- `Q10102 unit_compound_suffix_outside_slot` -> `R10104 unit_without_brackets`
- `Q10103 literal_prefix_case_confusable` -> `R10105 literal_prefix_case_confusable`
- `Q10201 precedence_undefined_between_groups` -> `R10205 brackets_missing`
- `Q10337 spelling_unit_type_parens` -> `R10208 unit_type_parens`
- `Q10104 literal_decimal_leading_zero` -> `R10101 lexical_invalid`
- `Q10202 comparison_chained` -> `R10206 comparison_chained`
- `Q10203 logic_and_or_mixed` -> `R10205 brackets_missing`
- `Q10204 operator_whitespace_asymmetric` -> `R10207 blanks_uneven`
- `Q10205 parse_brace_required` -> `R10201 syntax_unexpected`
- `Q25001 store_without_mode` -> `R25001 narrowing_without_mode`
- `Q25004 store_float_class_unchecked` -> `R25502 float_class_implicit`
- `Q25009 literal_inexact_fixed_store` -> `R25009 fixed_precision_lost`
- `Q25101 int_result_exceeds_64_bits` -> `R25101 intermediate_over_64`
- `Q25104 width_budget_exceeded` -> `R25104 intermediate_over_budget`
- `Q25201 unit_dimension_mismatch` -> `R25301 kind_mismatch`
- `Q25202 unit_kind_mismatch` -> `R25301 kind_mismatch`
- `Q25206 unit_log_view_sum` -> `R25206 db_in_sum`
- `Q25220 magnitude_not_exact` -> `R25220 pi_powers_inexact`
- `Q25301 rounding_word_missing` -> `R25009 fixed_precision_lost`
- `Q25302 fixed_const_not_exact` -> `R25009 fixed_precision_lost`
- `Q25401 store_drops_uncertainty` -> `R25401 uncertainty_dropped`
- `Q25403 interval_used_as_number` -> `R25403 range_as_number`
- `Q25406 compare_uncertain_as_bool` -> `R25406 end_not_chosen`
- `Q25407 stat_result_where_bound_required` -> `R25407 rss_on_hard_limit`
- `Q25408 stat_compare_in_condition` -> `R25407 rss_on_hard_limit`
- `Q25503 implicit_float_format_conversion` -> `R25503 float_class_crossing`
- `Q25506 float_equality` -> `R25506 float_equality`
- `Q25507 float_tolerance_below_error` -> `R25507 tolerance_under_error`
- `Q25610 store_mode_stateful_on_var` -> `R25610 mode_needs_static`
- `Q25705 shape_mismatch` -> `R25705 array_length_differs`
- `Q25816 try_in_cleanup_body` -> `R25816 error_in_cleanup`
- `Q26601 engine_value_class_untrusted` -> `R26601 unchecked_in_const`
- `Q26602 engine_dependency` -> (no successor: no engine product exists)
- `Q26611 scenario_evidence_as_proof` -> `R26611 evidence_below_proved`
- `Q26612 scenario_seed_missing` -> `R26612 seed_missing`
- `Q26613 scenario_noise_unstated` -> `R26613 noise_model_missing`
- `Q26614 scenario_fault_target_unknown` -> `R26614 fault_target_kind`
- `Q26615 scenario_expect_unbounded` -> `R26615 expect_unbounded`
- `Q25204 angle_electrical_as_mechanical` -> (no successor: 1.0 has one type of angles that go round, `rot2<u16>`; which angle it is says the name; page 4 of quartzite 1.0)
- `Q25702 group_add_group` -> (no successor: the sum of two angles that go round is one; page 4 of quartzite 1.0)
- `Q25703 group_times_scalar` -> `R25214 angle_goes_round`
- `Q26503 aw_kind_reserved` -> (no successor: `PidCfg` has no such field, there is one way to hold the integral; page 21 of quartzite 1.0)
- `Q26504 aw_gain_out_of_range` -> `Q26201 require_refuted`
- `Q26505 pid_limits_invalid` -> `Q26201 require_refuted`
- `Q26506 rate_step_below_grid` -> `Q26201 require_refuted`
- `Q34005 effect_fpu_in_interrupt_unsaved` -> (no successor: a Cortex-M4F saves the registers of its floating point unit by itself, so a handler may use `f32`; page 19 of quartzite 1.0)
- `Q34204 loop_unbounded_in_lock` -> `Q34203 loop_without_bound`
- `Q34210 release_cycle_unanchored` -> `Q34220 wait_no_wake_action`
- `Q34213 loop_suspending_unbounded_in_budget` -> `Q34203 loop_without_bound`
- `Q34305 wdt_kick_from_handler` -> `Q34304 watchdog_kick_in_program`
- `Q34406 priority_levels_exhausted` -> (no successor: levels that are too many are joined (10.4); page 10 of quartzite 1.0)
- `Q34705 every_body_never_ends` -> `Q34203 loop_without_bound`
- `Q34715 one_shot_holder_restartable` -> (no successor: 1.0 has no `restart`; page 7b of quartzite 1.0)
- `Q34802 data_age_background_reader` -> (no successor: the age is asked at every read, whoever reads; page 13 of quartzite 1.0)
- `Q34805 interarrival_unknown_event_task` -> (no successor: the row is open, `starts_can_pile_up` (12.5); page 10 of quartzite 1.0)
- `Q43010 linear_handle_live_at_exit` -> (no successor: 1.0 has no `exit to` and no `shutdown`; a claim holds for the whole program; page 7 of quartzite 1.0)
- `Q43011 restart_drops_lend` -> (no successor: 1.0 has no `restart`; a transfer that is left behind is `Q43007`; page 7 of quartzite 1.0)
- `Q43020 one_shot_paths_not_independent` -> (no successor: a channel has one holder, and one store moves one pin; page 7b of quartzite 1.0)
- `Q98003 fp_instruction_without_fpu` -> (no successor: a Cortex-M4F saves the registers of its floating point unit by itself, also around a C function; page 19 of quartzite 1.0)

**Witness fields (decision N14-Q179).** A code's witness fields are the placeholders of its registry template (lithos 4.11, Templates and fix-its), by name and in template order; a row with no placeholder has `<site>`. The stage tables carry no witness column.
