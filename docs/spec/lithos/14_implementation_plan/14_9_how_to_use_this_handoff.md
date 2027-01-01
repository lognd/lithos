# 14.9 How to use this handoff

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.8 Implementation risks and mitigations](14_8_implementation_risks_and_mitigations.md) | Next: [lithos orientation](../00_README.md)

## 14.9.1 What everyone reads first (about two hours)

Reading order for a newcomer: the newbie path of [handoff/README.md](../../README.md). This list is the implementer's view of the same order.

1. [lithos orientation](../00_README.md): what lithos is, the product map, the directory layout, how to cite.
2. [1.1 Family](../01_overview/1_1_family.md), [1.4 Tiers](../01_overview/1_4_tiers.md), [1.5 Words met early](../01_overview/1_5_words_met_early.md).
3. [2.1 The model in one page](../02_boundaries/2_1_model_in_one_page.md) and [2.2 Ownership table](../02_boundaries/2_2_ownership_table.md).
4. This chapter: [14 README](README.md), [14.2](14_2_dependency_dag_and_layers.md) (the rules every crate obeys), [14.5](14_5_first_vertical_slice.md) (the acceptance test), your tasks in [14.3](14_3_work_breakdown.md) and their blocks in [14.4](14_4_interface_contracts.md).
5. Reference on demand: [CANON](../registry/CANON.md) (cite by K-number, never restate), [GLOSSARY.md](../../GLOSSARY.md), [CODES.md](../../CODES.md), [DECISIONS.md](../../DECISIONS.md).

## 14.9.2 Reading order per role

Each list is in reading order; the tasks are the ones the role usually owns.

**Kernel (regolith) -- T01-T15, T31-T34, T39.**
1. [4 regolith](../04_regolith/README.md) whole, then [3 Syntax](../03_syntax/README.md) and [13 Compiler](../13_compiler/README.md) stages 0-2.
2. [CANON](../registry/CANON.md) K1, K3, K5, K7-K12, K15, K17, K19-K24, K30, K32-K36 in full; skim K2, K6, K37 (the rows the ledger joins), K38-K48 and K60-K72 for the kinds and terms hematite and fluorite add.
3. [2.4 Interface catalogue](../02_boundaries/2_4_interface_catalogue.md) (registry, edge table, hashes) and [2.6 Flows](../02_boundaries/2_6_cross_product_flows.md).
4. [14.4](14_4_interface_contracts.md) blocks IC-NUM to IC-LEDGER and IC-TIME to IC-SCENARIO.
5. Consumers, for the uses each API must serve: [quartzite s36](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/00_36_the_engineering_kernel_regolith.md) (36.2 layer table), [fluorite 11.2](../../fluorite/FLUORITE_SPEC_part3.md), [hematite 18](../../hematite/HEMATITE_SPEC_part3.md).

**Quartzite compiler -- T21, T22, T23, T38.**
1. [quartzite README](../../quartzite/README.md), [00_front](../../quartzite/00_front/README.md) (rules, key ideas, tiers), the [s01 complete program](../../quartzite/01_core_language/s01_a_complete_program/00_intro.md).
2. [s29 pipeline](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md), then [13 Compiler](../13_compiler/README.md) and [14.4](14_4_interface_contracts.md) IC-AST, IC-FRONTEND, IC-TIR, IC-LEDGER, IC-RECORDS, IC-IO.
3. Parts 01-04 of the quartzite tree in order ([core](../../quartzite/01_core_language/README.md), [numerics](../../quartzite/02_numerics_and_measurement/README.md), [functions and profiles](../../quartzite/03_functions_and_profiles/README.md), [execution model](../../quartzite/04_execution_model/README.md)), with [s05](../../quartzite/01_core_language/s05_logic_levels_polarity_pins_and_ports.md) (PWM and ADC claims) and [s12](../../quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/00_intro.md) before the slice.
4. [05 build policy and semantics](../../quartzite/05_build_policy_and_semantics/README.md), [s32 codes](../../quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md), [07 systems and kernel](../../quartzite/07_systems_and_kernel/README.md) (s34, s35, s39, s40; s41 for the v0 reservations).
5. [CANON](../registry/CANON.md) K2, K6, K9, K10, K16, K18, K19, K25, K28, K29, K37; [cuprite 7.5](../../cuprite/7_5_erc_obligations.md) and [7.19](../../cuprite/7_19_complete_example.md) for the rows quartzite proves; [quartzite cards](../../quartzite/cards/CARDS.md).

**Galena compiler -- T26, T44.**
1. [galena README](../../galena/README.md), [6.1](../../galena/6_1_thesis.md) to [6.8](../../galena/6_8_register_map.md) in order.
2. [6.9](../../galena/6_9_build_report_and_ledger.md), [6.10](../../galena/6_10_imports_and_exports.md), [6.11 complete program](../../galena/6_11_complete_program.md), [6.13 diagnostics](../../galena/6_13_diagnostics.md), [6.15 cut](../../galena/6_15_v0_cut_and_tiers.md), [6.16 decisions](../../galena/6_16_decision_index.md), [cards](../../galena/cards/CARDS.md).
3. [CANON](../registry/CANON.md) K2, K4, K6, K25, K26, K27, K37; [14.4](14_4_interface_contracts.md) IC-TIR, IC-LTI (`discrete_plant`), IC-LEDGER; [11 Testing](../11_testing/README.md) for Verilator `sim` and `twin(impl)`.
4. [cuprite 7.19 `esc_f`](../../cuprite/7_19_complete_example.md) for the rows galena proves.

**Cuprite compiler -- T20, T45.**
1. [cuprite README](../../cuprite/README.md), [7.1](../../cuprite/7_1_thesis.md) to [7.4](../../cuprite/7_4_case_space.md), then [7.5 ERC and obligations](../../cuprite/7_5_erc_obligations.md) (the heart of v0).
2. [7.6](../../cuprite/7_6_interface_protos.md) to [7.15](../../cuprite/7_15_bring_up_plan.md), [7.17 carries](../../cuprite/7_17_carries.md), [7.18 diagnostics](../../cuprite/7_18_diagnostics.md), [7.19 complete examples](../../cuprite/7_19_complete_example.md), [7.21 cut](../../cuprite/7_21_v0_cut_and_tiers.md), [7.22 decisions](../../cuprite/7_22_decision_index.md), [cards](../../cuprite/cards/CARDS.md).
3. [CANON](../registry/CANON.md) K2, K3, K4, K6, K14, K31, K37, K61; [14.4](14_4_interface_contracts.md) IC-NET, IC-TIR, IC-LEDGER, IC-SYM (plant composer).
4. For T45: [7.16 views](../../cuprite/7_16_views.md), [7.20 interchange](../../cuprite/7_20_interchange.md), [7.20a manufacturing hand-off](../../cuprite/7_20a_manufacturing_handoff.md).

**Hematite compiler -- T27, T35.**
1. [hematite 0-2](../../hematite/HEMATITE_SPEC.md) (conventions, thesis, object model), then 3-12 in order.
2. [hematite 13 grammar, 14 diagnostics, 15 worked examples](../../hematite/HEMATITE_SPEC_part2.md).
3. [hematite 16 cut, 17 parity, 18 implementation notes, 19 decisions, appendices](../../hematite/HEMATITE_SPEC_part3.md); [cards](../../hematite/cards/CARDS.md).
4. [CANON](../registry/CANON.md) K38-K48, K43, K44, K62; [14.1.4](14_1_repo_and_crates.md#1414-product-crates-ip-1) (crate split, `regolith-uncertain` for the affine engine); [14.4](14_4_interface_contracts.md) IC-SYM, IC-STRUCT, IC-BAND, IC-PRODUCER.

**Fluorite compiler -- T28, T36.**
1. [fluorite 0-4](../../fluorite/FLUORITE_SPEC.md) (conventions, thesis, object model, checks, ladder).
2. [fluorite 5 grammar, 6 carries, 7 diagnostics, 8 worked examples](../../fluorite/FLUORITE_SPEC_part2.md).
3. [fluorite 9 cut, 10 parity, 11 implementation notes, 12 decisions, 13 risks, appendices](../../fluorite/FLUORITE_SPEC_part3.md); [cards](../../fluorite/cards/CARDS.md).
4. [CANON](../registry/CANON.md) K60-K72, K44, K45; [14.4](14_4_interface_contracts.md) IC-NET, IC-CHECK, IC-PROFILE, IC-PRODUCER.

**CLI and tools (`lithos`, `magnetite`, `lithos-io`, `lithos-protocol`, producers) -- T16-T19, T29.**
1. [10 Tools](../10_tools/README.md) whole; [13 Compiler](../13_compiler/README.md) records protocol and determinism.
2. [1.6 Bringing a project in](../01_overview/1_6_bringing_a_project_in.md); [2.4](../02_boundaries/2_4_interface_catalogue.md) and [2.6](../02_boundaries/2_6_cross_product_flows.md).
3. [CANON](../registry/CANON.md) K3, K8, K17, K20, K21, K32, K33, K36; [14.4](14_4_interface_contracts.md) IC-LEDGER, IC-RECORDS, IC-PRODUCER, IC-IO, IC-MAGNETITE, IC-STORE.
4. [14.5](14_5_first_vertical_slice.md): the CLI prints all eight outputs; [14.6.3](14_6_release_plan_and_versioning.md#1463-release-procedure).

**Test harness (lithos-sim, adapters, conformance runner, parity, CI) -- T24, T25, T30, T34, T41, T42, T43.**
1. [11 Testing](../11_testing/README.md) whole; [quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) and [s36.8](../../quartzite/07_systems_and_kernel/s36_the_engineering_kernel_regolith/02_36_8_boundary_the_simulator_and_scenarios.md).
2. [14.1.7 conformance tree](14_1_repo_and_crates.md#1417-conformance-tree-ip-4), [14.6.5 CI gates](14_6_release_plan_and_versioning.md#1465-ci-gates), [14.7.3 GPL isolation](14_7_licensing_and_docs.md#1473-gpl-isolation-mechanics).
3. [CANON](../registry/CANON.md) K12, K16, K19, K20, K26; [14.4](14_4_interface_contracts.md) IC-SCENARIO, IC-RNG, IC-COSIM.
4. Every product's `cards/CARDS.md` (the case corpus) and the parity plans: [hematite 17](../../hematite/HEMATITE_SPEC_part3.md), [fluorite 10](../../fluorite/FLUORITE_SPEC_part3.md), and the product rows of the parity table in [11 Testing](../11_testing/README.md).

## 14.9.3 Working rules

- **The spec is the ground truth; the slice is the test.** A behaviour not stated in the handoff is not implemented on a guess: write the conformance case that would pin it, find the governing rule (CANON, the owning chapter, the decision register) and, if none exists, file a spec defect against the owning section.
- **Cite, never restate.** Code comments and PRs cite `CANON Kn`, section ids (`qz s21.4`, `galena 6.7`, `cuprite 7.5`, `lithos 4.6`) and decision ids (`decision Q815`, `U-D11`, `IP-4`).
- **Interfaces first.** A public API change edits the IC block in [14.4](14_4_interface_contracts.md) before the code (14.4.2).
- **One owner.** Every crate, family of codes and spec family has one owning task ([14.3.4](14_3_work_breakdown.md#1434-coverage-matrix-every-spec-section-family-has-an-owner)); a change outside a task's crates goes through the owner.
- **Codes are never bare.** Every diagnostic, doc line and test name prints `<code> <slug>`.
- **Team or solo.** A team starts the thirty-two day-one tasks against stubs; a solo implementer follows the critical path of [14.3.5](14_3_work_breakdown.md#1435-critical-path-u-d37), lands slice 1, then takes 0.2 in the order galena, hematite, fluorite.
