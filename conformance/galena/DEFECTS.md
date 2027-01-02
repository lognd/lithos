# galena conformance corpus: defects

Status: current

Gaps found while transcribing [galena cards](../../docs/spec/galena/cards/CARDS.md) into this directory (layout: [lithos 11.11](../../docs/spec/lithos/11_testing/11_11_conformance_suite.md)). Nothing was run: no compiler exists yet. Nothing below was filled by guessing.

## Manifest

RESOLVED by N14-L175 (lithos 11.11 Case manifest): the runner writes the case manifest and merges the keys a printed `lithos.toml` writes, so the two-line manifests below are compatible with it (ticket CB4ZWRM). Was: the cards print no `lithos.toml`. Each runnable case carries the two-line form the cuprite cards use (`edition = "0.1"`, `[<product>] version`). It lacks the `[workspace]`, `[toolchain]` and `[policy]` keys that [10.2](../../docs/spec/lithos/10_tools/10_2_magnetite.md) requires (`M00125 project_invalid`), so either the runner supplies them or every case needs them added. No case has a `lithos.lock`.

## Unrunnable: the card gives no complete source (9)

The card gives single statements or prose only. The directory holds `expect.toml` and `card.md`. The stanza is verbatim, so it does not say `status = "stub"`.

- `G20501_port_unbound`
- `G20502_elab_arg_missing`
- `G20503_binding_positional`
- `G20504_binding_duplicate`
- `G30203_sync_source_unregistered`
- `G30204_sync_hold_short`
- `G30205_gray_not_single_step`
- `G30206_sync_reconvergence`
- `G80103_impl_flow_failed`

## Unrunnable: missing accept source

- `G30111_shared_second_writer`: the accept variant adds a second `shared` whose declaration and placement are not given.
- `G90103_raw_constraint`: only `refuse/src/pins.lpf` is printed; `src/main.gln` is given for neither side.

## Unrunnable: `esc_f_bus` / `esc_f_math` bodies are not printed (6)

- `C53701_current_sampled_early`
- `C53703_dead_time_short`
- `C53807_panic_path_slow`
- `G22304_adc_sequential_sampling`
- `G70303_state_runs_while_off`
- `T20202_commit_point_missing`

## Fixture carries named but not given (34 cases use a cuprite export or the fabric fixture)

The fabric fixture's `src/fabric.gln` is transcribed from 6.11.2; its `board_netlist`, `pin_map` and `power_modes` carries are not given anywhere in the cards. Only the A12 `proofs` record was written as `carries.toml`.

- `C53701_current_sampled_early`
- `C53703_dead_time_short`
- `C53706_sense_fact_restated`
- `C53710_driver_setting_restated`
- `C53807_panic_path_slow`
- `G22303_spi_rate_exceeds_facet`
- `G22304_adc_sequential_sampling`
- `G30101_domain_crossing`
- `G30102_reset_domain_crossing`
- `G30103_protocol_split_crossing`
- `G30104_wave_two_domains`
- `G30105_property_two_domains`
- `G30107_reset_group_root_mismatch`
- `G30108_pin_as_clock`
- `G30109_inst_domain_missing`
- `G30110_reset_group_splits_handshake`
- `G30111_shared_second_writer`
- `G30202_pulse_spacing_unsafe`
- `G30303_commit_group_split_domains`
- `G60102_test_clock_reset_undriven`
- `G60201_fifo_depth_not_pow2`
- `G60301_read_during_write_across_domains`
- `G70102_action_uncovered`
- `G70103_model_required`
- `G70301_safe_off_unproved`
- `G70302_trip_reset_missing`
- `G70303_state_runs_while_off`
- `G80101_impl_timing_failed`
- `G80102_impl_result_stale`
- `G90101_target_cannot_honor`
- `G90102_clock_region`
- `G90104_powerup_init_unsupported`
- `G90107_freq_band_unknown`
- `T20202_commit_point_missing`

## Per-card fixtures stated in prose

- `C53701_current_sampled_early`: cuprite `esc_f` rows: `require duty_max <= board.i_a.duty_max_allowed proved_by galena:foc_current`, `t_valid.hi` 2.26 us; `board.i_a.t_sample` 0.5 us.
- `C53703_dead_time_short`: cuprite row `cuprite:esc_f.brake_a.dead_time` with `bounds` and `board.drv_b.driver_config` (`DriverConfig@1`).
- `C53807_panic_path_slow`: cuprite `esc_f` CU-B2 rows: `t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms; both `carries.toml` hold the row-2 `proofs` record of A12.
- `G22303_spi_rate_exceeds_facet`: the fabric fixture; `refuse/carries/cuprite_esc_f_r1_board_netlist.json`: part `adc0` with an `adc` facet `spi.f_sck_max = 20MHz..=20MHz`, `channels = 2`, `t_acq`, `t_conv`; `power_modes` with `drive(f_pwm: 20kHz, align: .center)`.
- `G30101_domain_crossing`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G30103_protocol_split_crossing`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G30104_wave_two_domains`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G30105_property_two_domains`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G30109_inst_domain_missing`: the fabric fixture; `board_netlist` with an `led` field.
- `G30202_pulse_spacing_unsafe`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G30303_commit_group_split_domains`: the fabric fixture (`sys`, `cap`).
- `G50301_solver_step_overrun`: `refuse/carries/cuprite_esc_f_drive_a_fit2.json` (`Plant@1`, `Fit@1`); `step_dom` at 100 MHz.
- `G60102_test_clock_reset_undriven`: no fabric file in `refuse/`; `accept/` adds the fabric fixture and keeps `src/main.gln` unchanged.
- `G60201_fifo_depth_not_pow2`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G60301_read_during_write_across_domains`: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- `G60402_step_too_coarse`: as `G50301 solver_step_overrun`, controller carrier 20 kHz.
- `G70102_action_uncovered`: the fabric fixture.
- `G70103_model_required`: the fabric fixture.
- `G70105_todo_at_release`: the case runs `lithos check --release --format json` (the code fires only in a release build).
- `G70306_enable_field_missing`: the fabric fixture; cuprite board with gate nets `off: low`, the `hb` net pulled low, an MCU pin on the `hb` net (row 2 due), cuprite `esc_f` CU-B2 rows (`t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms), and `power_modes` `drive(f_pwm: 20kHz, align: .center)`; `refuse/carries/carries.toml` and `accept/carries/carries.toml` each hold `proofs = [{ id = "quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat", proves = "cuprite:esc_f.heartbeat", outcome = "proved" }]` (row 2's prover is not in the workspace, lithos 11.11); row 1's `proved_by` names the case's own galena unit (`galena:bridge`; `galena:loop1` in A13).
- `G70302_trip_reset_missing`: as `G70306 enable_field_missing`.
- `G80101_impl_timing_failed`: the fabric fixture; `refuse/carries/impl_result.json` (`seed: 1`) with worst setup slack `-0.8ns` on path `acc -> y`; `accept/carries/impl_result.json` from the run of the accept source, in which the product `acc` is registered before `y`, with worst setup slack `+1.1ns` (above the kit's `timing_margin` of 0.5 ns).
- `G80102_impl_result_stale`: the fabric fixture; `refuse/carries/impl_result.json` whose request hash names the previous source; `accept/carries/impl_result.json` from a rerun (`gln build`) of this source, which is otherwise unchanged.
- `G80103_impl_flow_failed`: the fabric fixture; check verb `gln build` (the case runs the pinned flow of the kit version).
- `G90102_clock_region`: `pin_map` places `led` in a bank outside the clock region nearest `osc`.
- `G90104_powerup_init_unsupported`: the fabric fixture with `target:` naming the conformance kit `conformance.no_init@0`, whose kit fact is `powerup_init: unsupported` (a test kit shipped with the conformance suite; both v0 product kits declare `supported`).
- `G90105_constraint_unsupported`: `pin_map` of `cuprite:esc_f@r1` binds `osc` and `led` only.
- `G90106_ip_version_unpinned`: `refuse/lithos.toml` lists `dsp_lib` without a version; `accept/lithos.toml` pins `dsp_lib = "1.4.2"` and `accept/lithos.lock` holds its hash; `src/main.gln` is unchanged.
- `G90107_freq_band_unknown`: `refuse/carries/cuprite_esc_f_r1_board_netlist.json` whose clock-role net `osc` has no frequency band; `accept/carries/` holds the same carry with `osc` at `100MHz +/- 50ppm` (the source is unchanged: the band is the board fact, never authored in galena).

## Fragments transcribed as printed

These sources are not complete programs (undeclared names or `// ..`): `T50805_lowering_field_missing`, `G80101_impl_timing_failed`, `G80102_impl_result_stale`, `G90105_constraint_unsupported`, `G10001_construct_outside_tier`, `G30111_shared_second_writer`, `G60202_on_full_policy_missing`.

## Suspect spans

RESOLVED by N14-M194: the card stanzas now read `2:85` and `2:88`; both cases and cards follow (ticket CB4ZWRM). Was:


- `G50301_solver_step_overrun`: `src/main.gln:2:82` lands on the `>` closing `q<5,18>`; `schedule` starts at column 84.
- `G60301_read_during_write_across_domains`: `src/main.gln:2:86` lands on `]`; `read_during_write` starts at column 88.

## Check command

`G70105_todo_at_release` needs `lithos check --release` and `G80103_impl_flow_failed` needs `gln build`; neither stanza carries a `verb` or `args` key, so the runner would call plain `check`.

## Cards not transcribed here (22)

Their case paths are under `conformance/lithos/` or `conformance/cuprite/`, or the card is withdrawn.

- `A18. `C53808 panic_path_unproved` -> cuprite/C53808_panic_path_unproved__galena` (built, ticket CB4ZWRM: sources and stanza from the card; the cuprite board fixtures the card names in prose are not given)
- `A19. `C53722 dead_time_unproved` -> cuprite/C53722_dead_time_unproved__galena` (built, ticket CB4ZWRM: sources and stanza from the card; the cuprite board fixtures the card names in prose are not given)
- `A20. `C53724 settle_window_unproved` -> cuprite/C53724_settle_window_unproved__galena` (built, ticket CB4ZWRM: sources and stanza from the card; the cuprite board fixtures the card names in prose are not given)
- `A27. `R26320 relation_direction` -> lithos/R26320_relation_direction`
- `A28. `R26324 eps_unaccounted` -> lithos/R26324_eps_unaccounted`
- `A29. `R26327 widening_unretirable` -> lithos/R26327_widening_unretirable`
- `A30. `R26328 widening_zero` -> lithos/R26328_widening_zero`
- `A31. `R26329 structure_change_in_fit_chain` -> lithos/R26329_structure_change_in_fit_chain`
- `A32. `R26332 fit_unpinned` -> lithos/R26332_fit_unpinned`
- `A33. `R26205 carry_cycle` -> lithos/R26205_carry_cycle__galena`
- `A34. `R26337 computed_from_missing` -> lithos/R26337_computed_from_missing__galena`
- `A35. `R26310 proof_stale` (withdrawn): withdrawn, no stanza`
- `A36. `R26204 proof_hand_written` -> lithos/R26204_proof_hand_written__galena`
- `A37. `R26336 premise_reason_unchecked` -> lithos/R26336_premise_reason_unchecked__galena`
- `A38. `R20201 name_unresolved` -> lithos/R20201_name_unresolved__galena`
- `A90. `R26301 export_unproved` -> lithos/R26301_export_unproved__galena`
- `A91. `R26306 unspecified_at_release` -> lithos/R26306_unspecified_at_release__galena`
- `A92. `T10103 duration_missing` -> lithos/T10103_duration_missing__galena`
- `A93. `T20103 wave_args_unbound` -> lithos/T20103_wave_args_unbound__galena`
- `A94. `R10320 wave_lanes_ragged` -> lithos/R10320_wave_lanes_ragged__galena`
- `A95. `P00101 producer_input_unsupported` -> lithos/P00101_producer_input_unsupported__galena`
- `A96. `P00206 adapter_tool_unlisted` -> lithos/P00206_adapter_tool_unlisted__galena`

## Weak checks

`message_contains` values are mostly the filled-in placeholders of the CODES.md templates, so they could not be checked against CODES.md; only literal template text is checkable before a compiler exists. `at` positions were checked to fall inside the named file.

## After ticket CD8T17G (applied by ticket CB4ZWRM)

- corpus_02 F3: five galena `card.md` links to `6_11_complete_program.md` named `docs/spec/` and not
  `docs/spec/galena/`; repaired (with two hematite and two lithos card links).
- N14-M200: the example `6_3_module_inst_state_protocols_L91.gln` re-copied (`past(.., 1)`).
- Open for a later pass: N14-M209 makes `G50101 comb_depth_exceeded` v0.5, but CODES still says v0
  (registry row pending), so its case is not yet tier-pinned.

## After ticket F8NM0X9

- `G90103_raw_constraint`: `src/main.gln` written on both sides (a one-module design); the refuse side keeps `src/pins.lpf`. No longer unrunnable for want of a source.
- `G30111_shared_second_writer`: `accept/src/` written (`fabric.gln` copied from the refuse side; `main.gln` counts the second FIFO into `dropped_q2`). Still a fragment (`a`, `b`, `c`, `d` are undeclared UART links) and needs the fabric fixture.
- New qualified cases (lithos 11.11 directory rule 3), second causes of codes whose template or section names several: `G30201_sync_stages_unsafe__stages_zero`, `G40101_match_overlap__enum_arm_twice`, `G40102_match_not_exhaustive__int_range`, `G40302_comb_path_unassigned__if_without_else`, and four causes of `G70301 safe_off_unproved` (`__off_level_literal`, `__enable_not_reset_on_trip`, `__heartbeat_ports`, `__idle_level_literal`; A12's cuprite fixtures, accept side identical to A12's).
- The `G50101 comb_depth_exceeded` note above is stale: CODES.md now carries tier v0.5 (N14-M209 applied).
- Audit findings and proposed decision rows: `docs/spec_review/F8NM0X9/galena_audit.md`.

## After ticket ZDBBA96 (decisions GA-59 to GA-65)

- New full cases: `G40301_comb_cycle__out_port_self` (GA-59), `G70301_safe_off_unproved__kill_not_trip` and `__beat_source` (GA-62), `G90101_target_cannot_honor__block_param`, `G30102_reset_domain_crossing__no_reset_entry` (GA-63), `G20502_elab_arg_missing__stages` (GA-64, the first runnable case of the code).
- New stub cases (sketched sources in the card, no workspace): `G70301_safe_off_unproved__off_check_refuted` (needs the off-proof checker), `G30102_reset_domain_crossing__other_domain`, `G90101_target_cannot_honor__clock_source`, `__pll_ref_set`, `__t_co_skew` (each needs a cuprite board fixture variant, named in its card).
- `G70301_safe_off_unproved__two_heartbeat_ports` is renamed `__heartbeat_ports` (the cause word, GA-62). The five older `G70301` stanzas now carry `witness = { cause = "<word>" }` and the word in `message_contains`; the unqualified case is `enable_field_missing`.
- `off_check_unproved` of `G70301 safe_off_unproved` is cased by the case `G70301_safe_off_unproved__off_check_unproved` (reason `bound_k`, fixture outcome per N14-L644); other reasons have no source route.
- `G40302_comb_path_unassigned` (A108): the second site moved to the port in the header (`1:20`, message `led`), GA-60.
- Weak check, kept (U4): A52's `message_contains` holds `aux_rst` and `sys_rst`, which the template does not print.

## After ticket HXGJ95E (decisions GA-66, GA-67; owner ruling O1 split, O2 fail closed)

- Directories moved with their codes (git mv, card text updated, `witness = {}` where the cause word went):
  `G70301_safe_off_unproved` (the enable-field case) -> `G70306_enable_field_missing`;
  `G70301_..__off_level_literal`, `__idle_level_literal`, `__enable_not_reset_on_trip`, `__kill_not_trip`, `__heartbeat_ports`, `__beat_source` -> `G70304_off_level_literal`, `G70305_idle_level_literal`, `G70307_enable_not_reset_on_trip`, `G70308_kill_not_trip`, `G70309_heartbeat_ports`, `G70310_beat_source`;
  `G70301_..__off_check_refuted` -> `G70301_safe_off_unproved` (the base case now; witness `cause = "off_check_refuted"`);
  `G30102_reset_domain_crossing` and `__no_reset_entry` -> `G30112_reset_entry_count` and `G30112_reset_entry_count__no_reset_entry`; `G30102_..__other_domain` -> `G30102_reset_domain_crossing` (stub);
  `G90101_..__t_co_skew`, `__block_param`, `__part_family`, `__clock_source`, `__pll_ref_set` -> `G90108_gate_outputs_split_banks` (stub), `G90109_block_kit_param`, `G90110_part_not_in_kit`, `G90111_clock_source_unknown`, `G90112_pll_ref_set_unsupported`.
- New stub case: `G70311_duty_cone_leaf_unchecked` (release-build refusal of a model-free duty-cone leaf; needs the 6.9 cone walk).
- `off_check_unproved`: see the case `G70301_safe_off_unproved__off_check_unproved`.
- The weak check on A52 (`aux_rst`, `sys_rst`) is kept; the card now sits under `G30112 reset_entry_count`.
- Not in this lane: `docs/spec/quartzite/.../00_17_registers_and_register_groups.md` line 70 still cites `G70301 safe_off_unproved` for the enable field; it is now `G70306 enable_field_missing` / `G70307 enable_not_reset_on_trip`.
