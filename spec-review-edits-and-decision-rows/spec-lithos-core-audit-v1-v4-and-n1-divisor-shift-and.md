+++
id = "01MA5AQDQAV76NJQA2D8AJMD0F"
title = "Spec: lithos core audit V1-V4 and N1 (divisor, shift and bitwise refusals, s24 alignment, cores, s20 glossary)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-18T19:40:38Z"
updated = "2026-12-25T06:45:19Z"
labels = ["creates:conformance/quartzite/Q45301_divisor_may_be_zero__*/**", "creates:conformance/lithos/R25414_operand_outside_domain__shift_*/**", "creates:conformance/lithos/R25414_operand_outside_domain__bitwise_*/**", "creates:conformance/lithos/R25414_operand_outside_domain__not_*/**", "creates:conformance/quartzite/Q07120_region_capability_unknown__*/**"]
scope = ["docs/spec/quartzite/01_core_language/s03_basic_types_void_noreturn_integers/02_3_1_rules.md", "docs/spec/quartzite/04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md", "docs/spec/quartzite/04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/00_intro.md", "docs/spec/quartzite/08_appendices/app_d_coverage_of_the_incident_corpus_against_the_mech/01_d_1_incident_rows.md", "conformance/quartzite/Q45301_divisor_may_be_zero__*/**", "conformance/lithos/R25414_operand_outside_domain__shift_*/**", "conformance/lithos/R25414_operand_outside_domain__bitwise_*/**", "conformance/lithos/R25414_operand_outside_domain__not_*/**", "conformance/quartzite/Q07120_region_capability_unknown__*/**"]

[[acceptance]]
text = "V1: 3.1 states Q45301 divisor_may_be_zero for %, divmod, .rem, .trunc_div and the c of mul_div; one conformance case per spelling"
bound = true

[[acceptance]]
text = "V2: 3.1 states R25414 operand_outside_domain for a negative shift count, a negative bitwise operand and ~ on a non-uN operand; three conformance cases"
bound = true

[[acceptance]]
text = "V3: 24.1 no longer says every typed load is aligned by construction; appendix D row 32 agrees"
bound = true

[[acceptance]]
text = "V4: 24.1a refuses cores(..) in v0 with Q07120 region_capability_unknown; one conformance case"
bound = true

[[acceptance]]
text = "N1: 20.0 opens with a glossary line for c_mode, c_bt, q, cover and service numbers, checked against 20.2 and 20.4"
bound = true

[[acceptance]]
text = "pre-land checks pass: codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint, gates, grammar gate"
bound = true
+++
