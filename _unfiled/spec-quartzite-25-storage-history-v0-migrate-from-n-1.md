+++
id = "01MA5EK9QNAVBJPEH06D1DE8HQ"
title = "Spec: quartzite 25 storage history v0, migrate(from: n-1), mirrored section, generation window; Q20302 prose retired (lithos core audit B LB-Q3, N14-L712 N14-L725 N14-L707)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-18T20:48:17Z"
updated = "2026-12-25T06:45:48Z"
scope = ["docs/spec/quartzite/04_execution_model/s25_persistent_storage.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/03_stage_2/01_q20001_tier_type_feature_not_in_tier_type_or_uni.md", "docs/spec/quartzite/06_diagnostics/s32_error_codes/05_stage_4.md", "docs/spec/quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/04_2_3_literals_and_unit_position.md"]

[[acceptance]]
text = "S5: s32 rows Q22203 storage_layout_changed_same_version, Q22204 storage_version_regressed, Q22205 storage_history_unlocked are plain error (v0); Q48519 image_version_not_increased follows image { .. } (v0 per 31.1.34); s25 says so (N14-L712)"
bound = true

[[acceptance]]
text = "S6, S7, S18, S1: s25 states migrate(from: n-1) and the read set, the mirrored critical section, the consecutive-generation rule, and .mirror_fault as a premise site (N14-L725, N14-L709)"
bound = true

[[acceptance]]
text = "A1: s32 stage-2 Q20302 spelling_kelvin_as_delta row deleted and 2.3 prose says it is retired (N14-L707)"
bound = true

[[acceptance]]
text = "pre-land checks run and recorded: codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint, gates, grammar gate"
bound = true
+++
