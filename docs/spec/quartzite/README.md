# Quartzite specification -- section index

Status: current

Since 1.0: the pages of [1.0](1.0/README.md) go before the older text on their topics.

Quartzite is the firmware language of the lithos stack: a program over a typed board import (the cuprite board carry), compiled by `qz` from `.qz` sources to a checked binary, a simulation image and a build report. This tree is the complete normative specification for spec edition 0.1. Start with [00_front/](00_front/README.md): goal, the 21 rules, evidence markers, how to read, and the tiers v0 / v0.5 / v1.

Shared kernel rules: [../lithos/registry/CANON.md](../lithos/registry/CANON.md) (cited `CANON Kn`). Decision register: [../DECISIONS.md](../DECISIONS.md) (decision ids `Q<n>`, one to three digits). Workspace code list: [../CODES.md](../CODES.md). Glossary: [../GLOSSARY.md](../GLOSSARY.md). Conformance cards: [cards/CARDS.md](cards/CARDS.md) prints the bug-class cards (Part A) and the three-line cards it lists (Part B); a code marked `row` in section 32 has its case built from its table row and is not printed there.

## 00_front -- entry and orientation

| Sec | File | What it settles |
| --- | --- | --- |
| -- | [00_front/00_title_and_evidence_markers.md](00_front/00_title_and_evidence_markers.md) | scope, edition, licence, where things are, evidence grades [A] [B] [C] [R] |
| -- | [00_front/how_to_read_this_document.md](00_front/how_to_read_this_document.md) | reading order, the bug-class card format, the language-or-library test, citation forms |
| G.0 | [00_front/01_first_programs.md](00_front/01_first_programs.md) | first programs: blink, button, analog read and print, fade, with their board; what a first build may omit; Arduino-to-quartzite table; quick reference |
| 0 | [00_front/s00_goal_rules_key_ideas/](00_front/s00_goal_rules_key_ideas/) | the four-outcome failure model and the waiver shapes, timing as the A5 release premise, rules 1-21, key ideas, the feel, implementation tiers |

## 01_core_language -- program, lexical structure, basic types

| Sec | Path | What it settles |
| --- | --- | --- |
| 1 | [01_core_language/s01_a_complete_program/](01_core_language/s01_a_complete_program/) | a complete v0 monitor program (battery, temperature, console, I2C IMU) checked line by line against the rules, with its response-time table |
| 2 | [01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/](01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/) | rule 19 grammar, tokens, naming, attributes, literals and unit position, the complete vocabulary, and the canonical form of every construct (2.6) |
| 3 | [01_core_language/s03_basic_types_void_noreturn_integers/](01_core_language/s03_basic_types_void_noreturn_integers/) | `void`, `noreturn` and the noreturn ledger; the interval integer model, narrowing stores, refinement, loop accumulators, division |
| 4 | [01_core_language/s04_bits_wrapping_integers_wire_integers_packed_layo.md](01_core_language/s04_bits_wrapping_integers_wire_integers_packed_layo.md) | bit access, `wrapping uN`, wire integers, plain-bit vs restricted types, packed and byte layouts |
| 5 | [01_core_language/s05_logic_levels_polarity_pins_and_ports.md](01_core_language/s05_logic_levels_polarity_pins_and_ports.md) | `bit`, `level`, `bool`; polarity on the board pin; pins, port reads and writes, drive, pin typestate; PWM channel outputs |
| 6 | [01_core_language/s06_enums_and_flag_sets/](01_core_language/s06_enums_and_flag_sets/) | exclusive `enum` and set-typed `flags`, and their interaction with register access kinds |

## 02_numerics_and_measurement -- numbers that carry their meaning

| Sec | Path | What it settles |
| --- | --- | --- |
| 7 | [02_numerics_and_measurement/s07_quantities_and_units.md](02_numerics_and_measurement/s07_quantities_and_units.md) | quantity types, the unit namespace, angle exponent, dB views |
| 8 | [02_numerics_and_measurement/s08_scaled_numbers.md](02_numerics_and_measurement/s08_scaled_numbers.md) | `fixed<..>` scaled numbers and named rounding |
| 9 | [02_numerics_and_measurement/s09_floats.md](02_numerics_and_measurement/s09_floats.md) | `f32`, reported float error, partial-math domain obligations, the non-finite trust gate |
| 10 | [02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/](02_numerics_and_measurement/s10_comparison_bands_and_stateful_store_modes/) | three-valued comparison and bands; stateful store modes and the `static` lifecycle |
| 11 | [02_numerics_and_measurement/s11_compile_time_intervals_tolerances_and_the_engine.md](02_numerics_and_measurement/s11_compile_time_intervals_tolerances_and_the_engine.md) | compile-time intervals, tolerances and the affine engine |
| 12 | [02_numerics_and_measurement/s12_sensors_and_measurement/](02_numerics_and_measurement/s12_sensors_and_measurement/) | a sensor as a claim on a channel, the ADC bound to a cuprite `sense_chain`, parts on a bus (stored configuration, CAN FD, LIN), SPI without mode numbers, sharing a sensor |
| 13 | [02_numerics_and_measurement/s13_time/](02_numerics_and_measurement/s13_time/) | instants, ticks, deadlines, rate contracts, event-domain sources |
| 14 | [02_numerics_and_measurement/s14_vectors_matrices_and_groups.md](02_numerics_and_measurement/s14_vectors_matrices_and_groups.md) | vectors, matrices, rotations and Lie groups; the typed kernel table that is the whole linear-algebra optimiser (14.5) |

## 03_functions_and_profiles -- code and the facts it stands on

| Sec | Path | What it settles |
| --- | --- | --- |
| 15 | [03_functions_and_profiles/s15_functions_purity_effects_pipelines_lambdas_anyti/](03_functions_and_profiles/s15_functions_purity_effects_pipelines_lambdas_anyti/) | functions, purity, inferred effects, lambdas, pipelines, record update, `try`/`orelse`/`catch`, anytime solvers |
| 16 | [03_functions_and_profiles/s16_profiles_parts_boards_programs/](03_functions_and_profiles/s16_profiles_parts_boards_programs/) | part, board and program layers; entry state and rails; the netlist and electrical checks; the circuit model |
| 17 | [03_functions_and_profiles/s17_registers_and_register_groups/](03_functions_and_profiles/s17_registers_and_register_groups/) | registers, register groups, access kinds, multi-owner registers |
| 18 | [03_functions_and_profiles/s18_protected_and_timed_sequences.md](03_functions_and_profiles/s18_protected_and_timed_sequences.md) | protected and timed register sequences, verified on the binary |

## 04_execution_model -- contexts, time, recovery

| Sec | Path | What it settles |
| --- | --- | --- |
| 19 | [04_execution_model/s19_resources_handles_typestate_and_dma/](04_execution_model/s19_resources_handles_typestate_and_dma/) | linear handles, typestate, DMA, claims (including PWM timers, channels and ADC triggers); loaded parts (FPGA, CPLD, IO engines: 19.3); irreversible actuation, arm then fire (19.4) |
| 20 | [04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/](04_execution_model/s20_contexts_tasks_interrupt_handlers_vectors_the_ru/) | tasks and the run line, interrupt handlers and vectors, the vector table, the runtime block |
| 21 | [04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/](04_execution_model/s21_concurrency_locks_schedulability_data_age_watchd/) | locks, what is proven, budgets and schedulability, the `watchdog` line and the heartbeat, data age, interrupt storms |
| 22 | [04_execution_model/s22_hardware_wired_flow_one_arrow/](04_execution_model/s22_hardware_wired_flow_one_arrow/) | hardware-wired flow: one arrow for routes, streams, vectors and run triggers |
| 23 | [04_execution_model/s23_errors_optionals_cleanup_panics/](04_execution_model/s23_errors_optionals_cleanup_panics/) | error sets, optionals, cleanup, panics, restart semantics |
| 24 | [04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md](04_execution_model/s24_placement_memory_spaces_startup_the_stack_bound.md) | placement, memory spaces, startup, the static stack bound |
| 25 | [04_execution_model/s25_persistent_storage.md](04_execution_model/s25_persistent_storage.md) | persistent records and wear, calibration regions, mirrored and ECC storage, retained epochs |
| 26 | [04_execution_model/s26_security.md](04_execution_model/s26_security.md) | secrets and security properties |

## 05_build_policy_and_semantics -- what a build checks and reports

| Sec | Path | What it settles |
| --- | --- | --- |
| 27 | [05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/](05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/) | budgets, variants, the complete waiver list and ceilings, policy entries, the build report |
| 28 | [05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/](05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/) | tests, the bring-up plan, SIL/PIL/HIL as level and backend, b2b, capture and replay, mutation |
| 29 | [05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/](05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/) | compiler pipeline stages and what each IR holds |
| 30 | [05_build_policy_and_semantics/s30_semantic_model.md](05_build_policy_and_semantics/s30_semantic_model.md) | the semantic model |
| 31 | [05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md](05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md) | scope cuts and their tiers: what "works" excludes, each a stated boundary or a v0.5 / v1 item; what each need of the firmware survey got (31.3) |
| 33 | [05_build_policy_and_semantics/s33_decision_index.md](05_build_policy_and_semantics/s33_decision_index.md) | decision index: every language-design item that was once open, with the rule that decides it and its tier |

## 06_diagnostics

| Sec | Path | What it settles |
| --- | --- | --- |
| 32 | [06_diagnostics/s32_error_codes/](06_diagnostics/s32_error_codes/) | every quartzite code by stage, `<code> <slug>`, its section, and the code numbering rules (CANON K30) |

## 07_systems_and_kernel -- control, architecture, kernel

| Sec | Path | What it settles |
| --- | --- | --- |
| 34 | [07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/](07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/) | LTI systems, discretization, the `filter` store mode, certificates, `std.control` (PID family, anti-windup, limiters, `Saturating<T>`) |
| 35 | [07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md](07_systems_and_kernel/s35_the_architecture_model_claims_over_the_context_g.md) | claims over the context graph, `unmodelled` sets, `variant release within(..)`, and (v0.5) the `model` form |
| 36 | [07_systems_and_kernel/s36_the_engineering_kernel_regolith/](07_systems_and_kernel/s36_the_engineering_kernel_regolith/) | what quartzite uses from the regolith engineering kernel |
| 37 | [07_systems_and_kernel/s37_expressiveness_from_blinky_to_a_kernel.md](07_systems_and_kernel/s37_expressiveness_from_blinky_to_a_kernel.md) | expressiveness from Blinky to a kernel; the systems profile (v1) |
| 38 | [07_systems_and_kernel/s38_approachability_the_sub_optimal_choices_people_m.md](07_systems_and_kernel/s38_approachability_the_sub_optimal_choices_people_m.md) | approachability: the sub-optimal choices people make and what the language does with them |
| 39 | [07_systems_and_kernel/s39_guarantees_and_assumptions/](07_systems_and_kernel/s39_guarantees_and_assumptions/) | the guarantees G1-G13, the assumptions they rest on, and the premises A1a-A7 as named terms of the release relation |
| 40 | [07_systems_and_kernel/s40_derived_linearization/](07_systems_and_kernel/s40_derived_linearization/) | derived linearization of plants (v0.5 exact path; v1 model layers) |
| 41 | [07_systems_and_kernel/s41_kernel_capability_and_the_memory_model/](07_systems_and_kernel/s41_kernel_capability_and_the_memory_model/) | kernel capability and the memory model (v0 reservations and MCU subset; v1 kernel profiles) |

## 08_appendices

| App | Path | What it holds |
| --- | --- | --- |
| A | [08_appendices/app_a_sugar_cheat_sheet.md](08_appendices/app_a_sugar_cheat_sheet.md) | spelling cheat sheet |
| B | [08_appendices/app_b_cards_without_mined_or_incident_evidence.md](08_appendices/app_b_cards_without_mined_or_incident_evidence.md) | cards without mined or incident evidence |
| C | [08_appendices/app_c_external_references/](08_appendices/app_c_external_references/) | external references |
| D | [08_appendices/app_d_coverage_of_the_incident_corpus_against_the_mech/](08_appendices/app_d_coverage_of_the_incident_corpus_against_the_mech/) | coverage of the incident corpus against the mechanisms |
| E | [08_appendices/app_e_assumptions_and_their_disposition.md](08_appendices/app_e_assumptions_and_their_disposition.md) | assumptions and the facts held at grade [R] |
| F | [08_appendices/app_f_design_decisions_and_alternatives/](08_appendices/app_f_design_decisions_and_alternatives/) | design decisions and the alternatives weighed |
| G | [08_appendices/app_g_worked_examples.md](08_appendices/app_g_worked_examples.md) | worked examples: the BLDC drive (`esc`, `esc_f`), EPS assist, the ladder across releases |

## cards

[cards/CARDS.md](cards/CARDS.md): the bug-class rationale cards of the v0 controller, timing and storage rules and the conformance case (refusing workspace, accepting workspace, `expect.toml`) of every code quartzite emits.
