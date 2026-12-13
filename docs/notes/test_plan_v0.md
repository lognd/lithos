# Test plan v0: slices in red/green order (own toolchain first, thin)
Status: current

Up: [agent brief](agent_brief.md). Ticket ~MMMJC63 rewrote this plan after the r4 design review
([FINDINGS.md](../spec_review/MMMJC63/FINDINGS.md), [ROWS.md](../spec_review/MMMJC63/ROWS.md)); the first
version was ticket ~X0D7M2F. Ticket ~ST200V7 wrote the stubs, the corpus and the red tests of slice 1 and decided the
gaps their writers found ([ROWS.md](../spec_review/ST200V7/ROWS.md), N14-Q235 to N14-Q239, N14-L409). Derived from the V-model (`design/requirements.grmb`), the use cases
(`design/usecases/*.grmb`) and the toolchain code model (`design/toolchain.grmb`). Spec: quartzite 29.5
(rules LV1 to LV15, LI1 to LI7, OB1 to OB7, LK1 to LK8, AN1 to AN7, MC1 to MC4; forms in 29.5.7), lithos
14.4 (IC-LIR, IC-OBJ), 4.10 (IC-SOLVE), 14.3 (T19 to T24, T30), 14.5 (slice outputs). No code was written
and nothing below was run. Ticket ~W8M4QBE planned row 49 (Blinky from source) in detail:
[slice2_plan.md](slice2_plan.md), rows 72 to 100, decisions N14-Q241 to N14-Q243, N14-L411.

## 0. Reading rules

- A slice is a set of steps that ends in something that runs end to end. Slice 1 is the thinnest path
  through the three toolchain contracts: hand-written `LIR@1` -> `Obj@1` -> image and annotation -> stage 9,
  compared with the interpreter on an emulator. It needs no `.qz`, no `.cup`, no front end, no stage 3 to 6,
  no CLI and no kernel crate above `regolith-diag` and `regolith-hash`.
- Order is red to green. A step's corpus files and tests are written and seen failing before the code named
  in "Green when" is written (14.3 T23 done line; 14.4.2 freeze). A step starts when the step before it is
  green, except where "Beside" names a step.
- Every row is a `verified_by` selector of the models, so the test is written under that name; a rename is a
  model edit first. State: `new` = the test function does not exist; `case` = a full conformance case exists
  (red today: no product binary runs it); `stub` = the case directory has no inputs yet (T30).
- Corpus = `conformance/quartzite/_toolchain/` (29.5.7, N14-L407). "Corpus owed" lists the files a step
  writes first; they are the red half of the step.
- Cut from slice 1 but still specified and modelled (section 6): flash, `sim`, floats, veneers, the image
  writers other than ELF, the `cc` oracle, foreign import, MC3, MC4, AVR, the slice program `esc`.

## 1. Order

| Slice | Step | Content | Crates | Beside |
|---|---|---|---|---|
| 1 | A1 | `LIR@1` text, verifier, integer interpreter | `quartzite-lir` | -- |
| 1 | A2 | Thumb integer rows of the `mc` table | `quartzite-mc` | A1 |
| 1 | A3 | records and their JSON; link cases from hand-written `Obj@1` | `quartzite-obj`, `quartzite-link` | A1, A2 |
| 1 | A4 | the skeleton build end to end: backend, link, stage 9, emulator, `build_units` | `quartzite-native`, `quartzite-emit`, `quartzite-emu`, `qz` (lib) | -- |
| 1 | A5 | Blinky as hand-written `LIR@1`: generated startup, `.data` and `.bss`, a bounded loop, a frame | `quartzite-rt`, the A4 crates | -- |
| 2 | B0 | walking skeleton of the CLI (checkpoint 0) | `lithos-cli`, `cup`, `qz`, `magnetite` | slice 1 |
| 2 | B1 | board: `cup check` | `cuprite-*` | slice 1 |
| 2 | B2 | firmware front and proofs: `qz check`; Blinky from source through `qz build` | `quartzite-front`, `quartzite-mid` | B1 |
| 2 | B3 | join: `lithos check` | `regolith-obligation`, `lithos-io`, `lithos-cli` | B2 |
| 2 | B4 | the slice image: `qz build` of `esc`; out_1, out_2 | all of the above | -- |
| 3 | C1 | `sim` on `host`; out_5a, out_5b (waits for owner question T8) | `lithos-sim`, `regolith-solve` | -- |
| 4 | D1 | flash (bench, needs a probe) | `quartzite-flash` | -- |
| 4 | D2 | stage S3 items: soft float and the float corpus, veneers, HEX, binary and `.map` writers, MC3, MC4 | `quartzite-rt`, `-mc`, `-link` | -- |

## 2. Slice 1: hand-written `LIR@1` to a verified image

### A1 `quartzite-lir` (build stage S1)
Green when: the stub crate holds the IC-LIR signatures (14.4.2 freeze), then `parse_unit`, `print_unit`,
`verify_unit`, `verify_build`, `verify_all`, `interpret` (integer operations), `print_trace`, `ScriptWorld`.
Corpus owed: `lir/accept/*.lir` (the two skeleton units of 29.5.7 among them), `lir/build/skeleton/`,
`lir/refuse/<LVn>_<slug>/` for LV1 to LV15 plus one per whole-build clause of LV4, LV11, LV13,
`interp/skeleton/` and one `interp/` case per end kind (`ret`, `trap`, each `fact_violated` row, `script_end`,
`step_limit`).

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 1 | `crates/quartzite/quartzite-lir/tests/text.rs::print_of_parse_is_identity_on_the_corpus` | new | LV10 | c_t22_lir |
| 2 | `crates/quartzite/quartzite-lir/tests/text.rs::a_noncanonical_text_is_refused_lv10` | new | LV10 | c_t22_lir |
| 3 | `crates/quartzite/quartzite-lir/tests/verify.rs::the_accept_corpus_verifies_clean` | new | LV1 to LV15 | c_t22_lir |
| 4 | `crates/quartzite/quartzite-lir/tests/verify.rs::each_lv_rule_has_one_refused_unit_naming_it` | new | LV1 to LV15 | sd_lir, c_t22_lir |
| 5 | `crates/quartzite/quartzite-lir/tests/verify.rs::whole_build_clauses_of_lv4_lv11_lv13_are_decided_over_all_units` | new | LV4, LV11, LV13 | c_t22_lir |
| 6 | `crates/quartzite/quartzite-lir/tests/interp.rs::interpreter_traces_match_the_corpus` | new | LI1, LI2, LI4 | sd_lir, c_t22_lir |
| 7 | `crates/quartzite/quartzite-lir/tests/interp.rs::a_run_that_leaves_a_range_or_bound_is_fact_violated` | new | LI3 | c_t22_lir |
| 8 | `crates/quartzite/quartzite-lir/tests/interp.rs::an_access_outside_an_item_is_fact_violated_li6` | new | LI6 | c_t22_lir |
| 9 | `crates/quartzite/quartzite-lir/tests/interp.rs::a_float_operation_is_unsupported_until_s3` | new | LI7 | c_t22_lir |

### A2 `quartzite-mc`, Thumb integer rows (build stage S2)
Green when: `thumb()` holds the rows listed in 29.5.7, with `encode` and `decode`. `cycles` may return
`None` for every row in slice 1 (no bound is graded here).
Corpus owed: `mc/thumb/vectors.tsv`, at least one sourced vector per row. Writing the vectors needs the Arm
architecture manual at hand; 29.5.7 prints no encoding.

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 10 | `crates/quartzite/quartzite-mc/tests/thumb.rs::each_row_has_a_sourced_vector_that_encodes_and_decodes` | new | MC1 | c_t23_mc |
| 11 | `crates/quartzite/quartzite-mc/tests/thumb.rs::decode_of_encode_is_identity_over_every_row_and_operand` | new | MC1 | sd_mc, c_t23_mc |
| 12 | `crates/quartzite/quartzite-mc/tests/thumb.rs::every_16_bit_word_decodes_to_one_row_or_undefined` | new | MC2 | sd_mc, c_t23_mc |

### A3 `quartzite-obj`, `quartzite-link` from hand-written objects
Green when: `obj_to_json`, `obj_from_json`, `annotation_to_json`, `validate_obj`; `link` for one architecture
with direct branches only, the ELF writer and the annotation.
Corpus owed: `link/<name>/` with hand-written `objs/*.obj.json` (code bytes may be `nop` rows: the linker
does not execute them): two units in two orders (LK4), an unreached section (LK2), a `data` and a `bss`
extent (LK8), a region too small (`Q88003 region_capacity_exceeded`).

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 13 | `crates/quartzite/quartzite-link/tests/link.rs::unreached_section_is_not_placed` | new | LK2 | c_t23_link |
| 14 | `crates/quartzite/quartzite-link/tests/link.rs::layout_follows_kind_then_unit_then_declaration_order_never_a_name` | new | LK3, LK4 | c_t23_link |
| 15 | `crates/quartzite/quartzite-link/tests/link.rs::linker_defined_symbols_bound_each_extent_lk8` | new | LK8 | c_t23_link |
| 16 | `crates/quartzite/quartzite-link/tests/link.rs::the_elf_image_and_the_annotation_are_written` | new | LK6 (ELF) | c_t23_link |
| 17 | `crates/quartzite/quartzite-link/tests/link.rs::equal_inputs_give_equal_image_bytes` | new | LK7 | sd_obj, c_t23_link |
| 18 | `crates/quartzite/quartzite-link/tests/link.rs::annotation_names_no_backend` | new | AN1 | sd_annotation, c_t23_link |
| 19 | `crates/quartzite/quartzite-native/tests/obj.rs::a_relocation_kind_outside_the_table_fails_validation_ob5` | new | OB5 | c_t23_native |

Row 19 tests `validate_obj` on a hand-written record; it sits in the native crate's test file because the
models keep the OB rows together. The capacity refusal is asserted inside row 14's file from the `link/`
case; the conformance cases `Q88003`, `Q88005` run `.qz` source and are slice 2 rows.

### A4 the skeleton build (first image)
Green when: `native_thumb().lower` handles the operations of the skeleton (`iconst`, `load`, `store`, `xor`,
`call`, `jump`, `ret`); `verify_image`; `quartzite_emu::run_image` for the rows used; `qz::build_units`.
Corpus owed: `e2e/skeleton/` (the units, `case.toml`, `trace.txt` of 29.5.7, `regions.toml`).

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 20 | `crates/quartzite/qz/tests/build.rs::a_hand_written_lir_build_becomes_a_verified_image` | new | all three contracts | r_backend_conforms, spec_toolchain_contracts |
| 21 | `crates/quartzite/quartzite-native/tests/obj.rs::every_code_byte_lies_in_one_block_map_row` | new | OB1, OB2 | sd_obj, c_t23_native |
| 22 | `crates/quartzite/quartzite-native/tests/obj.rs::every_call_has_a_calls_row_and_no_other_indirect_branch` | new | OB4 | c_t23_native |
| 23 | `crates/quartzite/quartzite-native/tests/obj.rs::obj_is_a_pure_function_of_unit_backend_and_build` | new | OB6 | c_t23_native |
| 24 | `crates/quartzite/quartzite-emit/tests/stage9.rs::every_executable_byte_is_in_a_block_or_a_foreign_extent` | new | AN2 | c_t23_emit |
| 25 | `crates/quartzite/quartzite-emit/tests/stage9.rs::each_an3_refusal_names_its_cause` | new | AN3 | c_t23_emit |
| 26 | `crates/quartzite/quartzite-emit/tests/stage9.rs::trusted_rows_are_named_for_the_grade_line_an5` | new | AN5 | c_t23_emit |
| 27 | `crates/quartzite/qz/tests/build.rs::a_refused_lir_unit_is_a_tool_defect_naming_the_rule` | new | 29.5.1 Verifier | build_the_esc_image, spec_toolchain_contracts |
| 28 | `crates/quartzite/qz/tests/build.rs::binary_verifier_mismatch_is_tool_defect` | new | AN2, AN3 | build_the_esc_image |
| 29 | `crates/quartzite/qz/tests/build.rs::double_run_gives_identical_lir_obj_and_image_bytes` | new | OB6, LK7 | r_build_double_run, spec_toolchain_contracts |

Row 20 is the first integration and is written first: interpreter trace, `build_units`, emulator trace,
RAM map check, in one test over `e2e/skeleton`. Rows 27 and 28 call `build_units` in process with a
`lir/refuse` unit and with one flipped image byte (the seam of IC-OBJ). Row 25 covers the AN3 causes the
skeleton can show (an undecodable word, a branch that leaves a row, a target that is no start, an end
mismatch); the pool and indirect-branch causes join it in A5.

### A5 Blinky as hand-written `LIR@1`
Green when: `startup_unit(StartupSpec)`; the backend handles `add`, `sub`, `icmp`, `br`, block parameters,
a call that needs a frame, a literal pool; the interpreter's `reset` RAM mode.
Corpus owed: `e2e/blinky/`: the units stage 6 should write for `examples/blinky/blinky/blinky.qz`, by hand
(one `data` counter, one `bss` item, a delay loop with a `bound` row, a toggle through `mmio1`, the startup
unit as `startup_unit` prints it, `ram = "reset"`); `interp/startup_*` cases.
Correction (ticket ~W8M4QBE): this case was never written, and stage 6 writes no delay loop for `blinky.qz` (the
language has no busy wait). `e2e/blinky` is now a from-source case (N14-Q243, [slice2_plan.md](slice2_plan.md));
the back-end coverage this step owed (pool, compare and branch, frame) is package WP-B there.

| # | Selector | State | Rules | Cited by |
|---|---|---|---|---|
| 30 | `crates/quartzite/quartzite-rt/tests/startup.rs::startup_and_vectors_are_lir_units_that_verify` | new | 29.5.5, LV13, LV14 | c_t23_rt |
| 31 | `crates/quartzite/quartzite-rt/tests/startup.rs::startup_copies_data_and_zeroes_bss_in_a_reset_run` | new | LI6, LK8 | c_t23_rt |
| 32 | `crates/quartzite/quartzite-native/tests/conform.rs::native_trace_equals_interpreter_trace_on_the_corpus` | new | LI5, OB3 | r_backend_conforms, c_t23_native |
| 33 | `crates/quartzite/quartzite-native/tests/obj.rs::a_loop_header_maps_to_one_block_row_with_its_bound_ob7` | new | OB7 | c_t23_native |
| 34 | `crates/quartzite/quartzite-emit/tests/stage9.rs::frame_from_every_sp_change_over_the_cfg_equals_frame_bytes` | new | AN4 | sd_annotation, c_t23_emit |
| 35 | `crates/quartzite/quartzite-emit/tests/stage9.rs::a_loop_without_a_bound_row_or_an_irreducible_graph_is_a_compiler_defect_an6` | new | AN6 | c_t23_emit |

Exit of slice 1: rows 1 to 35 green; `e2e/skeleton` and `e2e/blinky` build to images that pass stage 9 and
give the interpreter's trace on the emulator, twice with equal bytes.

## 3. Slice 2: the slice program through the CLI (out_1, out_2)

Unchanged in content from the first plan except where marked. Steps B0 to B3 may run beside slice 1.

| # | Selector | State | Step | Cited by |
|---|---|---|---|---|
| 36 | `crates/lithos/lithos-conformance/tests/runner.rs::a_conforming_product_passes_and_is_invoked_as_the_spec_says` | exists (fake `lithos`) | B0 | spec_conformance |
| 37 | `conformance/lithos/R10201_syntax_unexpected/expect.toml` | case | B0 | sketch_a_design, format_the_sources |
| 38 | `crates/lithos/lithos-cli/tests/exit_classes.rs::a_run_exits_by_its_highest_class` | new | B0 | r_exit_classes, c_t19_cli |
| 39 | `crates/lithos/lithos-cli/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | B0 | lithos_product ambient |
| 40 | `crates/cuprite/cup/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | B0 | cuprite_product ambient |
| 41 | `crates/lithos/magnetite/tests/manifest.rs::unknown_key_is_m00104` | new | B0 | sd_magnetite, c_t18_magnetite |
| 42 | `conformance/cuprite/C53110_board_declaration_missing/expect.toml` | case | B1 | check_a_board, c_t20_cuprite |
| 43 | `conformance/cuprite/C53810_heartbeat_row_missing/expect.toml` | case | B1 | check_a_board |
| 44 | `crates/regolith/regolith-tir/tests/tir.rs::forward_only_property` | new | B1 | sd_tir, c_t10_tir |
| 45 | `crates/quartzite/qz/tests/exit_classes.rs::an_internal_failure_is_a_tool_defect_exit_3` | new | B2 | quartzite_product ambient |
| 46 | `crates/quartzite/qz/tests/front.rs::binds_board_and_regmap_carries` | new | B2 | c_t21_qz_front |
| 47 | `conformance/quartzite/Q07114_pin_netlist_mismatch/expect.toml` | stub | B2 | prove_the_esc_rows |
| 48 | `conformance/quartzite/C53701_settle_window/expect.toml` | case | B2 | prove_the_esc_rows, c_t22_qz_mid |
| 49 | `crates/quartzite/qz/tests/source.rs::blinky_builds_to_a_verified_image` | new | B2 | r_slice_image, r_source_build |
| 50 | `crates/regolith/regolith-obligation/tests/join.rs::absence_codes_from_a_records_fixture` | new | B3 | sd_ledger, c_t15_obligation |
| 51 | `crates/lithos/lithos-io/tests/io.rs::one_writer_atomic_rename` | new | B3 | sd_io, c_t17_io |
| 52 | `conformance/quartzite/Q88005_region_overlap/expect.toml` | case | B4 | c_t23_link |
| 53 | `conformance/quartzite/Q88003_region_capacity_exceeded/expect.toml` | stub | B4 | build_the_esc_image, c_t23_link |
| 54 | `crates/quartzite/qz/tests/build.rs::every_function_of_the_slice_annotation_is_first_party` | new | B4 | r_firmware_own_toolchain, r_slice_image, build_the_esc_image |
| 55 | `tools/tests/test_layer_lint.py::quartzite_spawns_no_process` | new | B4 | r_firmware_own_toolchain |
| 56 | `conformance/quartzite/Q94421_image_object_unprovenanced/expect.toml` | stub | B4 | r_firmware_own_toolchain, c_t23_emit |
| 57 | `conformance/lithos/slice_bldc/out_1/expect.toml` | case | B4 | r_out_1, r_slice_image, check_a_board, prove_the_esc_rows |
| 58 | `conformance/lithos/slice_bldc/out_2/expect.toml` | case | B4 | r_out_2, prove_the_esc_rows |

Notes.
- Row 49 is Blinky from source: `qz::build_program` on `examples/blinky`, checked against the from-source case
  `e2e/blinky`. It reads the board as a sealed fixture carry, so it does not wait for B1; its steps, inputs,
  interfaces and packages are [slice2_plan.md](slice2_plan.md).
- Rows 52, 53 moved here from the toolchain step: a conformance case runs `qz build` on `.qz` source.
- Row 55 replaces "the build spawns no process" as a test observation: a `clippy.toml` `disallowed-methods`
  row for `std::process::Command` in the quartzite member crates, and a lint test that the row is present.
- Row 58 (out_2) moved here from the join step: its `expect.toml` pins a `panic_path` proof, which needs the
  image. Not verified by reading: whether out_3a and out_4 need the image too; they are in section 6 either way.
- Gap kept from the first plan: the expected-check table of cuprite 7.19 for `esc_a` has no `cup`-level
  selector; it is covered only through out_1. A `cup` test is owed before B1 starts.

## 4. Slice 3: `sim`

Blocked on owner question T8 (which process runs the `LIR@1` interpreter, given that `lithos-sim` links no
compiler; [open_questions.md](open_questions.md)). Needs A1 and stage 6 for the `sim` variant; needs no
backend. The plant side needs `regolith-solve` (lithos 10.3), so row 63 is required, not optional.

| # | Selector | State | Cited by |
|---|---|---|---|
| 59 | `crates/sim/lithos-sim/tests/verdicts.rs::a_failed_assertion_is_a_fail_verdict_exit_1` | new | run_the_slice_sim_test |
| 60 | `conformance/lithos/slice_bldc/out_5a/expect.toml` | case | r_out_5a, c_t24_sim |
| 61 | `crates/sim/lithos-sim/tests/verdicts.rs::a_trace_off_the_golden_fails` | new | run_the_slice_sim_test |
| 62 | `conformance/lithos/slice_bldc/out_5b/expect.toml` | case | r_out_5b, spec_determinism |
| 63 | `crates/regolith/regolith-solve/tests/solve.rs::expm_and_rk4_are_bit_identical_on_two_runs` | new | sd_solve, c_t24_solve |

Not stated anywhere: whether out_5a's `build = "prep.py base check"` must exit 0 (it proves `hard_fault`
from the image), which would make slice 3 wait for B4.

## 5. Slice 4: flash and the stage S3 items

| # | Selector | State | Why later | Cited by |
|---|---|---|---|---|
| 64 | `conformance/lithos/M00127_flash_port_unsupported/expect.toml` | stub | bench step; no slice output reads it | flash_the_esc_image, c_t23_flash |
| 65 | `conformance/lithos/M00114_flash_failed/expect.toml` | stub | bench step | flash_the_esc_image, c_t23_flash |
| 66 | `crates/quartzite/qz/tests/flash.rs::flash_writes_and_reads_back_the_slice_image` | new | needs a probe | flash_the_esc_image, c_t23_flash |
| 67 | `crates/quartzite/quartzite-link/tests/link.rs::out_of_range_branch_gets_a_counted_veneer` | new | LK5: the G4 image is inside direct branch range | c_t23_link |
| 68 | `crates/quartzite/quartzite-link/tests/link.rs::writers_emit_elf_hex_bin_and_map` | new | LK6: stage 9 and out_1 read the ELF only | c_t23_link |
| 69 | `crates/quartzite/quartzite-rt/tests/helpers.rs::helpers_match_the_interpreter_on_the_soft_float_suite` | new | soft float is stage S3; the slice is fixed point | c_t23_rt |
| 70 | `crates/quartzite/quartzite-mc/tests/thumb.rs::asm_bundle_reads_the_tables_own_mnemonics` | new | MC4: the slice has no `lower <arch> asm` | c_t23_mc |
| 71 | `test-only/quartzite_mc_parity/tests/parity.rs::thumb_tables_agree_with_the_independent_disassembler` | new | MC3: the tool is not chosen; the sourced vectors stand in | c_t23_mc |

## 6. Modelled, in no slice above

| Selectors | Why later |
|---|---|
| `conformance/lithos/slice_bldc/out_3a`, `out_3b`, `out_4`, `crates/lithos/lithos-cli/tests/derive.rs::derive_stale_then_check_is_clean` | they test the join's refusals, not the path; second pass over slice 2 |
| `crates/quartzite/quartzite-emit/tests/cc_oracle.rs::cc_trace_equals_interpreter_trace_on_the_corpus` | the `cc` backend is a test oracle; it gates nothing in v0 (29 stage 7) |
| `crates/quartzite/quartzite-link/tests/import.rs::foreign_elf_maps_into_obj_with_empty_block_map`, `conformance/quartzite/Q84423_extern_relocation_unsupported`, `conformance/quartzite/Q88002_placement_region_overlap` | the slice links no foreign object |
| `tools/tests/test_layer_lint.py::solve_is_on_no_proof_path` | R-i of 14.2.3 exists in no tool yet; with slice 3 |
| `crates/quartzite/qz/tests/build.rs` release and accept tests, `conformance/lithos/R26311_release_image_mismatch`, `conformance/quartzite/Q10002_bringup_at_release` | release path; after out_7 |
| `crates/cuprite/cup/tests/interchange.rs::*` | T45 |
| out_6a, out_6b, out_7, `crates/lithos/lithos-conformance/tests/determinism.rs::*` | T29, release, CI gates 4 and 6 |
| `qz` show, explain, pin, profile, bringup tests | projections; not on the slice path |
| In the backend: `call_set`, `window` rows, `volatile` data items, slots, `mask_*`, ARMv6-M, AVR, `bits 16` spaces | admitted by the verifier and the interpreter in A1 (corpus cases exist); the backend lowers only what the two `e2e` cases and then `esc` emit, and answers the rest with `BackendDefect::Unsupported` |

## 7. Counts

71 rows: 56 `new` test functions, 9 full cases, 5 stub cases whose inputs T30 owes (rows 47, 53, 56, 64,
65), 1 test that exists today (row 36; not run in this pass). Slice 1 is rows 1 to 35, all
`new`, in 7 crates that do not exist (`quartzite-lir`, `-obj`, `-mc`, `-native`, `-link`, `-rt`, `-emu`)
plus `quartzite-emit` and the library half of `qz`. No row is a pass today.

## 8. Can the slice 1 tests be written from the text

Yes for rows 1 to 9, 13 to 31 and 33 to 35: the text grammar, canonical layout, trace text, record
encoding, case file forms and Rust signatures they need are in quartzite 29.5.7 and lithos 14.4. Three
things are still owed before a specific row, none of them a design decision:

1. Rows 10 to 12 need the Arm architecture manual to source `mc/thumb/vectors.tsv`; the spec gives row
   names and operand fields, not encodings.
2. Row 32 and the emulator half of row 20 need instruction semantics in `quartzite-emu` for each row used;
   29.5.1 fixes what it must print, not a semantics table (the manual again).
3. The ELF details of row 16 (which sections and program headers the image holds, the symbol table) are
   the linker task's choice; the test asserts only that `verify_image` and the emulator accept the image
   and that its `sha256` is `Annotation.image`.

Not verified: no fence of 29.5.7 was parsed by any tool; the skeleton trace and the case files were
checked by reading only.
