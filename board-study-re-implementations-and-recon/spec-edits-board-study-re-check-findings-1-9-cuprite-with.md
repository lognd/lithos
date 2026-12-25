+++
id = "01M9PB3K3WF54Z0RNW55E5KJS4"
title = "Spec edits: board_study re-check findings 1-9 (cuprite) with corpus cases"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAK2F0X25YBEVK9KQA7AY"
reporter = "logandapp"
created = "2026-12-12T23:58:41Z"
updated = "2026-12-25T06:34:23Z"
labels = ["creates:conformance/cuprite/C50401_rail_source__catch_diode/**", "creates:conformance/cuprite/C50401_rail_source__dual_diode_or/**", "creates:conformance/cuprite/C50303_net_type_mismatch__resistor_array/**", "creates:conformance/cuprite/C50303_net_type_mismatch__level_shifter/**", "creates:conformance/cuprite/C50302_pull_path_count__peripheral_pull/**", "creates:conformance/cuprite/C50101_unconnected_pin__port_role/**", "creates:conformance/cuprite/C50601_current_rating__project_power_role/**", "creates:conformance/cuprite/C53207_mate_role_mismatch__crossed_roles/**", "creates:conformance/cuprite/C50101_unconnected_pin__module_signal_role/**", "creates:changelog.d/**", "creates:docs/spec_review/5E5KJS4/**"]
scope = ["docs/spec/cuprite/7_2_system_scope.md", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_3a_grammar.md", "docs/spec/cuprite/7_3b_facet_files.md", "docs/spec/cuprite/7_5_erc_obligations.md", "docs/spec/cuprite/7_6_interface_protos.md", "docs/spec/cuprite/7_10_inline_versus_producer.md", "docs/spec/cuprite/7_11_power_budget_by_mode.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/cuprite/7_21_v0_cut_and_tiers.md", "docs/spec/cuprite/7_22_decision_index.md", "docs/spec/cuprite/cards/CARDS.md", "conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp", "board_study/SUMMARY.md", "conformance/cuprite/C50401_rail_source__catch_diode/**", "conformance/cuprite/C50401_rail_source__dual_diode_or/**", "conformance/cuprite/C50303_net_type_mismatch__resistor_array/**", "conformance/cuprite/C50303_net_type_mismatch__level_shifter/**", "conformance/cuprite/C50302_pull_path_count__peripheral_pull/**", "conformance/cuprite/C50101_unconnected_pin__port_role/**", "conformance/cuprite/C50601_current_rating__project_power_role/**", "conformance/cuprite/C53207_mate_role_mismatch__crossed_roles/**", "conformance/cuprite/C50101_unconnected_pin__module_signal_role/**", "changelog.d/**", "docs/spec_review/5E5KJS4/**"]

[[acceptance]]
text = "tools/gates.py passes on the worktree spec and conformance (every gate rc=0 or at its baseline)"
bound = true

[[acceptance]]
text = "ROWS.md lists the proposed decision and code rows"
bound = true
+++
