+++
id = "01MA5EK2P36BR52AHB3AMMXTXX"
title = "Spec: quartzite 23.2 panic_sites vs premise_sites split total, v0 stack-guard case (c) (lithos core audit B LB-Q1, N14-L709 N14-L727)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-18T20:48:10Z"
updated = "2026-12-25T06:45:47Z"
scope = ["docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/02_23_2_panics_the_finite_set.md", "docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/03_23_3_policy.md", "docs/spec/quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/05_23_5_panic_path_to_the_power_stage.md", "docs/spec/quartzite/08_appendices/app_f_design_decisions_and_alternatives/00_appendix_f_design_decisions_and_alternatives.md", "docs/spec/quartzite/07_systems_and_kernel/s39_guarantees_and_assumptions/01_39_2_guarantees.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/07_stage_6.md"]

[[acceptance]]
text = "S1/S2: 23.2, 23.3, app F, 39.2 and the s32 stage-6 Q68201 panic_site_over_budget row count kind 1, fault(c) and unproved unreachable in panic_sites and every kind-2 cause in premise_sites (N14-L709); no text says a generated site counts toward panic_sites"
bound = true

[[acceptance]]
text = "S11/S17: 23.5 stack-guard site uses case (c) in v0 (N14-L727); 23.3 Q07103 fact_pin_safe_missing wording names the counted clause waiver"
bound = true

[[acceptance]]
text = "pre-land checks run and recorded: codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint, gates, grammar gate"
bound = true
+++
