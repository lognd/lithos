# RENUMBER v3..v23 -- diagnostic code allocations, renumbers, slug renames and retirements (edition 0.1 record; the full code registry is CODES.md)

Status: current

Rule: CANON K30 (rules 1-8) plus the v23 rules below. Codes are cited `<code> <slug>` everywhere; this file and CODES.md are the only places a retired or vacant number may stand without a live slug. Every number in this file was confirmed against a scan of the whole specification tree and is unique in the code registry (CODES.md).

## v23 rules (edition 0.1 reconciliation)

- R23-1 Base keeps the number. A number that base quartzite s32, the base galena, cuprite or regolith tables define keeps its base meaning and slug; a later allocation of the same number for another meaning moves to the next free seq of its stage and family (CANON K30 rule 9; the K30 rule 3 precedent `Q33308 min_gap_missing` / `Q33309 supply_event_unhandled`). Applied: `Q34810` (base `rate_enforcement_loses_data`; `event_rate_unbounded` -> `Q34815`), `Q33104` (base `clock_change_live_handle`; `kick_period_unreachable` -> `Q33108`), `Q10317` (base `spelling_divmod_operator`; `graph_query_retired` -> `Q10349`), the ch5 numbers of the q10 map (`Q07105` -> `Q07114`, `Q10313`-`Q10318` -> `Q10345`-`Q10350`, `Q18201`-`Q18207` -> `Q18210`-`Q18215`, `Q26001`-`Q26012` -> `Q26701`-`Q26706`, `Q34107`-`Q34117` -> `Q34124`-`Q34133`, `Q34204` -> `Q34246`, `Q34506` -> `Q34817`, `Q34802` -> `Q34816`, `Q37212`-`Q37216` -> `Q37220`-`Q37223`, `Q45902` -> `Q45910`, `Q48501`/`Q48507` -> `Q48517`/`Q48518`, `Q51101` -> `Q51106`, `Q10312` -> `Q68201`, `Q44101` -> `Q44102`, `Q03308` -> `Q03310`, `Q33307` -> `Q33310`).
- R23-2 Kernel owns the shared predicate. A quartzite `Q` code whose predicate is a kernel `R` or testing `T` code (same check over the same facts) is retired to that code (CANON K3 code-owner rule, K30 rule 11); the retired number is listed in the quartzite s32 Retired list with its successor and `lithos explain <old>` prints the successor for one edition.
- R23-3 Dropped before shipping. A number allocated in a pre-release draft and withdrawn before edition 0.1 ships (an alias of an existing code) gets no row in any shipped table and no retired entry (K30 rule 5): `Q10346` (a written `kick()` is `Q34304 wdt_manual_kick`). Also dropped: the ch5-origin quartzite rows whose rule is absent from the shipped quartzite text (quartzite decision R2-D23: a reader cannot implement a check whose rule is not written): ports `Q34126 port_fan_in`, `Q34127 port_mismatch`, `Q34128 on_full_missing`, `Q34129 port_unbound`, `Q34130 block_in_interrupt`, `Q34131 lost_unread`, `Q34132 shared_single_writer`, `Q34133 queue_depth_on_out`; retired-form codes `Q10345 on_error_retired`, `Q10348 event_noun_retired` (the run-line `on_error` clause and the untyped `event <name>;` latch are live quartzite forms, so no code is reserved for them); duplicates of tree codes `Q34246 await_unbounded` (= `Q34207`/`Q34208`), `Q34507 alive_bound_short` (= `Q34301 wdt_window_below_alive_gap`), `Q34508 restart_latency_over_bound` (= `Q34302`), `Q34509 startup_too_short` (= `Q34308`), `Q34510 wake_latency_over_bound` (= `Q34306`), `Q34816 age_unmet` (= `Q34801`), `Q34817 age_needs_period` (= `Q34802`); ch5 `mode` blocks `Q34409 event_unhandled`, `Q34410 entry_mode_count`, `Q34411 safe_mode_count`, `Q34412 mode_exit_drops_lend`, `Q34413 mode_exit_drops_hold`, `Q34415 power_clause_missing`, `Q34419 rate_breaks_age`, `Q37217 safe_mode_ignores_fault`; fault classes and `budget_only` `Q37211 unhandled_fault_class`, `Q37218 budget_only_without_budget`, `Q37219 budget_only_on_task`; `Q37221 silence_unstated`; `Q27301 over_set_exceeded`; `Q00813 board_source_ambiguous`. Their numbers are never reused. `R26341 fit_id_malformed` was never allocated; `R26341` is `ledger_not_released`.
- R23-4 One meaning, none reserved. `Q37202 decision_watchdog_missing` keeps its base number and meaning (no `supervise` tree under `supervision.watchdog: required`); `Q37210 unsupervised_context` is an `every` or `on e` task named by no `leaf` of an existing tree (a handler is a leaf only by its arrow's `as name`, quartzite 21.4).
- R23-5 Slug uniqueness is per code letter. The registry build refuses a duplicate number anywhere and a duplicate slug within one letter; the same slug under two letters (`C10001 construct_outside_tier` / `F10001 construct_outside_tier`, `G70101 refines_counterexample` / `Q44301 refines_counterexample`) is legal, because a waiver written in a product file resolves its slug in that product's letter first, then in `R`, then in `T` (CANON K30 rule 10).
- R23-6 Splits. A code whose template refused two causes with two fix-its over different facts is split; the first cause keeps the number, the second takes the next free seq (further codes of an ERC row `C5<n>02`..`C5<n>04`, K30 rule 7): `C50101`/`C50102`, `C50301`/`C50302`, `C50401`/`C50402`, `C51001`..`C51004`, `C51101`/`C51102`, `C53717`/`C53727`, `C53801`/`C53814`, `C53805`/`C53815`. Refutation codes of an `Obligation@1` row (`C53701`, `C53702`, `C53807`, `C53809`, `C53904`, `H52401`, `F50607`) are one error mode each ("the row is refuted"); the failing inequality or premise mismatch is the witness, not a second cause. Absence codes carry the closed `<what>` reason word (K30 rule 8).
- R23-7 Retired words in slugs. A slug containing a retired spelling (`discharge`, `fid`, `artifact`, `const_assert`, `checkin`) is renamed with the number unchanged (the ratified rename sweep, extended): `R26303 proof_without_export`, `R26309 proof_proposition_mismatch`, `T50405 fidelity_requirement_unmet`, `Q00807 carry_missing`, `Q00809 carry_claim_unverified_in_require`, `Q26201 require_refuted`, `Q26202 require_unproved`, `Q34301 wdt_window_below_alive_gap` (plus the v22 `Q49001 sys_mmu_maintenance_unproved`, `M00105 rebind_not_satisfies`).
- R23-8 Vacant numbers (`C53105`, `C53902`, `G20101`, `G22104`, `G30301`, `G60403`) and retired numbers appear bare only inside a vacant/retired clause of CANON K30, this file, CODES.md or an owner code table; the handoff lint exempts those lines and refuses every other bare number.

## Moves and prefix drops, v3..v22 (history; verbatim rows of the earlier record)

| old | new | name | rationale |
|---|---|---|---|
| QN-102 | Q33601 | commit_group_split | new stage-3 family 36 commit/coherence |
| QN-103 | Q34810 | event_rate_unbounded | family 48 inter-arrival |
| QN-104 | Q34712 | storm_unhandled | family 47 restart/escalation |
| QN-201 | Q26501 | state_lifecycle_incomplete | new stage-2 family 65 controller state |
| QN-202 | Q26502 | saturation_unobserved | family 65 |
| QN-NEW-aw | Q26503 | aw_kind_reserved (v12 slug; `aw_kind_uncertified` v3-v11) | family 65 (DQG c3) |
| QN-301 | Q25409 | clamp_bounds_unproved | family 54 intervals |
| QN-302 | Q25508 | nonfinite_into_state | family 55 floats |
| QN-303 | Q25509 | nan_passes_range | family 55 |
| QN-NEW-b2b | Q25510 | b2b_ulp_on_recurrent_state | family 55; DQG verdict text says Q25511, table and rule 2 give Q25510 |
| QN-404 | Q33309 | supply_event_unhandled | family 33 event/level sources; v3-v10 assigned Q33308, which is the book's `Q33308 min_gap_missing` (K30 rule 3 collision, audit r10 J4); Q33309 is the next free seq |
| QN-501 | Q27303 | claim_cal_dependent | family 73 stored ranges |
| QN-502 | Q88004 | ecc_unsupported (v12 slug; `edac_unsupported` v3-v11) | stage 8 family 80 placement |
| QN-503 | Q44802 | age_across_reset | family 48 age |
| QN-601 | Q18208 | mutant_survived | family 82 ladder results |
| QN-602 | Q18209 | check_not_run | family 82 |
| QN-701 | Q44301 | refines_counterexample | new stage-4 family 43; reserved v0.5 |
| QN-702 | Q44302 | release_eps_breach | family 43; emitted v0 |
| QN-704 | Q44303 | model_mode_unreachable | family 43; reserved v0.5 |
| QN-NEW-loop | Q34245 | loop_bound_hit_unhandled | family 42 loops/await |
| GN-22201 | G22301 | fixed_point_rounding_missing | collision with pipes G22201; family 23 free |
| GN-22202 | G22302 | turn_mixed_with_int | same |
| GN-30302 | G30302 | event_from_uncommitted | verbatim |
| GN-30303 | G30303 | commit_group_split_domains (was shadow_group_split_domains) | verbatim |
| GN-50301 | G50301 | solver_step_overrun | verbatim |
| GN-50401 | G50401 | output_unregistered | verbatim |
| GN-60401 | G60401 | range_unprovable | verbatim |
| GN-60402 | G60402 | step_too_coarse | verbatim |
| GN-60404 | G60404 | capture_overflow_unhandled | verbatim; G60403 vacant |
| GN-70201 | G70201 | rig_logic_in_release | verbatim |
| GN-70301 | G70301 | safe_off_unproved | verbatim |
| GN-90107 | G90107 | freq_band_unknown | verbatim |
| KR-fit_serials_short | R26331 | fit_serials_short | rule 4, ascending slug (DKJ A2) |
| KR-fit_unpinned | R26332 | fit_unpinned | rule 4 (DQG expected R26331; slug order with DKJ codes gives R26332) |
| KR-plant_edit_same_fit | R26333 | plant_edit_same_fit | rule 4 (DQG expected R26332) |
| KR-proof_recheck_failed | R26334 | proof_recheck_failed | rule 4 (DKJ D3) |
| KR-rev_incoherent | R26335 | rev_incoherent | rule 4 (DKJ D2) |
| (v5 new) | R26336 | premise_reason_unchecked | rule 4, next after R26335 (fix cycle 4, X4; CANON K10) |
| (v7 new) | R26337 | computed_from_missing (v12 slug; `pins_missing` v7-v11) | rule 4, next after R26336 (fix cycle 6, D3; CANON K36); `R26205` keeps its book meaning `carry_cycle` |
| CU-C53701 | C53701 | (unchanged digits) | prefix dropped |
| CU-C53702 | C53702 | (unchanged digits) | prefix dropped |
| CU-C53703 | C53703 | (unchanged digits) | prefix dropped |
| CU-C53704 | C53704 | (unchanged digits) | prefix dropped |
| CU-C53705 | C53705 | (unchanged digits) | prefix dropped |
| CU-C53706 | C53706 | (unchanged digits) | prefix dropped |
| CU-C53707 | C53707 | (unchanged digits) | prefix dropped |
| CU-C53708 | C53708 | (unchanged digits) | prefix dropped |
| CU-C53709 | C53709 | (unchanged digits) | prefix dropped |
| CU-C53801 | C53801 | (unchanged digits) | prefix dropped |
| CU-C53802 | C53802 | (unchanged digits) | prefix dropped |
| CU-C53803 | C53803 | (unchanged digits) | prefix dropped |
| CU-C53804 | C53804 | (unchanged digits) | prefix dropped |
| CU-C53805 | C53805 | (unchanged digits) | prefix dropped |
| CU-C53806 | C53806 | (unchanged digits) | prefix dropped |
| CU-C53901, CU-C53903 | C53901, C53903 | (unchanged) | prefix dropped |
| CU-C53710..CU-C53721 (DDC) | C53710..C53721 | DDC D3-D8 | new, prefix dropped |
| (new) | C53722 | dead_time_undischarged | K6b; replaces GN-70302 |
| CU-E25 | E25 | strap_level_ambiguous (ERC) | prefix dropped; v22: E25 is the ERC row id and its code is C52501 (v22 table, K30 rule 7, D_ratify 3.9) |

## Additions v9..v22 (history)

| since | new | name | emitter | family rationale |
|---|---|---|---|---|
| v9 | C53807 | panic_path_slow | discharging compiler (quartzite or galena) | cuprite C538 protection; C53801-C53806 exist |
| v9 | C53808 | panic_path_undischarged | kernel ledger join (K3 absence rule) | same family |
| v9 | Q33106 | heartbeat_unrooted | quartzite stage 3 | family 331 watchdog/supervision; Q33101-Q33105 exist |
| v9 | Q33107 | checkpoint_before_validation (v12 slug `alive_before_validation`) | quartzite stage 3 | family 331 (QZ G12) |
| v9 | Q88005 | region_overlap | quartzite stage 8 | family 80 placement; Q88001-Q88004 exist (Q299) |
| v9 | R25313 | unit_unknown | regolith | family 53 kinds/units; R25301-R25312 exist (Q305, Q515) |
| v9 | M00120 | engine_missing | lithos CLI | M00115-M00119 exist (Q237) |
| v11 | C53809 | heartbeat_contract_unmet | quartzite root (K37 row 2) | cuprite C538 protection; C53801-C53808 exist |
| v12 | C53904 | thermal_intent_refuted | fluorite (discharger of the CU-B3 `drive_limit` / CU-B4 `temp_assumed` rows, L5) | cuprite C539 plant / thermal intent; C53901, C53903 exist, C53902 stays vacant (K30 rule 6) |
| v12 | C53905 | thermal_intent_undischarged | kernel ledger join (K3 absence rule) | same family |
| v13 | C53723 | regen_latency_undischarged | kernel ledger join (K3 absence rule, H14 `progress` row; M4) | cuprite C537 latency-aware obligations; C53701-C53722 exist |
| v17 | C53724 | settle_window_undischarged | kernel ledger join (K3 absence rule, K2 `duty_max` row; r16 A1) | cuprite C537 latency-aware obligations; C53701-C53723 exist |
| v22 | G70302 | trip_reset_missing | galena stage 7 | family 703 safe-off; next after G70301 (never assigned before: the provisional GN-70302 moved to C53722 and kept no number) |
| v22 | G22303 | spi_rate_exceeds_facet | galena stage 2 | family 223 (G22301, G22302); `std.spi_adc#(f_sck:)` above the facet's `f_sck_max` |
| v22 | C53107 | reserved_name | cuprite board publish | family 531 board-declaration facts (C53101-C53106 exist; C53105 phantom stays vacant) |
| v22 | C52501 | strap_level_ambiguous | cuprite ERC row E25 | ERC pattern E<n> -> C5<n>01 (K30 rule 7) |
| v22 | C52601 | bridge_netlist_mismatch | cuprite ERC row E26 | ERC pattern |
| v22 | C53725 | settle_window_no_trigger | cuprite board publish | family 537 sense/latency obligations (C53701-C53724 exist) |
| v22 | C53726 | switching_band_missing | cuprite board publish | family 537 |
| v22 | C53810 | heartbeat_row_missing | cuprite board publish | family 538 protection (C53801-C53809 exist) |
| v22 | C53811 | heartbeat_net_unbound | cuprite board publish | family 538 |
| v22 | C53812 | mixed_commit_owner_unsupported | cuprite board publish | family 538 |
| v22 | Q43015 | dead_time_missing | quartzite stage 4 | family 430 resources/takes (s32 Q43001-Q43010; ch5 cites Q43011-Q43014) |
| v22 | Q43016 | pwm_rate_unrepresentable | quartzite stage 4 | family 430 |
| v22 | Q43017 | dead_time_unrepresentable | quartzite stage 4 | family 430 |
| v22 | Q43018 | sample_time_not_in_facet | quartzite stage 4 | family 430 |
| v22 | H50202 | form_unbounded_independency | hematite | family 502 tolerancing standard; H50201 exists |
| v22 | H50302 | allowable_temperature_unset | hematite | family 503 allowables; H50301 exists |
| v22 | H50402 | tol_table_missing | hematite | family 504 classes; H50401 exists |
| v22 | H51002 | fea_convergence_missing | hematite (carry acceptance) | family 510 FEA acceptance; H51001 exists |
| v22 | H51503 | part_root_frames_mixed | hematite | family 515 frames; H51501, H51502 exist |
| v22 | H52013 | engagement_min_missing | hematite | family 520 mate graph; H52001-H52012 exist |
| v22 | H52014 | heat_path_end_unnamed | hematite | family 520 |
| v22 | H52015 | contact_area_exceeds_face | hematite | family 520 |
| nov14 | H52016 | fastened_hole_missing | hematite | family 520 (N14-H5) |
| nov14 | H50403 | tolerance_class_shadowed | hematite | family 504 |
| nov14 | H52501 | characteristics_uncited | hematite | new family 525 release artefacts (N14-H1) |
| nov14 | H52502 | characteristics_stale | hematite | family 525 (N14-H1) |
| v22 | H52401 | part_temp_refuted | fluorite (the prover of the hematite `part_temp` row) | new family 524 cross-product obligations owned by hematite (K30 rule 1); the same number in the fluorite design K62, so no move under its collision clause |
| v22 | H52402 | part_temp_unproved | kernel ledger join (K3 absence rule) | family 524; slug per the v22 `_undischarged` -> `_unproved` rule (CONFLICTS (f); the design wrote `part_temp_undischarged`) |
| v22 | F10001 | construct_outside_tier | fluorite parse/tier | first fluorite stage-1 code, as quartzite `Q10001` |
| v22 | F50502 | shaft_port_unbound | fluorite | family 505 pumps (F50501 exists) |
| v22 | F50607 | pump_share_refuted | quartzite (the prover of the fluorite `pump_share` row) | family 506 operating points and sharing (F50601-F50606 exist) |
| v22 | F50608 | pump_share_unproved | kernel ledger join (K3 absence rule) | family 506; slug per CONFLICTS (f) (the design wrote `pump_share_undischarged`) |
| v22 | F51405 | sink_path_unguaranteed | fluorite | family 514 thermal net (F51401-F51404 exist) |
| v22 | F51406 | conductance_not_lower | fluorite (severity report) | family 514 |
| v22 | F52007 | demand_axis_mismatch | fluorite | family 520 demand rows (F52001-F52006 exist) |
| v22 | F52008 | obligation_unnamed | fluorite (severity report) | family 520 |
| v22 | F52301 | dynamics_inputs_missing | fluorite | new family 523 pump dynamics export (K64) |
| v22 | R26338 | dynamics_hand_unlinked | kernel | K30 rule 4, next after R26337 (D_ratify 13 listed R26338 as still free; the umbrella takes it, no clash) |
| v22 | R26339 | dynamics_algebraic_loop | kernel | K30 rule 4 |
| v22 | R26340 | sym_fuel_exceeded | kernel (`regolith-sym`) | K30 rule 4 |
| v22 | R25314 | angle_exponent_mismatch | regolith units | family 53 kinds/units; R25301-R25313 exist (K22) |
| v22 | M00121 | not_a_clone | lithos CLI (`lithos init`) | M001xx; M00115-M00120 exist |

v22 slug renames with numbers unchanged: `C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `R26301 export_unproved`; hematite `H50201 tolerancing_missing`, `H51902 body_face_ambiguous`, `H52001 mate_paths_missing`, `H52009 connector_datum_missing`, `H52011 conduct_footprint_exceeds_contact` (v22 slug bulk_footprint_exceeds_contact; renamed nov14, decision N14-S7), `H52302 instrument_uncalibrated`; fluorite `F51102 limit_restated`, `F52001 demand_counterexample`, `F52002 demand_row_unbound`, `F52003 demand_restated`, `F52101 demand_uninspectable`; v12 `R26337 computed_from_missing`, `Q33107 alive_before_validation`, `Q88004 ecc_unsupported`, `Q26503 aw_kind_reserved`. Deleted in v3 without a number: QN-101, QN-401, QN-402, QN-403, CU-C53902 (vacant), GN-60403 (vacant), GN-70302 (moved to C53722), CU-E21..E24, C53105 (phantom).

## v23 moves (old number keeps its base meaning)

| old (as written) | new | name | sites rewritten |
|---|---|---|---|
| Q07105 pin_netlist_mismatch | Q07114 | pin_netlist_mismatch | every citing site |
| Q10317 graph_query_retired | Q10349 | graph_query_retired | every citing site |
| Q18201 rung_needs_missing | Q18213 | rung_needs_missing | every citing site |
| Q18202 rung_cycle | Q18214 | rung_cycle | every citing site |
| Q18203 observe_text_missing | Q18215 | observe_text_missing | every citing site |
| Q18205 channel_unexposed | Q18210 | channel_unexposed | every citing site |
| Q18206 probe_compiled_out | Q18211 | probe_compiled_out | every citing site |
| Q18207 expect_not_probe | Q18212 | expect_not_probe | every citing site |
| Q33104 kick_period_unreachable | Q33108 | kick_period_unreachable | every citing site |
| Q34810 event_rate_unbounded | Q34815 | event_rate_unbounded | every citing site |
| R26310 ledger_not_released | R26341 | ledger_not_released | every citing site |
| R26342 ledger_not_released | R26341 | ledger_not_released | every citing site |

## v23 additions (every number allocated for edition 0.1 that the v22 record had not registered; seq = max existing + 1 in each family, confirmed free by the scan)

### Quartzite (owner table: quartzite s32)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| Q03309 | level_irq_unacked | quartzite 0 fact DB | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q03310 | chain_type_mismatch | quartzite 0 fact DB | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q07114 | pin_netlist_mismatch | quartzite 0 fact DB | v0 | moved here from Q07105 (its base meaning kept) |
| Q08104 | lock_level_invalid | quartzite 0 fact DB | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q08105 | lock_step_missing | quartzite 0 fact DB | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q10002 | bringup_at_release | quartzite 1 CST/AST | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q10003 | runtime_key_missing | quartzite 1 CST/AST | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q10347 | watchdog_block_retired | quartzite 1 CST/AST | v0 | edition 0.1 allocation; registered by its owner table |
| Q10349 | graph_query_retired | quartzite 1 CST/AST | v0 | moved here from Q10317 (its base meaning kept) |
| Q10350 | numeric_priority | quartzite 1 CST/AST | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q17204 | cal_relaxation_unexpired | quartzite 1 CST/AST | v0 | quartzite completion v22 7.1 (FIXLOG Bq-5) |
| Q18210 | channel_unexposed | quartzite 1 CST/AST | v0 | moved here from Q18205 (its base meaning kept) |
| Q18211 | probe_compiled_out | quartzite 1 CST/AST | v0 | moved here from Q18206 (its base meaning kept) |
| Q18212 | expect_not_probe | quartzite 1 CST/AST | v0 | moved here from Q18207 (its base meaning kept) |
| Q18213 | rung_needs_missing | quartzite 1 CST/AST | v0 | moved here from Q18201 (its base meaning kept) |
| Q18214 | rung_cycle | quartzite 1 CST/AST | v0 | moved here from Q18202 (its base meaning kept) |
| Q18215 | observe_text_missing | quartzite 1 CST/AST | v0 | moved here from Q18203 (its base meaning kept) |
| Q25251 | horizon_short | quartzite 2 THIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q26415 | dft_norm_missing | quartzite 2 THIR | v0 | s34 slice (q11-6): family 264 next after Q26414; U-D10 norm: mandatory |
| Q26701 | module_cycle | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q26702 | private_item_used | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q26703 | import_shadowed | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q26704 | init_order_cycle | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q26705 | private_reexported | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q26706 | variant_gated_name_used | quartzite 2 THIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q27302 | setting_range_missing | quartzite 2 THIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q33108 | kick_period_unreachable | quartzite 3 context graph | v0 | moved here from Q33104 (its base meaning kept) |
| Q33310 | source_unbound | quartzite 3 context graph | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q34123 | error_dropped_on_return | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q34124 | hold_without_recovery | quartzite 3 context graph | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q34125 | fifo_on_prioritised_bus | quartzite 3 context graph | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q34407 | ceiling_unenforceable | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q34408 | atomic_unsupported | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q34414 | transition_over_budget | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q34416 | budget_energy_literal | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q34815 | event_rate_unbounded | quartzite 3 context graph | v0 | moved here from Q34810 (its base meaning kept) |
| Q37210 | unsupervised_context | quartzite 3 context graph | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q37220 | duty_not_total | quartzite 3 context graph | v0 | s27 slice (D-q08-16): family 72 next free (book used Q37216, a base number) |
| Q37222 | tick_policy_missing | quartzite 3 context graph | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q37223 | mode_without_live_leaf | quartzite 3 context graph | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q43012 | state_unassigned_in_init | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q43013 | lend_unreachable | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q44102 | shared_copy_out | quartzite 4 QMIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q45910 | errata_rev_uncovered | quartzite 4 QMIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q48511 | unauthenticated_update | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48512 | rollback_counter_written | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48513 | secret_to_plain_place | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48514 | secure_boot_debug_open | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48515 | version_beyond_counter | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48516 | handoff_by_jump | quartzite 4 QMIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q48517 | secret_variable_time | quartzite 4 QMIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q48518 | double_check_missing | quartzite 4 QMIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q51103 | raw_mmio_owned | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q51104 | flash_write_outside_program | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q51105 | w1c_set | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q51106 | write_order_violated | quartzite 5 HAIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q51201 | txn_outside_proto | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q51202 | proto_rule_violated | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q51203 | hand_settle | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q52003 | lock_in_image | quartzite 5 HAIR | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q68201 | panic_site_over_budget | quartzite 6 LIR | v0 | ch5 meaning moved off a base number, or a ch5 rule with no s32 code (q10-D1..D5, family of the nearest rule) |
| Q82105 | boot_record_mismatch | quartzite 8 link | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q82106 | update_task_wrong_image | quartzite 8 link | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |
| Q88102 | overlay_over_ram | quartzite 8 link | v0 | book ch5 5.18 code kept at its number (free in base s32; q10-D2) |

### Cuprite (owner table: cuprite 7.18)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| C10001 | construct_outside_tier | cuprite stage 1 (parse) | v0 | c3/c4 (decision Q153): first cuprite stage-1 code, as Q10001/F10001 |
| C50102 | dnc_connected | cuprite ERC E1 | v0 | new in v23 |
| C50302 | pull_path_count | cuprite ERC E3 | v0 | new in v23 |
| C50402 | power_in_unrailed | cuprite ERC E4 | v0 | new in v23 |
| C51002 | bus_rise_time_slow | cuprite ERC E10 | v0 | new in v23 |
| C51003 | bus_mode_mismatch | cuprite ERC E10 | v0 | new in v23 |
| C51004 | bus_level_mismatch | cuprite ERC E10 | v0 | new in v23 |
| C51102 | io_standard_illegal | cuprite ERC E11 | v0.5 | new in v23 |
| C53108 | module_param_missing | cuprite elaboration | v0 | c2 (Q468): family 531 next free |
| C53109 | rule_fixture_missing | cuprite pack load | v0 | c2 (Q468): family 531 |
| C53207 | mate_role_mismatch | cuprite mate check | v0 | c1-D1 (Q234): family 532 next after C53206 |
| C53503 | lifecycle_refused | cuprite `check --release` | v0 | c2 (Q416): family 535 next after C53502 |
| C53727 | recovery_pulse_out_of_band | cuprite board publish | v0 | new in v23 |
| C53813 | hard_fault_row_missing | cuprite board publish | v0 | cuprite completion v22 (CU-B2); RENUMBER v22 wrongly listed it free |
| C53814 | ocp_deglitch_slow | cuprite board publish | v0 | new in v23 |
| C53815 | brownout_drive_not_off | cuprite board publish | v0 | new in v23 |
| C53906 | thermal_row_inputs_missing | cuprite board publish | v0 | cuprite completion v22 (CU-B4): family 539 next after C53905 |

### Galena (owner table: galena 6.13)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| G10001 | construct_outside_tier | galena stage 1 (parse, tier gate) | v0 | new in v23 |
| G22107 | bool_compared | galena stage 2 (types) | v0 | CANON K13 (decision Q490); family 221 types |
| G30202 | pulse_spacing_unsafe | galena stage 3 | v0 | new in v23 |

### Fluorite (owner table: fluorite 7.1)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| F51407 | lower_records_exceeded | thermal, fluorite | v0 | fluorite design v22 7.1 (owner table); family seq next free |
| F52009 | rule_counterexample | rules, fluorite | v0 | fluorite design v22 7.1 (owner table); family seq next free |
| F52010 | row_unproved | demand and rules, fluorite | v0 | fluorite design v22 7.1 (owner table); family seq next free |
| F52501 | required_field_missing | declarations, fluorite | v0 | fluorite design v22 7.1 (owner table); family seq next free |
| F52502 | field_unsourced | declarations, fluorite | v0 | fluorite design v22 7.1 (owner table); family seq next free |
| F51408 | coupling_undeclared | thermal, fluorite | v0 | nov14 N14-F5; family 514, next free seq (`F51401 thermal_chain_unsunk` to `F51407 lower_records_exceeded` exist) |

### Hematite (owner table: hematite 14.1)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| H10001 | construct_outside_tier | hematite stage 1 (parse, tier gate) | v0 | new in v23 |

### Regolith kernel (owner table: lithos 4.11)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| R25315 | unit_alias_collision | kernel | v0 | new in v23 |
| R25905 | waiver_unused | kernel | v0 | lithos 4.11 (L4-D3, Q259): family 59 next after R25904 |
| R25906 | waiver_binding_changed | kernel | v0 | lithos 4.11 (L4-D3, Q259): family 59 next after R25904 |
| R26320 | relation_direction | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26321 | relation_interface_mismatch | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26322 | progress_missing | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26323 | encloses_counterexample | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26324 | eps_unaccounted | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26325 | claim_not_transferable | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26326 | fit_escapes_envelope | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26327 | widening_unretirable | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26328 | widening_zero | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26329 | structure_change_in_fit_chain | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26330 | narrow_not_enclosed | kernel | v0 | kernel relation and release codes; recorded for completeness (K30 rule 5) |
| R26341 | ledger_not_released | kernel | v0 | v23 RENUMBER row; moved here from R26342 (its base meaning kept); moved here from R26310 (its base meaning kept) |
| R26342 | gating_debt_exceeded | kernel (release ladder, K35) | v0 | new in v23 |
| R26343 | residual_open_at_release | kernel (release ladder, K10) | v0 | new in v23 |
| R26344 | waiver_ceiling_exceeded | kernel (release ladder, K10) | v0 | new in v23 |

### Testing (owner table: lithos 11.5)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| T10104 | suite_flag_widens | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T20202 | commit_point_missing | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50403 | induced_delay_exceeded | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50404 | residual_open_at_level | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50405 | fidelity_requirement_unmet | test runner (lithos test / check) | v0 | slug renamed from fid_requirement_unmet (retired word) |
| T50406 | within_across_resampler | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50407 | b2b_mismatch | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness | 
| T50408 | tick_overflow | testing (`lithos test`) | v0 | sim spec vet rulings (F21); family 504 |
| T50409 | cross_check_absent | testing (`lithos test`) | v0 | sim spec vet rulings (F19); family 504 |
| T50603 | spent_data_leak | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50801 | replay_closed_loop | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50802 | retire_unreproduced | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50803 | retire_uncovered | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50804 | engine_unpinned_for_retire | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |
| T50805 | lowering_field_missing | test runner (lithos test / check) | v0 | quartzite completion v22 (2.x, 8.x) and lithos 11.5; recorded for completeness |

### Tools (owner table: lithos 10.1)

| new | name | emitter | tier | family rationale / origin |
|---|---|---|---|---|
| M00122 | engine_absent | lithos CLI | v0 | lithos 10.1 (L5-D2); M001xx next after M00121 |
| M00123 | selector_ambiguous | lithos CLI | v0 | lithos 10.1 (L5-D2); M001xx next after M00121 |
| M00124 | fmt_noncanonical | lithos CLI | v0 | lithos 10.1 (L5-D2); M001xx next after M00121 |

Judge and completion codes that predate this file and need no row: `R26320`-`R26330` (judge, K30 rule 5), `T10104`, `T20202`, `T50403`-`T50407`, `T50603`, `T50801`-`T50805` (completion v22 and lithos 11), `G22107 bool_compared` (CANON K13, Q490), `R25905 waiver_unused` and `R25906 waiver_binding_changed` (lithos 4.11, L4-D3; rows above), `M00122`-`M00124` (lithos 10.1, L5-D2; rows above).

## v23 slug renames (numbers unchanged)

| code | old slug | new slug | reason |
|---|---|---|---|
| Q00807 | artifact_missing | carry_missing | retired word in slug (R23-7) |
| Q00809 | artifact_claim_unverified_in_const_assert | carry_claim_unverified_in_require | retired word in slug (R23-7) |
| Q26201 | const_assert_refuted | require_refuted | retired word in slug (R23-7) |
| Q26202 | const_assert_unknown | require_unproved | retired word in slug (R23-7) |
| Q34301 | wdt_window_below_checkin_gap | wdt_window_below_alive_gap | retired word in slug (R23-7) |
| Q37208 | decision_check_in_on_error_missing | decision_alive_on_error_missing | retired word in slug (R23-7; `check_in`) |
| R26303 | discharge_without_export | proof_without_export | retired word in slug (R23-7) |
| R26309 | discharge_proposition_mismatch | proof_proposition_mismatch | retired word in slug (R23-7) |
| T50405 | fid_requirement_unmet | fidelity_requirement_unmet | retired word in slug (R23-7) |
| Q49001 | sys_mmu_maintenance_undischarged | sys_mmu_maintenance_unproved | retired word `discharge` (rename sweep) |
| M00105 | rebase_not_satisfies | rebind_not_satisfies | Q605 verb rename (L4-D16, L5-D2) |
| C53901 | (no slug in v3 row) | plant_restates_foreign | slug from the cuprite completion (c3) |
| C53903 | (no slug in v3 row) | plant_valid_missing | slug from the cuprite completion (c3) |

## v23 retired (one-release `lithos explain <old>` -> successor; never reused)

| retired | slug | successor | reason |
|---|---|---|---|
| F50701 | npsh_at_nominal | none | NPSH rule evaluated at the box edge (K69 |
| F51101 | thermal_assumption_exceeded | C53904 thermal_intent_refuted | one finding, one code (K69) |
| F52201 | identify_valid_box | R26326 fit_escapes_envelope | one code for a fit outside its box (nov14 N14-F17, N14-L9; card moves to `conformance/lithos/R26326_fit_escapes_envelope__fluorite/`) |
| Q00801 | artifact_hand_edited | R26004 carry_hand_edited | carry acceptance is kernel (q08-D1) |
| Q00802 | artifact_malformed | R26004 carry_hand_edited | carry acceptance is kernel |
| Q00803 | artifact_stale | R26005 carry_stale | carry acceptance is kernel |
| Q00804 | artifact_orphaned | R26003 subject_unresolved | carry acceptance is kernel |
| Q00805 | artifact_claim_refuted | R26006 claim_refuted | carry acceptance is kernel |
| Q00806 | artifact_producer_failed | R26007 carry_failed | carry acceptance is kernel |
| Q00810 | artifact_outside_platform_scope | R00813 platform_scope_mismatch | carry acceptance is kernel |
| Q03523 | elec_dead_time_below_switching | C53703 dead_time_short | K6b dead-time row owns the check (q02-2, q04-3) |
| Q03502 | elec_push_pull_contention | C50301 driver_contention | board ERC is cuprite's E3 (16.3, N14-Q149) |
| Q03503 | elec_open_drain_no_pull_up | C50302 pull_path_count | board ERC is cuprite's E3 (16.3, N14-Q149) |
| Q03506 | elec_net_over_pin_voltage | C50501 pin_voltage | board ERC is cuprite's E5 (16.3, N14-Q149) |
| Q03507 | elec_output_over_input_voltage | C50801 logic_level | board ERC is cuprite's E8 (16.3, N14-Q149) |
| Q03508 | elec_led_pin_current_exceeded | C50601 current_rating | board ERC is cuprite's E6 (16.3, N14-Q149) |
| Q03509 | elec_led_if_max_exceeded | C50601 current_rating | board ERC is cuprite's E6 (16.3, N14-Q149) |
| Q03510 | elec_port_current_exceeded | C50601 current_rating | board ERC is cuprite's E6 (16.3, N14-Q149) |
| Q03515 | elec_i2c_address_collision | C51001 bus_conflict | board ERC is cuprite's E10 (16.3, N14-Q149) |
| Q03520 | elec_adc_input_overvoltage | C50501 pin_voltage | board ERC is cuprite's E5 (16.3, N14-Q149) |
| Q03521 | elec_gate_drive_below_rating | C50801 logic_level | board ERC is cuprite's E8 (16.3, N14-Q149) |
| Q03522 | elec_gate_ringing | none | cuprite network claim (16.3, N14-Q149); no successor |
| Q03524 | elec_rail_droop | none | cuprite rail claim; PDN analysis a later cuprite tier (16.3, N14-Q149); no successor |
| Q03525 | elec_ldo_stability | none | cuprite rail claim (16.3, N14-Q149); no successor |
| Q03527 | elec_rail_settle | none | cuprite rail claim (16.3, N14-Q149); no successor |
| Q07107 | fact_fet_rds_on_rating_missing | none | the rating voltage is a cuprite part facet read by E8 (16.3, N14-Q149); no successor |
| Q07212 | decision_net_parasitics_missing | C50901 missing_parasitic | board ERC is cuprite's E9 (16.3, N14-Q149) |
| Q07201 | decision_dead_time_missing | Q43015 dead_time_missing | take codes own dead-time absence (q02-2) |
| Q07213 | decision_net_edge_rate_missing | none | the cuprite `edge` clause is optional documentation; a pin's speed is the fastest the part offers (nov14 N14-Q124); no successor |
| Q18101 | waiver_review_expired | R25904 waiver_expired | waiver expiry is kernel (q08-D2) |
| Q18201 | ladder_result_missing | T50202 level_not_satisfied | ladder result missing = level not satisfied (q08-D3) |
| Q18202 | ladder_result_sim_only | T50202 level_not_satisfied | sim-only result = level not satisfied |
| Q18203 | ladder_result_not_passed | T50202 level_not_satisfied | failed result = level not satisfied |
| Q18205 | ladder_bench_before_sim_twin | T50201 level_order | bench before twin = level order |
| Q18206 | sim_obligation_open | T50501 sim_obligation_open | same slug and predicate as T50501 |
| Q18207 | test_skip_unwaived | T10101 skip_unwaived | same predicate as T10101 |
| Q20102 | quantity_representation_missing | R20102 kind_ambiguous_type | kernel type spine (q03) |
| Q20103 | angle_representation_missing | R20103 angle_untyped | kernel type spine |
| Q20104 | rot3_repr_missing | R20104 rotation_representation_missing | kernel type spine |
| Q20317 | spelling_interval_bracket_literal | R10317 bracket_as_interval | CANON K15 |
| Q10101 | unit_bare_si_prefix | R10103 unit_bare_si_prefix | shared lexical rule (lithos 3.2); K30 rule 8 |
| Q10102 | unit_compound_suffix_outside_slot | R10104 unit_compound_suffix | shared lexical rule; K30 rule 8 |
| Q10103 | literal_prefix_case_confusable | R10105 literal_prefix_case_confusable | shared lexical rule; K30 rule 8 |
| Q10401 | attribute_unknown | R10202 directive_unknown | shared directive registry; K30 rule 8; decision N14-L323 |
| Q10201 | precedence_undefined_between_groups | R10205 precedence_undefined_between_groups | shared precedence rule; K30 rule 8 |
| Q10337 | spelling_unit_type_parens | R10208 unit_type_parens | one unit type family-wide; K30 rule 8 |
| Q10104 | literal_decimal_leading_zero | R10101 lexical_invalid | shared lexical rule; K30 rule 8; decision N14-S31 |
| Q10202 | comparison_chained | R10206 comparison_chained | shared precedence rule; K30 rule 8; decision N14-S31 |
| Q10203 | logic_and_or_mixed | R10205 precedence_undefined_between_groups | shared precedence rule; K30 rule 8; decision N14-S31 |
| Q10204 | operator_whitespace_asymmetric | R10207 operator_whitespace_asymmetric | shared operator rule; K30 rule 8; decision N14-S31 |
| Q10205 | parse_brace_required | R10201 syntax_unexpected | shared syntax refusal; K30 rule 8; decision N14-S31 |
| Q25001 | store_without_mode | R25001 narrowing_without_mode | kernel numerics; same predicate (L4 C3) |
| Q25004 | store_float_class_unchecked | R25502 float_class_implicit | kernel numerics (q03) |
| Q25006 | restricted_from_raw | R25006 restricted_unchecked | kernel predicate (q02-1, K30 r8) |
| Q25009 | literal_inexact_fixed_store | R25009 fixed_precision_lost | kernel numerics (q03) |
| Q25101 | int_result_exceeds_64_bits | R25101 intermediate_over_64 | kernel numerics (q03) |
| Q25104 | width_budget_exceeded | R25104 intermediate_over_budget | kernel numerics; same predicate (L4 C3) |
| Q25201 | unit_dimension_mismatch | R25301 kind_mismatch | dimension mismatch is a kind mismatch; kernel owns units (L4-D2, L7, Q286) |
| Q25202 | unit_kind_mismatch | R25301 kind_mismatch | kind is owned by the kernel, as Q25201 (nov14 round 2, N14-Q31) |
| Q25206 | unit_log_view_sum | R25206 db_in_sum | kernel numerics (q03) |
| Q25210 | wire_int_arithmetic | R25210 wire_int_arithmetic | kernel predicate |
| Q25211 | wire_int_plain_store | R25211 byte_order_store | kernel predicate |
| Q25214 | wrapping_order | R25214 wrap_ordered | kernel predicate |
| Q25217 | signal_polarity_mixed | R25217 polarity_mixed | kernel predicate |
| Q25218 | port_write_bare_int | R25218 bare_int_to_port | kernel predicate |
| Q25220 | magnitude_not_exact | R25220 pi_powers_inexact | kernel numerics (q03) |
| Q25301 | rounding_word_missing | R25009 fixed_precision_lost | kernel numerics (q03) |
| Q25302 | fixed_const_not_exact | R25009 fixed_precision_lost | kernel numerics (q03) |
| Q25401 | store_drops_uncertainty | R25401 uncertainty_dropped | kernel numerics (q03) |
| Q25403 | interval_used_as_number | R25403 interval_as_number | kernel numerics (q03) |
| Q25406 | compare_uncertain_as_bool | R25406 side_as_bool | kernel numerics (q03) |
| Q25407 | stat_result_where_bound_required | R25407 rss_on_hard_limit | kernel numerics (q03) |
| Q25408 | stat_compare_in_condition | R25407 rss_on_hard_limit | kernel numerics (q03) |
| Q25503 | implicit_float_format_conversion | R25503 float_class_crossing | kernel numerics (q03) |
| Q25506 | float_equality | R25506 float_equality | kernel numerics (q03, book 4.2) |
| Q25507 | float_tolerance_below_error | R25507 tolerance_under_error | kernel numerics (q03) |
| Q25610 | store_mode_stateful_on_var | R25610 stateful_mode_on_var | kernel numerics (q03) |
| Q25705 | shape_mismatch | R25705 shape_mismatch | kernel numerics (q03) |
| Q25816 | try_in_cleanup_body | R25816 error_in_cleanup | kernel error-in-cleanup predicate (L4 C3) |
| Q26601 | engine_value_class_untrusted | R26601 unchecked_in_const | kernel producer check (q11-12) |
| Q26602 | engine_dependency | none | no engine product exists (U-D2, q11-12); no successor |
| Q26611 | scenario_evidence_as_proof | R26611 evidence_below_proved | scenario core is kernel (q11-9) |
| Q26612 | scenario_seed_missing | R26612 seed_missing | scenario core is kernel |
| Q26613 | scenario_noise_unstated | R26613 noise_model_missing | scenario core is kernel |
| Q26614 | scenario_fault_target_unknown | R26614 fault_target_kind | scenario core is kernel |
| Q26615 | scenario_expect_unbounded | R26615 expect_unbounded | scenario core is kernel |

## nov14 additions (round 1 decisions; numbers verified unused in CODES.md, RENUMBER.md and the decision files)

| code | slug | owner | tier | decision and family |
|---|---|---|---|---|
| C50303 | net_type_mismatch | cuprite | v0 | nov14 round 1, decision N14-C14, ERC E3; family 503 |
| C50312 | pull_path_not_waivable | cuprite ERC E3 | v0 | decision N14-L799; family 503; numbered 312, not the next free number 50304, so that the far-side family sits together after the held C50310 bus_far_side_member and C50311 port_role_part_collision (K30 rule 7 sequence is kept for the rows that land) |
| C53125 | facet_value_out_of_range | cuprite facet read | v0 | decisions N14-L797, N14-L909, N14-L910; family 531 |
| C53110 | board_declaration_missing | cuprite | v0 | nov14 round 1, decision N14-C4; family 531 |
| C53111 | series_pin_placed_twice | cuprite | v0.5 | nov14 round 1, decision N14-C15; family 531 |
| C53112 | series_part_not_two_terminal | cuprite | v0.5 | nov14 round 1, decision N14-C15; family 531 |
| C53113 | bus_role_unpaired | cuprite | v0.5 | nov14 round 1, decision N14-C15; family 531 |
| C53114 | bus_signal_redeclared | cuprite | v0.5 | nov14 round 1, decision N14-C15; family 531 |
| C53306 | net_tie_without_bond | cuprite | v0 | nov14 round 1; family 533 |
| C53504 | alternate_unbenched | kernel bench join (cuprite) | v0 | nov14 round 1; family 535 |
| C53603 | layout_netlist_mismatch | cuprite | v0 | nov14 round 1, decision N14-C1; family 536 |
| C53604 | mech_layout_mismatch | cuprite | v0 | nov14 round 1, decision N14-C1; family 536 |
| C53728 | chopper_sink_short | cuprite | v0 | nov14 round 1, decision N14-C9; family 537 |
| C53605 | layout_format_unsupported | cuprite | v0 | nov14 round 2, decision N14-C16; family 536 |
| C53729 | regen_trip_in_supply_band | cuprite | v0 | nov14 round 2, decision N14-C21; family 537 |
| G22304 | adc_sequential_sampling | galena | v0 | nov14 round 2 (galena); family 223 |
| G30111 | shared_second_writer | galena | v0 | nov14 round 2 (galena); family 301 |
| G60202 | on_full_policy_missing | galena | v0 | nov14 round 2 (galena); family 602 |
| G70109 | model_reads_impl | galena | v0 | nov14 round 2 (galena); family 701 |
| G70303 | state_runs_while_off | galena | v0 | nov14 round 2 (galena); family 703 |
| H52017 | fastened_hole_off_axis | hematite | v0 | nov14 round 2 (hematite); family 520 |
| M00125 | manifest_incomplete | tools (cli) | v0 | nov14 round 2 (kernel); family 001 |
| Q07118 | nvm_program_unreachable | quartzite | v0 | nov14 round 2 (quartzite); family 071 |
| Q07119 | fact_revision_id_missing | quartzite | v0 | nov14 round 2 (quartzite); family 071 |
| Q07120 | region_capability_unknown | quartzite | v0 | nov14 round 2 (quartzite); family 071 |
| Q07121 | fact_clock_node_missing | quartzite | v0 | nov14 round 2 (quartzite); family 071 |
| Q07122 | architecture_unsupported | quartzite | v0 | nov14 round 2 (quartzite); family 071 |
| Q22205 | storage_history_unlocked | quartzite | v0.5 | nov14 round 2 (quartzite); family 222 |
| Q29204 | extern_export_unreached | quartzite | v0.5 | nov14 round 2 (quartzite); family 292 |
| Q33602 | commit_after_event | quartzite | v0 | nov14 round 2 (quartzite); family 336 |
| Q34427 | tick_timer_not_compare | quartzite | v0 | nov14 round 2 (quartzite); family 344 |
| Q34428 | stall_read_faults | quartzite | v0 | nov14 round 2 (quartzite); family 344 |
| Q34429 | runtime_cache_required | quartzite | v0 | nov14 round 2 (quartzite); family 344 |
| Q34623 | timing_helper_interval_missing | quartzite | v0.5 | nov14 round 2 (quartzite); family 346 |
| Q34625 | timing_mpu_cost_missing | quartzite | v0 | nov14 round 6 (D6 final, hwx5-V-05); family 346 |
| Q82107 | image_format_unmet | quartzite | v0 | nov14 round 2 (quartzite); family 821 | 
| Q82108 | fault_slot_bound | quartzite | v0 | sim spec vet rulings (R-B, F2); family 821 |
| Q84422 | extern_header_mismatch | quartzite | v0.5 | nov14 round 2 (quartzite); family 844 |
| Q88007 | placement_not_executable | quartzite | v0 | nov14 round 2 (quartzite); family 880 |
| Q88008 | region_access_width | quartzite | v0 | nov14 round 2 (quartzite); family 880 |
| R26207 | carry_id_duplicate | regolith (kernel) | v0 | nov14 round 2 (kernel); family 262 |
| T50217 | returns_step_fallout | testing | v0.5 | nov14 round 2 (kernel); family 502 |
| Q07009 | hardware_absent | quartzite (qz, s32 stage 0) | v0 | nov14 round 1, decision N14-Q2, N14-Q13 |
| Q07115 | fact_cache_line_missing | quartzite (qz, s32 stage 0) | v0 | nov14 round 1 |
| Q07116 | fact_cycle_counter_missing | quartzite (qz, s32 stage 0) | v0 | nov14 round 1 |
| Q07117 | fact_wake_latency_missing | quartzite (qz, s32 stage 0) | v0 | nov14 round 1, decision N14-Q8 |
| Q07216 | decision_startup_identity_missing | quartzite (qz, s32 stage 0) | v0 | nov14 round 1, decision N14-Q13 |
| Q10211 | waiver_expires_missing | quartzite (qz, s32 stage 1) | v0 | nov14 round 1 |
| Q22203 | storage_layout_changed_same_version | quartzite (qz, s32 stage 2) | v0.5 | nov14 round 1 |
| Q22204 | storage_version_regressed | quartzite (qz, s32 stage 2) | v0.5 | nov14 round 1 |
| Q25306 | calibrate_without_residual | quartzite (qz, s32 stage 2) | v0 | nov14 round 1 |
| Q27213 | decision_cal_invalid_missing | quartzite (qz, s32 stage 2) | v0 | nov14 round 1 |
| Q27214 | cal_field_unsourced | quartzite (qz, s32 stage 2) | v0 | nov14 round 1 |
| Q29203 | extern_contract_incomplete | quartzite (qz, s32 stage 2) | v0.5 | nov14 round 1 |
| Q33109 | sleep_loses_live_storage | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q8 |
| Q33110 | region_requires_unmet | quartzite (qz, s32 stage 3) | v0 | nov14 round 1 |
| Q34421 | idle_mode_stops_source | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q8 |
| Q34423 | timing_counter_absent | quartzite (qz, s32 stage 3) | v0 | nov14 round 1 |
| Q34424 | runtime_service_unplaceable | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q2 |
| Q34425 | mode_entry_count | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q10 |
| Q34426 | mode_power_missing | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q10 |
| Q37224 | decision_unreferenced_part_missing | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q2 |
| Q38003 | hidden_alloc | quartzite (qz, s32 stage 3) | v0 | nov14 round 1, decision N14-Q2 |
| Q48519 | image_version_not_increased | quartzite (qz, s32 stage 4) | v0.5 | nov14 round 1 |
| Q84420 | runtime_ledger_escape | quartzite (qz, s32 stage 8) | v0 | nov14 round 1, decision N14-Q2 |
| Q84421 | extern_object_escapes | quartzite (qz, s32 stage 8) | v0.5 | nov14 round 1 |
| Q88006 | region_unavailable_at_crt0 | quartzite (qz, s32 stage 8) | v0 | nov14 round 1 |
| Q88103 | helper_call_unbudgeted | quartzite (qz, s32 stage 8) | v0 | nov14 round 1 |
| Q88105 | frame_exceeds_declared | quartzite (qz, s32 stage 8) | v0 | nov14 round 1 |
| Q98002 | lowering_shape_missed | quartzite (qz, s32 stage 9) | v0.5 | nov14 round 1 |
| T50503 | world_model_absent | testing (`lithos test`) | v0 | nov14 round 1, decision N14-Q13; family 505 | 
| T50504 | p_claim_inexact_variates | testing (`lithos test`) | v0 | sim spec vet rulings (R-E, F24); family 505 |
| R26345 | erasure_violated | kernel (conformance differential build, CANON K80) | v0 | nov14 round 1, decision N14-Q18; family 263, next free per the v23 list |
| R26206 | schedule_unsettled | cli (`lithos check` scheduling) | v0 | nov14 round 1, decision N14-L4; family 262 |
| R26346 | correction_without_refutation | kernel | v0 | nov14 round 1, decision N14-L9; family 263 |
| R25414 | operand_outside_domain | kernel (affine engine) | v0 | nov14 round 1; family 254 |
| T50215 | eol_step_fallout | cli (`check --release`) | v0.5 | nov14 round 1, decision N14-L12; family 502 |
| T50308 | serial_uid_mismatch | bench runner | v0.5 | nov14 round 1; family 503 |
| R10103 | unit_bare_si_prefix | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (successor of Q10101); family 101 |
| R00814 | carry_schema_invalid | kernel (carry reader, stage 0) | v0 | r2 decider, decision N14-L316 (split from R26004); family 008 |
| R25416 | stat_in_bound_position | kernel (affine engine) | v0 | r2 decider, decision N14-L316 (split from R25407); family 254 |
| Q34134 | shared_rmw_split | quartzite (qz, s32 stage 3) | v0 | r2 decider, decision N14-Q174; family 341, next free per the v23 list |
| Q34511 | ring_hold_exceeds_half_period | quartzite (qz, s32 stage 3) | v0 | r2 decider, decision N14-Q173; family 345 |
| Q26416 | filter_sections_mismatch | quartzite (qz, s32 stage 2) | v0 | r2 decider, decision N14-Q180; family 264, next free per the v23 list |
| G70110 | device_model_guard_overlap | galena (stage 7) | v0 | r2 decider, decision N14-M223; family 701 |
| G70111 | regfield_range_multiword | galena (stage 7) | v0 | r2 decider, decision N14-M228; family 701 |
| C50103 | internal_node_split | cuprite (ERC E1) | v0 | r2 decider, decision N14-C98 (split from C50101); family 501, next free per the v23 list |
| R10104 | unit_compound_suffix | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (successor of Q10102); family 101 |
| R10105 | literal_prefix_case_confusable | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (successor of Q10103); family 101 |
| R10106 | name_case_invalid | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S19, N14-S21 (CST check); family 101 |
| R10205 | precedence_undefined_between_groups | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S21 (successor of Q10201); family 102 |
| R10206 | comparison_chained | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (parser); family 102 |
| R10207 | operator_whitespace_asymmetric | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (lexer); family 102 |
| R10208 | unit_type_parens | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S1 (successor of Q10337; CST check); family 102 |
| R10209 | elab_list_empty | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (parser); family 102 |
| R10210 | argument_positional_after_named | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S3 (parser); family 102 |
| R10211 | terminator_mismatch | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S4 (CST check); family 102 |
| R10212 | keyword_near_miss | regolith (shared grammar, stage 1) | v0 | nov14 round 1, decision N14-S7, N14-S9 (parser); family 102 |
| R10321 | sugar_core_spelling_refused | regolith or the product front end (after name resolution where the territory needs a facet) | v0 | nov14 round 1, decision N14-S8, N14-S16 (parser or product front end); family 103 |
| T50216 | note_outside_wc | testing (bench runner) | v0.5 | nov14 fixup; family 502 |
| G60302 | rdw_missing -> read_during_write_missing | galena | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| H52011 | bulk_footprint_exceeds_contact -> conduct_footprint_exceeds_contact | hematite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| F50607 | pump_share_refuted -> speed_sync_refuted | fluorite (emitter quartzite) | v0 | nov14 slug rename, number unchanged (decision N14-S7, CANON K65) |
| F50608 | pump_share_unproved -> speed_sync_unproved | fluorite (kernel ledger join) | v0 | nov14 slug rename, number unchanged (decision N14-S7, CANON K65) |
| Q08103 | release_panic_rung_missing -> release_panic_step_missing | quartzite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| Q18213 | rung_needs_missing -> step_needs_missing | quartzite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| Q18214 | rung_cycle -> step_cycle | quartzite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| C51901 | rung_unobservable -> step_unobservable | cuprite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| C53601 | ladder_order_conflict -> bringup_order_conflict | cuprite | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| G60301 | rdw_across_domains -> read_during_write_across_domains | galena | v0 | nov14 slug rename, number unchanged (decision N14-S7) |
| R10214 | spelling_retired -> other_language_word | regolith | v0 | slug rename, number unchanged (decision N14-M276) |
| Q33106 | heartbeat_unrooted -> heartbeat_outside_watchdog | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q34247 | wait_waker_dormant_for_good -> waker_stopped_by_mode | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q34435 | dormant_background -> mode_stops_background | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q34707 | handler_error_escapes -> error_escapes | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q37223 | mode_without_live_leaf -> mode_without_watched_task | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q43001 | resource_taken_twice -> claimed_twice | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q43007 | linear_value_leaked -> handle_not_given_back | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q43019 | one_shot_taken_as_output -> one_shot_as_output | quartzite | v0 | slug rename, number unchanged (decision N14-M276) |
| Q10347 | watchdog_block_retired | quartzite | v0 | retired, no successor: the block never shipped and `watchdog` heads the line of 21.4 (decision N14-M276) |
| C50302 | pull_path_count -> pull_wrong | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C50401 | rail_source -> supply_back_fed | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C50402 | power_in_unrailed -> supply_pin_unfed | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C51301 | facet_mismatch -> part_facts_differ | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C51401 | untyped_value -> tolerance_missing | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C52101 | rail_group_split -> supply_group_split | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C52201 | af_illegal -> pin_function_missing | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C52202 | af_conflict -> pin_function_taken | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53102 | addr_unstrapped -> address_pin_open | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53115 | port_pin_map -> port_pins_wrong | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53116 | regulator_envelope -> regulator_out_of_range | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53123 | facet_value_nonpositive -> value_not_positive | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53125 | facet_value_out_of_range -> value_out_of_range | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53701 | settle_window -> current_sampled_early | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53704 | family_variant_unresolved -> part_name_ambiguous | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53707 | sense_range -> current_range_short | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53708 | adc_source_impedance -> converter_source_weak | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53726 | switching_band_missing -> switching_facts_missing | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53731 | shunt_lines_wrong | cuprite | v0 | new with page 6 of cuprite 1.0 (decision N14-M277); family 537 |
| C53732 | board_require_refuted | cuprite | v0 | new with page 5 of cuprite 1.0 (decision N14-M277); family 537 |
| C53813 | hard_fault_row_missing -> bridge_off_time_missing | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| C53814 | ocp_deglitch_slow -> short_ended_late | cuprite | v0 | slug rename, number unchanged (decision N14-M277) |
| M00104 | argument_unresolved -> word_unknown | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00113 | toolchain_mismatch -> newer_release_needed | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00114 | flash_failed -> board_not_written | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00117 | package_version_unresolved -> package_unknown | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00122 | engine_absent -> program_missing | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00124 | fmt_noncanonical -> not_formatted | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00125 | manifest_incomplete -> project_invalid | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00127 | flash_port_unsupported -> no_way_to_write | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| M00129 | unchecked_denied -> open_row_denied | tools | v0 | slug rename, number unchanged (decision N14-M277) |
| Q03305 | dma_streams_exhausted -> dma_channels_exhausted | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q03306 | vector_unknown -> source_unknown | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07101 | fact_pin_polarity_missing -> pin_use_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07126 | facts_contradict | quartzite | v0 | new with page 16 of quartzite 1.0 (decision N14-M277); family 071 |
| Q07127 | field_store_unsafe | quartzite | v0 | new with page 16 of quartzite 1.0 (decision N14-M277); family 071 |
| Q07203 | decision_input_bounce_missing -> bounce_unknown | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07206 | decision_uart_frame_missing -> serial_frame_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07207 | decision_i2c_speed_missing -> i2c_speed_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07208 | decision_spi_sck_missing -> sck_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07211 | decision_tx_queue_missing -> serial_queue_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07216 | decision_startup_identity_missing -> startup_identity_undecided | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q07217 | serial_queue_too_small | quartzite | v0 | new with page 9b of quartzite 1.0 (decision N14-M277); family 072 |
| Q10207 | waiver_because_missing -> waiver_reason_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q17203 | policy_relaxation_unwaived -> policy_loosened_without_waiver | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q18212 | expect_not_probe -> expect_inside_program | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q20001 | tier_type_feature_not_in_tier -> type_not_allowed_here | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q20325 | transition_not_on_mut | quartzite | v0 | new with page 7 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20326 | store_into_let | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20327 | arguments_mismatch | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20328 | value_unused | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20329 | circular_definition | quartzite | v0 | new with page 5 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20330 | argument_not_constant | quartzite | v0 | new with page 21 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20331 | parameter_without_lender | quartzite | v0 | new with page 7 of quartzite 1.0 (decision N14-M277); family 203 |
| Q20332 | type_argument_missing | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 203 |
| Q21301 | layout_packed_not_byte_multiple -> byte_order_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q21302 | layout_width_differs | quartzite | v0 | new with page 5a of quartzite 1.0 (decision N14-M277); family 213 |
| Q21303 | enum_value_invalid | quartzite | v0 | new with page 5 of quartzite 1.0 (decision N14-M277); family 213 |
| Q21304 | type_without_bytes | quartzite | v0 | new with page 5a of quartzite 1.0 (decision N14-M277); family 213 |
| Q25512 | pct_literal_unitless -> percent_sign_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25514 | pct_range_invalid -> range_invalid | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25522 | duty3_field_invalid -> fields_mismatch | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25530 | not_printable | quartzite | v0 | new with page 4a of quartzite 1.0 (decision N14-M277); family 255 |
| Q25604 | hyst_band_empty -> hyst_edges_crossed | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25609 | store_mode_period_unknown -> period_unknown | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25611 | hyst_trip_outside_tolerance -> hyst_point_too_far | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25613 | store_mode_feed_spelling -> hyst_is_fed | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25810 | try_none_into_optional_ok -> type_argument_is_outcome | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q25831 | match_case_missing | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 258 |
| Q25832 | match_arm_never_reached | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 258 |
| Q25833 | missing_return | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 258 |
| Q25834 | function_without_body | quartzite | v0 | new with page 6 of quartzite 1.0 (decision N14-M277); family 258 |
| Q26202 | require_unproved -> require_reads_running_value | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q26701 | module_cycle -> package_cycle | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q27206 | decision_debounce_rounding_missing -> debounce_not_whole_stores | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q27209 | decision_part_mode_missing -> part_mode_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q27211 | decision_hyst_trip_tolerance_missing -> trip_within_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q27212 | part_mode_not_legal -> part_mode_unknown | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q29205 | type_not_for_c | quartzite | v0 | new with page 19 of quartzite 1.0 (decision N14-M277); family 292 |
| Q29206 | c_function_has_two_callers | quartzite | v0 | new with page 19 of quartzite 1.0 (decision N14-M277); family 292 |
| Q31105 | routed_channel_read_without_stream -> read_without_eos | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q33108 | kick_period_unreachable -> watchdog_time_unreachable | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q33301 | event_source_bound_twice -> source_bound_twice | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34123 | error_dropped_on_return -> error_dropped | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34135 | lock_in_lock | quartzite | v0 | new with page 11 of quartzite 1.0 (decision N14-M277); family 341 |
| Q34136 | aged_object_locked | quartzite | v0 | new with page 13 of quartzite 1.0 (decision N14-M277); family 341 |
| Q34203 | loop_unbounded_in_budgeted -> loop_without_bound | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34207 | await_until_unbounded_in_budgeted -> condition_without_limit | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34208 | await_event_unbounded_in_budgeted -> wait_without_limit | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34215 | wait_object_two_waiters -> event_used_twice | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34248 | limit_too_short | quartzite | v0 | new with page 11 of quartzite 1.0 (decision N14-M277); family 342 |
| Q34249 | await_cond_has_effect | quartzite | v0 | new with page 11 of quartzite 1.0 (decision N14-M277); family 342 |
| Q34250 | await_event_not_alone | quartzite | v0 | new with page 11 of quartzite 1.0 (decision N14-M277); family 342 |
| Q34301 | wdt_window_below_alive_gap -> watch_time_too_short | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34303 | wdt_task_listed_twice -> task_watched_twice | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34304 | wdt_manual_kick -> watchdog_kick_in_program | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34307 | wdt_unstoppable_undeclared -> watchdog_runs_unnamed | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34308 | wdt_startup_exceeds_window -> startup_too_long | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34311 | wdt_event_task_window_missing -> watch_time_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34404 | runtime_fpu_on_core_without_fpu -> float_unit_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34431 | time_source_capability_missing -> tick_timer_unfit | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34435 | mode_stops_background -> background_cannot_stop | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34439 | mode_entry_in_background | quartzite | v0 | new with page 10b of quartzite 1.0 (decision N14-M277); family 344 |
| Q34511 | ring_hold_exceeds_half_period -> ring_deadline_too_long | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34512 | bus_pause_too_long | quartzite | v0 | new with page 9b of quartzite 1.0 (decision N14-M277); family 345 |
| Q34605 | timing_runtime_handler_budget_missing -> instruction_time_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34708 | on_error_consecutive_limit_missing -> consecutive_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34712 | storm_unhandled -> edge_spacing_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34716 | arm_and_fire_one_release -> fire_without_await | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34801 | data_age_exceeded -> age_too_short | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34808 | tick_resolution_rounds_deadline -> period_not_whole_ticks | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q34810 | rate_enforcement_loses_data -> spacing_loses_data | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q37201 | decision_task_budget_missing -> budget_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q37202 | decision_watchdog_missing -> watchdog_missing | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q37203 | decision_reset_cause_unread -> reset_cause_unread | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q37210 | unsupervised_context -> task_not_watched | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q43014 | retained_without_type -> retained_lent | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q43016 | pwm_rate_unrepresentable -> rate_unreachable | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q43018 | sample_time_not_in_facet -> sample_time_too_long | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| Q43021 | claim_not_at_top_level | quartzite | v0 | new with page 7 of quartzite 1.0 (decision N14-M277); family 430 |
| Q43022 | outputs_never_enabled | quartzite | v0 | new with page 9c of quartzite 1.0 (decision N14-M277); family 430 |
| Q43104 | exit_state_unspecified | quartzite | v0 | new with page 7 of quartzite 1.0 (decision N14-M277); family 431 |
| Q43105 | another_handle_in_name | quartzite | v0 | new with page 7 of quartzite 1.0 (decision N14-M277); family 431 |
| Q84423 | extern_relocation_unsupported -> extern_object_unfit | quartzite | v0 | slug rename, number unchanged (decision N14-M277) |
| R10104 | unit_compound_suffix -> unit_without_brackets | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R10205 | precedence_undefined_between_groups -> brackets_missing | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R10207 | operator_whitespace_asymmetric -> blanks_uneven | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R10212 | keyword_near_miss -> word_misspelt | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R10213 | construct_not_in_tier -> form_of_later_version | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R10215 | semicolon_missing | regolith | v0 | new with page 2 of quartzite 1.0 (decision N14-M277); family 102 |
| R10216 | bracket_unclosed | regolith | v0 | new with page 2 of quartzite 1.0 (decision N14-M277); family 102 |
| R10217 | limit_exceeded | regolith | v0 | new with page 22b of quartzite 1.0 (decision N14-M277); family 102 |
| R10218 | line_belongs_to_program | regolith | v0 | new with page 1 of quartzite 1.0 (decision N14-M277); family 102 |
| R20102 | kind_ambiguous_type -> unit_without_number | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R20203 | duplicate_name | regolith | v0 | new with page 1 of quartzite 1.0 (decision N14-M277); family 202 |
| R20204 | member_unknown | regolith | v0 | new with page 1 of quartzite 1.0 (decision N14-M277); family 202 |
| R25006 | restricted_unchecked -> check_missing | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25214 | wrap_ordered -> angle_goes_round | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25223 | fixed_width_over_64 -> int_width_invalid | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25303 | absolute_in_delta_position -> point_and_difference_mixed | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25314 | angle_exponent_mismatch -> angle_unit_mismatch | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25315 | unit_alias_collision -> unit_name_taken | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25403 | interval_as_number -> range_as_number | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25406 | side_as_bool -> end_not_chosen | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25415 | interval_half_open_quantity -> range_end_open | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25610 | stateful_mode_on_var -> mode_needs_static | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25705 | shape_mismatch -> array_length_differs | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R25901 | outside_validity_domain -> temperature_not_covered | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R26343 | residual_open_at_release -> release_refused | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| R26344 | waiver_ceiling_exceeded -> too_many_waivers | regolith | v0 | slug rename, number unchanged (decision N14-M277) |
| T10101 | skip_unwaived -> skip_without_waiver | testing | v0 | slug rename, number unchanged (decision N14-M277) |
| T10102 | unnamed_expect -> expect_without_name | testing | v0 | slug rename, number unchanged (decision N14-M277) |
| T10103 | test_unbounded -> duration_missing | testing | v0 | slug rename, number unchanged (decision N14-M277) |
| T10105 | test_cannot_fail | testing | v0 | new with page 17 of quartzite 1.0 (decision N14-M277); family 101 |
| T20101 | fault_not_in_class -> fault_not_possible_here | testing | v0 | slug rename, number unchanged (decision N14-M277) |
| T50503 | world_model_absent -> no_model | testing | v0 | slug rename, number unchanged (decision N14-M277) |
| C53107 | reserved_name | cuprite | v0 | retired, no successor: every word may be the name of a thing on a board (quartzite 2.2) (decision N14-M277) |
| Q25204 | angle_electrical_as_mechanical | quartzite | v0 | retired, no successor: 1.0 has one type of angles that go round, `rot2<u16>`; which angle it is says the name (decision N14-M277) |
| Q25702 | group_add_group | quartzite | v0 | retired, no successor: the sum of two angles that go round is one (decision N14-M277) |
| Q25703 | group_times_scalar | quartzite | v0 | retired, successor `R25214 angle_goes_round` (decision N14-M277) |
| Q26503 | aw_kind_reserved | quartzite | v0 | retired, no successor: `PidCfg` has no such field, there is one way to hold the integral (decision N14-M277) |
| Q26504 | aw_gain_out_of_range | quartzite | v0 | retired, successor `Q26201 require_refuted` (decision N14-M277) |
| Q26505 | pid_limits_invalid | quartzite | v0 | retired, successor `Q26201 require_refuted` (decision N14-M277) |
| Q26506 | rate_step_below_grid | quartzite | v0 | retired, successor `Q26201 require_refuted` (decision N14-M277) |
| Q34005 | effect_fpu_in_interrupt_unsaved | quartzite | v0 | retired, no successor: a Cortex-M4F saves the registers of its floating point unit by itself, so a handler may use `f32` (decision N14-M277) |
| Q34204 | loop_unbounded_in_lock | quartzite | v0 | retired, successor `Q34203 loop_without_bound` (decision N14-M277) |
| Q34210 | release_cycle_unanchored | quartzite | v0 | retired, successor `Q34220 wait_no_wake_action` (decision N14-M277) |
| Q34213 | loop_suspending_unbounded_in_budget | quartzite | v0 | retired, successor `Q34203 loop_without_bound` (decision N14-M277) |
| Q34305 | wdt_kick_from_handler | quartzite | v0 | retired, successor `Q34304 watchdog_kick_in_program` (decision N14-M277) |
| Q34406 | priority_levels_exhausted | quartzite | v0 | retired, no successor: levels that are too many are joined (10.4) (decision N14-M277) |
| Q34705 | every_body_never_ends | quartzite | v0 | retired, successor `Q34203 loop_without_bound` (decision N14-M277) |
| Q34715 | one_shot_holder_restartable | quartzite | v0 | retired, no successor: 1.0 has no `restart` (decision N14-M277) |
| Q34802 | data_age_background_reader | quartzite | v0 | retired, no successor: the age is asked at every read, whoever reads (decision N14-M277) |
| Q34805 | interarrival_unknown_event_task | quartzite | v0 | retired, no successor: the row is open, `starts_can_pile_up` (12.5) (decision N14-M277) |
| Q43010 | linear_handle_live_at_exit | quartzite | v0 | retired, no successor: 1.0 has no `exit to` and no `shutdown`; a claim holds for the whole program (decision N14-M277) |
| Q43011 | restart_drops_lend | quartzite | v0 | retired, no successor: 1.0 has no `restart`; a transfer that is left behind is `Q43007` (decision N14-M277) |
| Q43020 | one_shot_paths_not_independent | quartzite | v0 | retired, no successor: a channel has one holder, and one store moves one pin (decision N14-M277) |
| Q98003 | fp_instruction_without_fpu | quartzite | v0 | retired, no successor: a Cortex-M4F saves the registers of its floating point unit by itself, also around a C function (decision N14-M277) |
| R20103 | angle_untyped | regolith | v0 | retired, no successor: an angle is written with its unit like every quantity, and a unit without a number is R20102 (decision N14-M277) |
| R20202 | import_shadowed | regolith | v0 | retired, successor `R20203 duplicate_name` (decision N14-M277) |
| R25210 | wire_int_arithmetic | regolith | v0 | retired, no successor: a number with an order of bytes is read as its number (decision N14-M277) |
| R25211 | byte_order_store | regolith | v0 | retired, no successor: a store turns the bytes where the orders differ (decision N14-M277) |
| T50101 | level_cannot_run | testing | v0 | retired, no successor: a test names no place; it runs on the simulated board, and `test bringup` on the real one (decision N14-M277) |

## Dropped, reserved, vacant and free

- Dropped (no number, no retired row): `Q10346`: alias of Q34304 wdt_manual_kick (a written kick()).
- Dropped (no number, no retired row; R23-3, quartzite R2-D23): `Q00813`, `Q10345`, `Q10348`, `Q27301`, `Q34126`, `Q34127`, `Q34128`, `Q34129`, `Q34130`, `Q34131`, `Q34132`, `Q34133`, `Q34246`, `Q34409`, `Q34410`, `Q34411`, `Q34412`, `Q34413`, `Q34415`, `Q34419`, `Q34507`, `Q34508`, `Q34509`, `Q34510`, `Q34816`, `Q34817`, `Q37211`, `Q37217`, `Q37218`, `Q37219`, `Q37221`.
- Vacant: `C53105`: phantom; never assigned (RENUMBER Z12).
- Vacant: `C53902`: alias of fit_unpinned; vacant (K30 rule 6).
- Vacant: `G60403`: adc_window_empty was a second code for C53701; vacant.
- Vacant: `G20101`: unknown_name before edition 0.1; the rule is R20201 name_unresolved; vacant.
- Vacant: `G22104`: never assigned; vacant.
- Vacant: `G30301`: never assigned; vacant.
- Added in nov14 (galena stage, tier v0, never assigned before): `G20501 port_unbound`, `G20502 elab_arg_missing`, `G20503 binding_positional`, `G20504 binding_duplicate` (new family 205, inst binding); `G30203 sync_source_unregistered`, `G30204 sync_hold_short`, `G30205 gray_not_single_step`, `G30206 sync_reconvergence` (family 302, synchronizers; next free `G30207`); `G40301 comb_cycle`, `G40302 comb_path_unassigned` (new family 403, combinational structure).
- Next free number per family touched in v23: `C50103`, `C50303`, `C50403`, `C51005`, `C51103`, `C53728`, `C53816`, `G10002`, `G30203`, `H10002`, `Q07115`, `Q10351`, `Q18216`, `Q26416`, `Q26707`, `Q33109`, `Q33311`, `Q34134`, `Q34247`, `Q34818`, `Q37224`, `Q43019`, `Q44103`, `Q45911`, `Q48519`, `Q51107`, `Q68202`, `R25316`, `R26345`.

## r3 allocations (edition 0.1, ticket ~PK3D574)

Numbers proposed by the r3 packages (tickets ~S47N490, ~DAGZFH1, ~X6J5VT2, ~PK3D574) and confirmed here against CODES.md, this file and every retired, dropped and vacant number: no collision. Each is seq = max existing + 1 in its family (K30 rule 2), or the next-free number this file already listed for v23.

- regolith: `R10213 construct_not_in_tier`, `R10214 spelling_retired`, `R20202 import_shadowed` (decision N14-L358, new kernel codes with a closed table argument); `R25417 rel_of_zero_nominal` (N14-L367); `R25907 spread_cycle`, `R25908 spread_kind_differs` (N14-L347); `R26347 assumed_import_unmarked`, `R26348 assumed_import_mark_unused` (N14-L366).
- `R26346` has one name, `correction_without_refutation` (N14-L9). The second name an r3 package reported, `read_set_incomplete`, was proposed in N14-L316 and not added; no renumber is needed.
- tools: `M00128 policy_exceeds_workspace` (N14-L356).
- cuprite: `C53118 axis_malformed`, `C53119 case_space_exceeds_cap` (N14-C108); `C53120 refdes_conflict` (N14-C146); `C53816 one_shot_unsafe`, `C53817 one_shot_row_missing` (N14-C139; `C53816` was the v23 next-free number of family 38).
- hematite: `H51702 in_plane_transverse_unmodelled` (N14-H53). fluorite: `F51409 area_exceeds_surface` (N14-F59).
- quartzite: `Q06111 can_fd_loop_delay`, `Q27215 decision_nvm_policy_missing`, `Q34438 handle_live_in_foreign_case` (N14-Q212); `Q20318 fact_unknown` (N14-Q186); `Q20319 waiver_slug_unknown` (N14-Q194); `Q25612 hyst_edge_not_certain`, `Q25613 store_mode_feed_spelling` (N14-Q201); `Q25714 kernel_approx_unbounded` (N14-Q214); `Q34030 context_class_not_admitted` (N14-Q191); `Q34436 mode_case_duplicate`, `Q34437 mode_case_missing` (N14-Q192); `Q34714 overrun_skip_not_commit_group` (N14-Q189); `Q34715 one_shot_holder_restartable`, `Q34716 arm_and_fire_one_release`, `Q34717 one_shot_armed_outside_mode`, `Q37225 loaded_part_not_loaded`, `Q37226 decision_unloaded_missing`, `Q43019 one_shot_taken_as_output`, `Q43020 one_shot_paths_not_independent` (N14-Q190; `Q43019` was the v23 next-free number); `Q34818 source_lost_unhandled`, `Q34819 angle_exceeds_mark_pitch` (N14-Q193; `Q34818` was the v23 next-free number); `Q64501 budget_estimate_exceeded` (N14-Q215); `Q84423 extern_relocation_unsupported` (N14-Q222); `Q94421 image_object_unprovenanced` (N14-Q221).
- Not yet applied: the retirements that N14-L358 names (the `Q*0001` tier codes into `R10213`, the `spelling_*` codes into `R10214`, `Q26703` into `R20202`, the product source codes into `R25903`) and the plan decision 1 folds (`H52401`, `H52402`, `F52009`, `G50201`). Each moves a code to the retired table and its case to `archive/`; until then both numbers stay active.

## r4 allocations (edition 0.1, ticket ~VTBBTGT)

Numbers proposed by the r4 packages P-Q, P-L and P-H and confirmed here against CODES.md, this file and every retired, dropped and vacant number: no collision. Decision rows N14-L400..L404, N14-Q223..Q229 and N14-C151, N14-C152 were the next free ids; no row or code was renumbered.

- quartzite: `Q94503 region_bound_exceeds_budget` (N14-Q226; seq = max existing + 1 in family 945, after `Q94501 rta_deadline_miss_final`, `Q94502 budget_wcet_exceeded`).
- Retiered, numbers unchanged: `Q84421 extern_object_escapes`, `Q84422 extern_header_mismatch` from v0.5 to v0 (N14-Q217, N14-Q229).
- `Q20302 spelling_kelvin_as_delta` has no trigger left (N14-L365). It is a `spelling_*` code, so it moves with the N14-L358 folds (successor `R10214 spelling_retired`); until those are applied it stays active with its case, and its message says that no trigger remains.
- `Q10003 runtime_key_missing` has no trigger left (N14-Q264): a missing `runtime` entry is `Q34401 runtime_entry_missing` at stage 3. Successor `Q34401 runtime_entry_missing`; until the retirement is applied (the row to the retired table, the case to `archive/`) it stays active with its case, and its message says that no trigger remains.
- No new cuprite, hematite, fluorite, galena or regolith code: `C51301 facet_mismatch` gains a trigger (N14-C152), `R25414 operand_outside_domain` gains the ladder-exhaustion position (N14-L401).

## r5 galena splits (decision GA-66, owner ruling O1, 2026-12-17)

K30 rule 7 (one fix rule per code) applied to galena codes that carried a closed word list with different fix-its. Rule R23-6: the first cause keeps the number, the next free sequence numbers the others (family 703 after `G70303`, family 301 after `G30111`, family 901 after `G90107`; numbers checked unused in CODES.md and this file).

| Code | Slug | Owner | Tier | From |
|---|---|---|---|---|
| G70304 | off_level_literal | galena | v0 | cause of `G70301 safe_off_unproved` (GA-62) |
| G70305 | idle_level_literal | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70306 | enable_field_missing | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70307 | enable_not_reset_on_trip | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70308 | kill_not_trip | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70309 | heartbeat_ports | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70310 | beat_source | galena | v0 | cause of `G70301 safe_off_unproved` |
| G70311 | duty_cone_leaf_unchecked | galena | v0 | new (GA-67, owner ruling O2: a model-free duty-cone leaf blocks a release) |
| G30112 | reset_entry_count | galena | v0 | second alternative of `G30102 reset_domain_crossing` |
| G90108 | gate_outputs_split_banks | galena | v0 | note `t_co_skew` of `G90101 target_cannot_honor` |
| G90109 | block_kit_param | galena | v0 | note `block_param` of `G90101 target_cannot_honor` |
| G90110 | part_not_in_kit | galena | v0 | note `part_family` of `G90101 target_cannot_honor` |
| G90111 | clock_source_unknown | galena | v0 | note `clock_source` of `G90101 target_cannot_honor` |
| G90112 | pll_ref_set_unsupported | galena | v0 | note `pll_ref_set` of `G90101 target_cannot_honor` |

`G70301 safe_off_unproved` keeps the two off-proof outcomes `off_check_refuted` and `off_check_unproved` (K30 rule 8); `G30102 reset_domain_crossing` keeps the reset-in-another-domain trigger; `G90101 target_cannot_honor` keeps the base cause (kit lacks a primitive or feature). The vacant list of R23-8 is unchanged (owner ruling O3, GA-61): `G20101`, `G22104`, `G30301`.

## Not codes (unchanged from v22)

`std.heartbeat_watchdog`, `std.spi_adc`, `std.pwm3`, `std.Enable`, `wd.t_trip`, `reset_on`, `hold_off`, `t_hb_hold_off`, `named_carries`, `fidelity`, `t_pd`, `t_pd_margin_ratio`, `Interface@1`, `DriverConfig@1`, `LoweringManifest@1`, `watchdog.heartbeat`, `board.<bridge>.t_dead_ctl`, `board.t_after_valley`, `<subject>.fit`, `derived(dead_time)`, `pin_roles`, `t_acq`, `t_conv`, `.center`, `.outputs_disabled`, `.idle_levels`, `pct<u16>`, the `Obligation@1` keywords `part_temp` and `pump_share`, the `bounds` keys `heat`, `ambient`, `ref`, `theta_jp`, `limit`, the `Conductances@1` fields, the backend spellings `host(<producer>)`, `measured(<instrument set>)`, `cfd(<pack>)`, `fea(<pack>)`, `moc(<pack>)`; witness notes `carrier_mismatch`, `bound_mismatch`, `locked_input`, `iwdg_option_bytes`, `no_supervision_root`, `missing_fact`; spec item ids (`CU-B5`, `H14`, `E25`, `K37`); decision ids (`Q798`).
