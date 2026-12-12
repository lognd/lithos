# YY6NME3 -- quartzite audit (s16, s20-s23): decision rows and out-of-scope edits
Status: current

<!-- frob:waive DOC007 the entry to this page is ticket ~YY6NME3 and the main session's merge of its rows, not a markdown link -->

Ticket ~YY6NME3. Source findings: the quartzite_rest audit (F1-F39, sections 16, 20-23). Edits to
docs/spec/quartzite/** are applied on the ticket branch. This file holds what the ticket may not
edit: decision rows for DECISIONS.md, CODES.md changes, and other out-of-scope old/new. Linked from the ticket's changelog fragment.

## Disposition of findings

| F | Disposition | Where |
|---|---|---|
| F1 (S0) | applied: 16 rows moved out of s32 stage 0 into s32 Retired numbers with successors; 16.3 cites N14-Q149; app F.5 cites `C50901 missing_parasitic`; 16.3 E3 row also names `C50302 pull_path_count` (CODES splits open-drain pull paths from C50301). Successor for Q03503 amended to `C50302 pull_path_count` (not C50301 as the audit said). CODES.md move below | 16.3, s32, app F.5 |
| F2 | applied, smallest option: program `unused pins:` covers `no_connect` pins only; a pin under a board `unused <part>: <mode>;` line is configured to the board's mode, never restated (no new code) | 16.2 |
| F3 | applied: `via(<m>_wake)` defined in 16.2; `Wake(mode)` added to the reset-cause enum; 21.1 now says the program's `entry: via(standby_wake) { expose(..) }` | 16.2, 21.1 |
| F4 | applied: Q34615 = no interval where a budget timer is declared; Q34621 = no interval where none is; Q34619 = not per path; Q34614 = `c_bt` only | 20.2, 20.4 |
| F5 | applied as proposed | 21.2 |
| F6 | applied: Q34016 inserted; Q34110 first among the timed-hold codes (both lists); Q34243 placed after the C1 group; Q34201, Q34241 named as object-site codes | 21.1 |
| F7 | applied: Q34102 rule stated (user handlers only; driver handlers touch no hold object); hold ceilings are task levels that can still reach a handler's hardware level | 21.1 |
| F8 | applied: 22.2 clause list (trigger: `every >= d`, `remask`, `core`; vector/signal: `every >= d`, `deadline d`, `core`) with order; `btn_event` declared; Q34805 message | 22.2, 20.1 |
| F9 | applied: Q37209 is the `every` run line's; `on e` / `at angle` default `T_i`; 21.3 wording | 20.1, 21.3 |
| F10 | applied | 21.4 |
| F11 | applied: `startup d` bounds `t_boot` (Q34308); hardware timeout re-armed to at least `d`, kicks during settles only when the part's largest timeout is below `d`; none under `iwdg.start: software`; first root kick "when startup returns" | 21.4 |
| F12 | applied: derived bound `max(d, G_c)`, largest admitted gap | 21.4 |
| F13 | applied: escalate-restart unmask and its charge marked v1; v0/v0.5 outcome stated | 21.3 |
| F14 | applied: `fault_action`, `error_action`, `restart`, `limit`, `remask`, schedule absence, `every >=`, `core` in `run_line`; `sleep_fact` production (`watchdog: runs \| pauses`, not the audit's `stops`: no text uses it). `on_fault safe_state` / `halt` do not parse | 20.1, 21.1 |
| F15 | applied (both) | 21.1, 21.2 |
| F16 | applied, amended: X gets `deadline 40ms`; per-mode figure is 41 ms (`10 + 6 + 25`), not 40 | 21.3 |
| F17 | applied, amended: the audit's `N` = 1 is wrong by G.1's counting (`adc1.eos` with one tick entry has `N` = 3): `C_i` 2.573, `R_i` 4.060, `tol` 25.547, `A(t)` constant 47.03 us; the 40 us / 100 us / 1 ms body counts are unchanged. DECISIONS N14-Q66 old/new below | 21.3 |
| F18 | applied | 21.3 |
| F19 | applied | 21.3 |
| F24 | applied: `.drain_overrun(source)` added; `LevelStuck` renamed `.level_stuck` in every quartzite file (19 sites); conformance old/new below | 20.1, 22, 23.2, 27.5, 28, 31 |
| F20 | applied | 21.1, 21.3 |
| F21, F22, F25, F26, F27, F28, F30, F31, F38, F39 | applied as proposed (F28: dropped "must be written"; F38: `Q34401 runtime_entry_missing`) | various |
| F23 | applied: carried tick is its own bullet (v0.5); 20.0 says the carried kick of 21.4 is v0 | 20.4, 20.0 |
| F29 | applied: neither cleanup runs on a fault; `cancel h` is systems-only (spawn handle, 20.1:41) | 23.1, 21.1 |
| F32 | applied in part: evidence line added; B22.4 listed in App B.1. Rejected: "four keywords vs three lines" (four keywords over three lines, `signal` inside the stream line, is consistent); `wire` -> `R10204 keyword_foreign` is right (`wire` is no arrow kind word) | 22.4, app B |
| F33 | applied: [I-24]->[I-53], [I-12, I-13]->[I-34, I-43], [I-23]->[I-65], [I-34, I-69]->[I-48, I-69]; B16.3 [I-31] removed (no D.1 row covers ADC sample time) | 16.2, 16.5, 20.5, 21.4, 23.3 |
| F34 | applied: accepted line writes `count(batt_errs, max: 5 consecutive, then: reset_system) alive_on_error .yes`; "undefined" says what | 20.5 |
| F35 | applied, smallest option: the larger of written and netlist settle is used, both printed (no new code) | 16.2 |
| F36 | rejected: the `.qzp` `search clock_tree objective [..]` line is the pack signature (27.5, 27.6 use the same term); no second location | -- |
| F37 | OPEN (deferred): moving 20.6 to its own file breaks `GLOSSARY.md:820` `00_intro.md#206-program-modes`, out of scope. Do together: cut `### 20.6 Program modes` to end of `s20_.../00_intro.md` into `s20_.../06_20_6_program_modes.md`, and in GLOSSARY.md old `s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md#206-program-modes` new: the same directory, file `06_20_6_program_modes.md`, same anchor `206-program-modes` | -- |

## Decision rows (DECISIONS.md, N14 quartzite block, after N14-Q148)

Paste as is; link paths are relative to docs/spec/ (DECISIONS.md), so they are fenced here.

```text
| <a id="n14-q149"></a>N14-Q149 | The 16 quartzite board-ERC codes 16.3 already called retired are retired in s32 and the registry: `Q03502`, `Q03503`, `Q03506`-`Q03510`, `Q03515`, `Q03520`, `Q03521`, `Q07212` map to cuprite `C50301`, `C50302`, `C50501`, `C50601`, `C50801`, `C51001`, `C50901`; `Q03522`, `Q03524`, `Q03525`, `Q03527`, `Q07107` have no successor code. | 16.3 and the registry disagreed; the conformance suite would demand refusals quartzite never emits (one check, one owner, CANON K3) | [16.3](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/03_16_3_the_netlist_and_electrical_checks.md), [s32](quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md) |
| <a id="n14-q150"></a>N14-Q150 | A pin covered by a board `unused <part>: analog \| pull_down \| drive_low;` line is configured to that mode at startup; the program's `unused pins:` covers `no_connect` pins only and `Q07104 fact_unused_pin_policy_missing` fires only for those. | the mode was stated in two layers with different value sets; one fact, one owner | [16.2](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/02_16_2_entry_state_and_rails.md) |
| <a id="n14-q151"></a>N14-Q151 | `entry: via(<m>_wake)` is the program's start after a wake from resetting sleep mode `m`; `board.reset_cause` gains `Wake(mode)`, read from the facet flag that marks the wake. | 21.1 used a board-side `entry:` with items 16.2 did not define, and 20.0 I6 needs a readable cause for a wake reset | [16.2](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/02_16_2_entry_state_and_rails.md), [21.1](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/01_21_1_locks/01_shared_x_is_touched_only_inside_lock_x_q34101_lo.md) |
| <a id="n14-q152"></a>N14-Q152 | `Q37209 decision_task_deadline_missing` applies to `every` run lines; an `on e` or `at angle` run line without `deadline d` takes its minimum inter-arrival `T_i`. | 20.1 and 21.3 disagreed on the default; sporadic tasks have a natural deadline, periodic ones a program choice | [20.1](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md), [21.3](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/03_21_3_budgets_and_schedulability_rule_15/01_loop_bounds_in_a_budgeted_context_every_loop_is_.md) |
| <a id="n14-q153"></a>N14-Q153 | The run-line grammar defines `fault_action` (`reset_system \| mask_source \| restart`), `error_action`, `restart`, `limit`, `remask`, the absent schedule of a trigger target, `every >= d` and `core`; `safe_state` is an escalation target only; the sleep table's `sleep_fact` is `wake: \| runs [..] \| wakes [..] \| watchdog: runs \| pauses`; the 22.2 clause list names `every >= d`, `deadline d`, `remask` and `core` with their order. | productions were used and never defined | [20.1](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/01_20_1_tasks_and_the_run_line/01_a_task_is_a_stackless_coroutine_body_with_a_para.md), [21.1](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/01_21_1_locks/01_shared_x_is_touched_only_inside_lock_x_q34101_lo.md), [22.2](quartzite/04_execution_model/s22_hardware_wired_flow_one_arrow/00_22_hardware_wired_flow_one_arrow.md) |
| <a id="n14-q154"></a>N14-Q154 | A missing per-entry interval is `Q34615 timing_entry_skew_missing` where a budget timer is declared and `Q34621 timing_handler_entry_exit_missing` where none is; one path missing is `Q34619 timing_entry_interval_not_per_path`; `Q34614 timing_budget_timer_cost_missing` is `c_bt` only. | three codes were named for one missing fact (one error mode, one code) | [20.4](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md), [20.2](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/02_20_2_interrupt_handlers_and_vectors.md) |
| <a id="n14-q155"></a>N14-Q155 | The 21.1 wait-site precedence is total: `Q34016` follows `Q34015`; `Q34110 hold_suspend_tick_below_ceiling` precedes the other timed-hold codes; `Q34243 wait_cycle_timeouts_only` follows the C1 group; `Q34215`, `Q34201`, `Q34241` are object-site codes. | a "total" order omitted five codes; a waits call with tick and completion both below the ceiling had two codes | [21.1](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/01_21_1_locks/01_shared_x_is_touched_only_inside_lock_x_q34101_lo.md) |
| <a id="n14-q156"></a>N14-Q156 | Only tasks name a `hold` object; a user handler touching one is `Q34102 hold_on_isr_shared`; driver handlers touch none; a hold ceiling is a task level that may share a handler's hardware level. | Q34102 had a code row and a card but no rule | [21.1](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/01_21_1_locks/01_shared_x_is_touched_only_inside_lock_x_q34101_lo.md) |
| <a id="n14-q157"></a>N14-Q157 | `startup d` bounds `t_boot` (`Q34308`); a running watchdog is re-armed to a timeout of at least `d`, and generated kicks during settles occur only when the part's largest timeout is below `d`; under `iwdg.start: software` nothing kicks before the root starts the dog when startup returns. | the window, the kicks and the first-kick time were three readings of one clause | [21.4](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md) |
| <a id="n14-q158"></a>N14-Q158 | A bare `leaf c`'s derived alive bound is `max(d, G_c)`, `G_c` the largest gap of the paths its run line admits. | `max(d, T + J + R)` was always refused on a restartable or `alive_on_error .no` task | [21.4](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md) |
| <a id="n14-q159"></a>N14-Q159 | Before v1 `on_storm .escalate` ends in the system fault or the triggered task's `on_fault` (no restart: `Q34703`), and the line stays masked until reset; the escalate-restart unmask and its re-arm charge are v1. | a vector releases only handlers and triggered tasks, which cannot restart before v1 | [21.3](quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/03_21_3_budgets_and_schedulability_rule_15/01_loop_bounds_in_a_budgeted_context_every_loop_is_.md) |
| <a id="n14-q160"></a>N14-Q160 | Neither `defer` nor `errdefer` runs when a context faults; the fault path runs only the generated release steps (21.1, 23.3). | 23.1 said "every exit" without placing faults; 23.2 has no catch | [23.1](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/01_t_optional_t_e_error_union_t_e_both_at_one_level.md) |
| <a id="n14-q161"></a>N14-Q161 | A rail `settle` written in the program is optional: the rail waits the larger of it and the netlist's, and the report prints both when they differ. | "must be at least" and "the netlist's wins" were two rules; the smallest one needs no code | [16.2](quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/02_16_2_entry_state_and_rails.md) |
| <a id="n14-q162"></a>N14-Q162 | The stuck-level and FIFO-drain generated faults are `PanicCause` variants `.level_stuck(source)` and `.drain_overrun(source)`, spelled like `.storm(source)`. | `LevelStuck` was the one CamelCase cause, and the drain fault had no name | [23.2](quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/02_23_2_panics_the_finite_set.md) |
| <a id="n14-q163"></a>N14-Q163 | `measure_timer` with neither a cycle counter nor a budget timer: a test build with a `timing: measured` step is `Q34401 runtime_entry_missing`. | the case had no code | [20.4](quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md) |
```

Note: N14-Q162 and N14-Q163 are cited only here, not in the spec text (N14-Q149..Q161 are cited in the text, so they must land in DECISIONS.md for the ids to resolve).

## DECISIONS.md amendment (F17)

- N14-Q66, old: `the worked `R_i` is the solved 3.718 us (`tol` 25.205 us)` new: `the worked `R_i` is the solved 4.060 us (`tol` 25.547 us; `C_i` 2.573 us with the 20.4 cover)`

## CODES.md changes

1. Delete these 16 rows from the quartzite table (CODES.md lines 53, 54, 57-61, 66, 71-75, 77, 106, 132 at base efa1387): `Q03502`, `Q03503`, `Q03506`, `Q03507`, `Q03508`, `Q03509`, `Q03510`, `Q03515`, `Q03520`, `Q03521`, `Q03522`, `Q03524`, `Q03525`, `Q03527`, `Q07107`, `Q07212`. No conformance directory exists for any of them (checked `conformance/quartzite/`). Update the Contents counts.
2. Add to "Retired, dropped and vacant numbers", after the `Q03523` row:

```
| `Q03502` | `elec_push_pull_contention` | retired | retired -> C50301 (board ERC is cuprite's E3 (16.3, N14-Q149)) |
| `Q03503` | `elec_open_drain_no_pull_up` | retired | retired -> C50302 (board ERC is cuprite's E3 (16.3, N14-Q149)) |
| `Q03506` | `elec_net_over_pin_voltage` | retired | retired -> C50501 (board ERC is cuprite's E5 (16.3, N14-Q149)) |
| `Q03507` | `elec_output_over_input_voltage` | retired | retired -> C50801 (board ERC is cuprite's E8 (16.3, N14-Q149)) |
| `Q03508` | `elec_led_pin_current_exceeded` | retired | retired -> C50601 (board ERC is cuprite's E6 (16.3, N14-Q149)) |
| `Q03509` | `elec_led_if_max_exceeded` | retired | retired -> C50601 (board ERC is cuprite's E6 (16.3, N14-Q149)) |
| `Q03510` | `elec_port_current_exceeded` | retired | retired -> C50601 (board ERC is cuprite's E6 (16.3, N14-Q149)) |
| `Q03515` | `elec_i2c_address_collision` | retired | retired -> C51001 (board ERC is cuprite's E10 (16.3, N14-Q149)) |
| `Q03520` | `elec_adc_input_overvoltage` | retired | retired -> C50501 (board ERC is cuprite's E5 (16.3, N14-Q149)) |
| `Q03521` | `elec_gate_drive_below_rating` | retired | retired -> C50801 (board ERC is cuprite's E8 (16.3, N14-Q149)) |
| `Q03522` | `elec_gate_ringing` | retired | retired, no successor (cuprite network claim (16.3, N14-Q149)) |
| `Q03524` | `elec_rail_droop` | retired | retired, no successor (cuprite rail claim; PDN analysis a later cuprite tier (16.3, N14-Q149)) |
| `Q03525` | `elec_ldo_stability` | retired | retired, no successor (cuprite rail claim (16.3, N14-Q149)) |
| `Q03527` | `elec_rail_settle` | retired | retired, no successor (cuprite rail claim (16.3, N14-Q149)) |
| `Q07107` | `fact_fet_rds_on_rating_missing` | retired | retired, no successor (the rating voltage is a cuprite part facet read by E8 (16.3, N14-Q149)) |
| `Q07212` | `decision_net_parasitics_missing` | retired | retired -> C50901 (board ERC is cuprite's E9 (16.3, N14-Q149)) |
```

3. `Q07104 fact_unused_pin_policy_missing` message, old: `board lists unused pins and the program states no policy; write `unused pins: input pull_down \| analog` beside `runtime { }`` new: `board lists MCU pins in `no_connect` and the program states no policy; write `unused pins: input pull_down \| analog` beside `runtime { }` (pins under a board `unused` line take the board's mode, 16.2)`
4. `Q34621 timing_handler_entry_exit_missing` message, old: `handler hardware entry/exit (stacking) cost missing` new: `per-entry interval missing on a core with no budget timer (with one: Q34615 timing_entry_skew_missing)`
5. `Q34615 timing_entry_skew_missing` message, old: `budget timer without entry-skew interval` new: `budget timer declared and no per-entry interval stated`
6. `Q34805 interarrival_unknown_event_task` message, old: `inter-arrival unknown: on e task` new: `inter-arrival unknown: on e task; write e -> run t(..) every >= d`

## Other out-of-scope old/new

- lithos/registry/RENUMBER.md: add the 16 retired rows of N14-Q149 to its retired-number table in its own row format (`| Q03502 | elec_push_pull_contention | C50301 driver_contention | board ERC is cuprite's (N14-Q149) |`, and so on per the CODES rows above).
- conformance/quartzite/examples/valid/s27_092.qz lines 32-33, old: `before LevelStuck;` new: `before .level_stuck;` (comment text; mirrors 27.5, N14-Q162).
- GLOSSARY.md:820 (F37, only if the 20.6 move is done): see F37 above.
