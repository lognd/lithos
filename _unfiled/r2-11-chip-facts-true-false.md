+++
id = "01MAJ1P3MDHTWBBTAP8ZWZTZ97"
title = "R2-11 chip facts true/false"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-23T18:12:46Z"
updated = "2026-12-25T06:48:28Z"
scope = ["quartzite-front", "conformance/cuprite/_fixtures/pkgs/lib.st/stm32g474.qzf", "conformance/lithos/differential/qz_g1_noclaims/a/pkgs/lib.st/stm32g474.qzf", "conformance/lithos/differential/qz_g1_noclaims/b/pkgs/lib.st/stm32g474.qzf", "conformance/lithos/differential/qz_g1_rename/a/pkgs/lib.st/stm32g474.qzf", "conformance/lithos/differential/qz_g1_rename/b/pkgs/lib.st/stm32g474.qzf", "conformance/quartzite/Q07011_fact_bool_spelling/card.md", "conformance/quartzite/Q07011_fact_bool_spelling/expect.toml", "conformance/quartzite/Q07119_fact_revision_id_missing/accept/profile/stm32g474.qzf", "conformance/quartzite/Q07119_fact_revision_id_missing/refuse/profile/stm32g474.qzf", "conformance/quartzite/Q07119_fact_revision_id_missing__input_settle/refuse/profile/stm32g474.qzf", "conformance/quartzite/Q34429_runtime_cache_required/card.md", "conformance/quartzite/_examples/valid/s24_085.qzp", "conformance/quartzite/_fixtures/g4/stm32g474.qzf", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/GLOSSARY.md", "docs/spec/lithos/03_syntax/keywords.md", "docs/spec/lithos/registry/keywords.tsv", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md", "docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md", "docs/spec/quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md", "docs/spec/quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/04_20_4_the_runtime_block_rule_14/01_tick_board_lptim1_at_1khz_in_sleep_stop2_states_.md", "docs/spec/quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/04_21_4_watchdog.md", "docs/spec/quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/01_stage_0.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/04_stage_3/01_q30001_tier_context_feature_not_in_tier_context_.md", "examples/apogee_fc/pkgs/lib.st/stm32g474.qzf", "examples/bldc_esc/pkgs/lib.st/stm32g474.qzf", "examples/blinky/pkgs/lib.st/stm32g474.qzf", "examples/grow_node/pkgs/lib.st/stm32g474.qzf", "examples/hello/pkgs/lib.st/stm32g474.qzf", "examples/hello_blink/pkgs/lib.st/stm32g474.qzf", "examples/quad_fc/pkgs/lib.fc/fc_mcu.qzf", "crates/quartzite/quartzite-front/tests/diag.rs"]

[[acceptance]]
text = "The six chip facts exec xip speculative_fill can_disable stoppable reconfigurable_while_running, anfoff and save_in_isr take true/false only; yes/no refused with Q20322 fact_bool_spelling; spec, conformance, examples respelled; decision row R2-11"
bound = true
+++
