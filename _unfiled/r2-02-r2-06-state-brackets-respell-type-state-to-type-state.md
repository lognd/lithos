+++
id = "01MAJ94HX6MM5WC6WZGK3QW04C"
title = "R2-02/R2-06 state brackets: respell Type<State> to Type[State] in spec, corpus, examples, crate tests"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-23T20:22:59Z"
updated = "2026-12-25T06:48:36Z"
scope = ["conformance/quartzite/_examples/valid/s19_060.qz", "crates/lithos/lithos-conformance/tests/state_spelling.rs", "crates/quartzite/quartzite-front/tests/spi.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/GLOSSARY.md", "docs/spec/lithos/01_overview/1_5_words_met_early.md", "docs/spec/lithos/03_syntax/keywords.md", "docs/spec/lithos/registry/keywords.tsv", "docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/02_2_1_lexical.md", "docs/spec/quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/01_12_1_what_a_sensor_is.md", "docs/spec/quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/03_12_3_parts_on_a_bus/01_rules.md", "docs/spec/quartzite/03_functions_and_profiles/README.md", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/01_16_1_layers.md", "docs/spec/quartzite/03_functions_and_profiles/s16_profiles_parts_boards_programs/02_16_2_entry_state_and_rails.md", "docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md", "docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/01_19_2_cards.md", "docs/spec/quartzite/04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/03_21_3_budgets_and_schedulability_rule_15/01_loop_bounds_in_a_budgeted_context_every_loop_is_.md", "docs/spec/quartzite/05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/05_stage_4.md", "docs/spec/quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/01_39_2_guarantees.md", "docs/spec/quartzite/07_systems_and_kernel/s41_kernel_capability_and_the_memory_model/10_41_9_dma_iommu_mmio_at_a_runtime_base_page_table.md", "docs/spec/quartzite/07_systems_and_kernel/s41_kernel_capability_and_the_memory_model/15_41_14_interactions.md", "docs/spec/quartzite/08_appendices/app_d_coverage_of_the_incident_corpus_against_the_mech/01_d_1_incident_rows.md", "docs/spec/quartzite/08_appendices/app_g_worked_examples.md", "design/caps/lithos.grmb"]

[[acceptance]]
text = "tests state_spelling_* in lithos-conformance scan docs/spec, conformance, examples and crate tests and find no Head<State> spelling outside the refusals kept on purpose"
bound = true
+++
