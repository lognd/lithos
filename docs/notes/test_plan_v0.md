# Test plan v0: the thin end-to-end slice (cuprite + quartzite, own toolchain)
Status: current

Ticket ~X0D7M2F. Derived from the V-model (`design/requirements.grmb`), the use cases
(`design/usecases/cuprite.grmb`, `quartzite.grmb`, `lithos.grmb`) and the toolchain code model
(`design/toolchain.grmb`). Spec: lithos 14.3 (T19 to T24, T30), 14.5 (slice 1), quartzite 29.5,
`toolchain_design.md` section 5 (steps T0, T1). No code was written and nothing below was run.

## 0. Reading rules

- Thin slice = the shortest path on which `examples/bldc_esc/` gives out_1, out_2 and out_5a of
  14.5.6: one board (`cup check`), one program (`qz check`, `qz build` with the toolchain's own
  backend and linker for the stm32g474), the join (`lithos check`), one sim test. out_1 needs the
  image: its `panic_path` proof is reachability over the compiled image (14.5.5).
- Order is red to green. A step's tests are written and seen failing before the code named in
  "Green when" is written (14.3 T23 done line; 14.3.7 gates G1 to G3). A step starts when the
  step before it is green, except where "Beside" names a step.
- Every row is a `verified_by` selector of the models. State: `case` = a full conformance case
  exists (red today: no product binary runs it); `stub` = the case directory is a stub, inputs
  owed by T30; `new` = the test function does not exist. The V-model row or scenario that cites
  the selector is in the last column.
- A selector is a name fixed by the models, so the test is written under that name. A rename is
  a model edit first.
- Not in the thin slice, listed in section 4: interchange (T45), identify (T29), release, custody
  verbs, the `cc` oracle as a gate, helpers and soft float (T2), AVR (T3), slice 2.

## 1. Order

| Step | Content | Task | Beside |
|---|---|---|---|
| S0 | walking skeleton: one case green through the runner (checkpoint 0) | T19a, T20a, T30a | -- |
| S1 | board: `cup check` on `esc_a` | T20 | S4 |
| S2 | firmware front and proofs: `qz check` | T21, T22 | S4 |
| S3 | join: `lithos check`, out_2 and the refusals that need no image | T15, T17, T19b | S4, S5 |
| S4 | toolchain T0: `LIR@1` text, verifier, interpreter; `mc` vectors; link cases (corpus red) | T23 | S1 to S3 |
| S5 | toolchain T1: `mc` Thumb, native Thumb, linker, startup, stage 9 | T23 | S3 |
| S6 | image: `qz build` of `esc`; out_1 | T23, T19b | -- |
| S7 | sim: `lithos test --level sim`; out_5a, out_5b | T24 | S5, S6 |
| S8 | flash (bench, needs a probe) | T23 | -- |

## 2. Steps

### S0 walking skeleton
Green when: `lithos check --format json` parses a `.cup` file, prints one registered code and exits
by its class (T19a, T20a front stub, T18a).

| # | Selector | State | Cited by |
|---|---|---|---|
| 1 | `crates/lithos/lithos-conformance/tests/runner.rs::a_conforming_product_passes_and_is_invoked_as_the_spec_says` | exists (fake `lithos`) | spec_conformance |
| 2 | `conformance/lithos/R10201_syntax_unexpected/expect.toml` | case | sketch_a_design, format_the_sources |
| 3 | `crates/lithos/lithos-cli/tests/exit_classes.rs::a_run_exits_by_its_highest_class` | new | r_exit_classes, c_t19_cli |
| 4 | `crates/lithos/lithos-cli/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | lithos_product ambient |
| 5 | `crates/cuprite/cup/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | cuprite_product ambient |
| 6 | `crates/lithos/magnetite/tests/manifest.rs::unknown_key_is_m00104` | new | sd_magnetite, c_t18_magnetite |

### S1 board
Green when: `cup check` elaborates `esc_a`, runs the ERC rows and publishes the carries of
cuprite 7.17 (T20).

| # | Selector | State | Cited by |
|---|---|---|---|
| 7 | `conformance/cuprite/C53110_board_declaration_missing/expect.toml` | case | check_a_board, c_t20_cuprite |
| 8 | `conformance/cuprite/C53810_heartbeat_row_missing/expect.toml` | case | check_a_board |
| 9 | `crates/regolith/regolith-tir/tests/tir.rs::forward_only_property` | new | sd_tir, c_t10_tir |

Gap: the expected-check table of cuprite 7.19 for `esc_a` (T20 done line) has no selector of its
own; it is covered only through out_1 (row 50). A `cup`-level test is owed before S1 starts.

### S2 firmware front and proofs
Green when: `qz check` binds the board and regmap carries (stages 0 to 2), builds the context graph
(stage 3) and returns `Proof@1` for the rows that name it (T21, T22).

| # | Selector | State | Cited by |
|---|---|---|---|
| 10 | `crates/quartzite/qz/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | quartzite_product ambient |
| 11 | `crates/quartzite/qz/tests/front.rs::binds_board_and_regmap_carries` | new | c_t21_qz_front |
| 12 | `conformance/quartzite/Q07114_pin_netlist_mismatch/expect.toml` | stub | prove_the_esc_rows |
| 13 | `conformance/quartzite/C53701_settle_window/expect.toml` | case | prove_the_esc_rows, c_t22_qz_mid |

### S3 join
Green when: the kernel ledger join and the scheduling loop of 10.1 settle the slice (T15, T17,
T19b). out_1 itself waits for S6.

| # | Selector | State | Cited by |
|---|---|---|---|
| 14 | `crates/regolith/regolith-obligation/tests/join.rs::absence_codes_from_a_records_fixture` | new | sd_ledger, c_t15_obligation |
| 15 | `crates/lithos/lithos-io/tests/io.rs::one_writer_atomic_rename` | new | sd_io, c_t17_io |
| 16 | `conformance/lithos/slice_bldc/out_2/expect.toml` | case | r_out_2, prove_the_esc_rows |
| 17 | `conformance/lithos/slice_bldc/out_3a/expect.toml` | case | r_out_3a |
| 18 | `conformance/lithos/slice_bldc/out_4/expect.toml` | case | r_out_4, spec_seams |
| 19 | `crates/lithos/lithos-cli/tests/derive.rs::derive_stale_then_check_is_clean` | new | join_the_slice_ledger |

Not verified: whether out_2, out_3a and out_4 print their expected records with no image. If the
join evaluates the `panic_path` row before refusing, rows 16 to 18 move to S6.

### S4 toolchain T0 (tests before backend code)
Green when: `quartzite-mid` exports the `LIR@1` text form, the verifier and the interpreter
(IC-LIR). Rows 26 to 31 are written here and stay red until S5. Owed first: the Rust blocks of
IC-LIR and IC-OBJ in lithos 14.4, and the corpus home (the conformance owner's, 14.4).

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 20 | `crates/quartzite/quartzite-mid/tests/lir_text.rs::print_of_parse_is_identity_on_the_corpus` | new | LV10 | c_t22_lir |
| 21 | `crates/quartzite/quartzite-mid/tests/lir_text.rs::a_noncanonical_text_is_refused_lv10` | new | LV10 | c_t22_lir |
| 22 | `crates/quartzite/quartzite-mid/tests/lir_verify.rs::the_accept_corpus_verifies_clean` | new | LV1 to LV9 | c_t22_lir |
| 23 | `crates/quartzite/quartzite-mid/tests/lir_verify.rs::each_lv_rule_has_one_refused_unit_naming_it` | new | LV1 to LV9 | sd_lir, c_t22_lir |
| 24 | `crates/quartzite/quartzite-mid/tests/lir_interp.rs::interpreter_traces_match_the_corpus` | new | LI1, LI2, LI4 | sd_lir, c_t22_lir |
| 25 | `crates/quartzite/quartzite-mid/tests/lir_interp.rs::a_run_that_leaves_a_range_or_bound_is_fact_violated` | new | LI3 | c_t22_lir |
| 26 | `crates/quartzite/quartzite-mc/tests/thumb.rs::decode_of_encode_is_identity_over_every_row_and_operand` | new | MC1 | sd_mc, c_t23_mc |
| 27 | `crates/quartzite/quartzite-mc/tests/thumb.rs::every_16_bit_word_decodes_to_one_row_or_undefined` | new | MC2 | sd_mc, c_t23_mc |
| 28 | `crates/quartzite/quartzite-link/tests/link.rs::unreached_section_is_not_placed` | new | LK2 | c_t23_link |
| 29 | `crates/quartzite/quartzite-link/tests/link.rs::layout_follows_unit_then_declaration_order_never_a_name` | new | LK3, LK4 | c_t23_link |
| 30 | `conformance/quartzite/Q88005_region_overlap/expect.toml` | case | LK3 | c_t23_link |
| 31 | `conformance/quartzite/Q88003_region_capacity_exceeded/expect.toml` | stub | LK3 | build_the_esc_image, c_t23_link |

### S5 toolchain T1 (Thumb for the G4 part)
Green when, in this order: `quartzite-mc` Thumb table (26, 27, 32); `quartzite-rt` startup (33);
`quartzite-native` (34 to 37); `quartzite-link` (28 to 31, 38 to 41); stage 9 in `quartzite-emit`
(42 to 44).

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 32 | `crates/quartzite/quartzite-mc/tests/thumb.rs::asm_bundle_reads_the_tables_own_mnemonics` | new | MC4 | c_t23_mc |
| 33 | `crates/quartzite/quartzite-rt/tests/startup.rs::startup_and_vectors_are_lir_units_that_verify` | new | 29.5.5 | c_t23_rt |
| 34 | `crates/quartzite/quartzite-native/tests/obj.rs::every_code_byte_lies_in_one_block_map_row` | new | OB1, OB2 | sd_obj, c_t23_native |
| 35 | `crates/quartzite/quartzite-native/tests/obj.rs::every_call_has_a_calls_row_and_no_other_indirect_branch` | new | OB4 | c_t23_native |
| 36 | `crates/quartzite/quartzite-native/tests/obj.rs::obj_is_a_pure_function_of_unit_backend_and_build` | new | OB6 | c_t23_native |
| 37 | `crates/quartzite/quartzite-native/tests/conform.rs::native_trace_equals_interpreter_trace_on_the_corpus` | new | LI5, OB3 | r_backend_conforms, c_t23_native |
| 38 | `crates/quartzite/quartzite-link/tests/link.rs::out_of_range_branch_gets_a_counted_veneer` | new | LK5 | c_t23_link |
| 39 | `crates/quartzite/quartzite-link/tests/link.rs::writers_emit_elf_hex_bin_and_map` | new | LK6 | c_t23_link |
| 40 | `crates/quartzite/quartzite-link/tests/link.rs::equal_inputs_give_equal_image_bytes` | new | LK7 | sd_obj, c_t23_link |
| 41 | `crates/quartzite/quartzite-link/tests/link.rs::annotation_names_no_backend` | new | AN1 | sd_annotation, c_t23_link |
| 42 | `crates/quartzite/quartzite-emit/tests/stage9.rs::every_executable_byte_is_in_a_block_or_a_foreign_extent` | new | AN2 | c_t23_emit |
| 43 | `crates/quartzite/quartzite-emit/tests/stage9.rs::an_undecodable_word_or_stray_branch_is_a_compiler_defect` | new | AN3 | c_t23_emit |
| 44 | `crates/quartzite/quartzite-emit/tests/stage9.rs::frame_read_from_the_prologue_equals_frame_bytes` | new | AN4 | sd_annotation, c_t23_emit |

Row 37 needs an emulator that runs Thumb code under the interpreter's script (LI5). Which
emulator, and whether it is first-party, is not decided in the spec; it is owed before S5.
OB5 (a relocation kind outside the table fails validation) and AN5 have no selector of their own
yet; OB5 belongs with row 34's file, AN5 with row 44's.

### S6 image and out_1
Green when: `qz build` drives stages 6 to 9 over the slice program (`toolchain.driver -> mid ->
native -> link -> verify` in `design/toolchain.grmb`), and `lithos check` on the slice exits 0 with
`open_obligations: 11`.

| # | Selector | State | Cited by |
|---|---|---|---|
| 45 | `crates/quartzite/qz/tests/build.rs::a_refused_lir_unit_is_a_tool_defect_naming_the_rule` | new | build_the_esc_image, spec_toolchain_contracts |
| 46 | `crates/quartzite/qz/tests/build.rs::binary_verifier_mismatch_is_tool_defect` | new | build_the_esc_image |
| 47 | `crates/quartzite/qz/tests/build.rs::slice_image_builds_with_no_external_tool` | new | r_firmware_own_toolchain, r_slice_image, build_the_esc_image |
| 48 | `crates/quartzite/qz/tests/build.rs::double_run_gives_identical_lir_obj_and_image_bytes` | new | r_build_double_run |
| 49 | `conformance/quartzite/Q94421_image_object_unprovenanced/expect.toml` | stub | r_firmware_own_toolchain, c_t23_emit |
| 50 | `conformance/lithos/slice_bldc/out_1/expect.toml` | case | r_out_1, r_slice_image, check_a_board, prove_the_esc_rows |
| 51 | `conformance/lithos/slice_bldc/out_3b/expect.toml` | case | r_out_3b |

Row 47 asserts that the build spawns no process and that every executable byte is first-party;
how the test observes "no process" (a capability denial in the grimble caps, or a spawn hook) is
not designed yet.

### S7 sim
Green when: `lithos-sim` runs `current_step` on the `host` backend, seed 1 (T24).

| # | Selector | State | Cited by |
|---|---|---|---|
| 52 | `crates/sim/lithos-sim/tests/verdicts.rs::a_failed_assertion_is_a_fail_verdict_exit_1` | new | run_the_slice_sim_test |
| 53 | `conformance/lithos/slice_bldc/out_5a/expect.toml` | case | r_out_5a, c_t24_sim |
| 54 | `crates/sim/lithos-sim/tests/verdicts.rs::a_trace_off_the_golden_fails` | new | run_the_slice_sim_test |
| 55 | `conformance/lithos/slice_bldc/out_5b/expect.toml` | case | r_out_5b, spec_determinism |
| 56 | `crates/regolith/regolith-solve/tests/solve.rs::expm_and_rk4_are_bit_identical_on_two_runs` | new | sd_solve, c_t24_solve |

Row 56 is needed only if the `host` backend of the slice uses `regolith-solve` (N14-L363 puts the
crate "with T24"); IC-SOLVE has no signatures yet.

### S8 flash
Green when: `qz flash` writes the slice image over SWD and reads it back. A bench step.

| # | Selector | State | Cited by |
|---|---|---|---|
| 57 | `conformance/lithos/M00127_flash_port_unsupported/expect.toml` | stub | flash_the_esc_image, c_t23_flash |
| 58 | `conformance/lithos/M00114_flash_failed/expect.toml` | stub | flash_the_esc_image, c_t23_flash |
| 59 | `crates/quartzite/qz/tests/flash.rs::flash_writes_and_reads_back_the_slice_image` | new | flash_the_esc_image, c_t23_flash |

## 3. Counts

59 rows: 41 `new` test functions, 12 full cases, 5 stub cases whose inputs T30 owes (rows 12, 31,
49, 57, 58), 1 test that exists today (row 1; not run in this pass). No row is a pass today: no `lithos`, `cup` or `qz` binary runs
a case.

## 4. Modelled, not in the thin slice

| Selectors | Why later |
|---|---|
| `crates/quartzite/quartzite-emit/tests/cc_oracle.rs::cc_trace_equals_interpreter_trace_on_the_corpus` | the `cc` backend is a test oracle; it gates nothing in v0 (29 stage 7) |
| `test-only/quartzite_mc_parity/tests/parity.rs::thumb_tables_agree_with_the_independent_disassembler` | MC3; the workspace path is proposed, lithos 11.13 owns it |
| `crates/quartzite/quartzite-rt/tests/helpers.rs::helpers_match_the_interpreter_on_the_soft_float_suite` | toolchain step T2 |
| `crates/quartzite/quartzite-link/tests/import.rs::foreign_elf_maps_into_obj_with_empty_block_map`, `conformance/quartzite/Q84423_extern_relocation_unsupported/expect.toml`, `conformance/quartzite/Q88002_placement_region_overlap/expect.toml` | the slice links no foreign object |
| `tools/tests/test_layer_lint.py::solve_is_on_no_proof_path` | R-i of 14.2.3 exists in no tool yet |
| `crates/quartzite/qz/tests/build.rs` release and accept tests, `conformance/lithos/R26311_release_image_mismatch`, `conformance/quartzite/Q10002_bringup_at_release` | release path; after out_7 |
| `crates/cuprite/cup/tests/interchange.rs::*` | T45 |
| out_6a, out_6b, out_7, `crates/lithos/lithos-conformance/tests/determinism.rs::*` | T29, release, CI gates 4 and 6 |
| `qz` show, explain, pin, profile, bringup tests | projections; not on the slice path |

## 5. Open before code (from this pass)

1. IC-LIR and IC-OBJ have no Rust block in 14.4; S4 cannot freeze test signatures without them.
2. The home of the `LIR@1` corpus, the `mc` vectors and the link cases is not assigned (14.4 says
   "the conformance owner's").
3. The emulator of LI5 (row 37) is not named.
4. IC-SOLVE has no signatures; R-i has no lint.
5. `quartzite-mc`, `-native`, `-link`, `-rt`, `-flash` do not exist as crates; the member nodes of
   `design/toolchain.grmb` carry no `owns` until they do.
