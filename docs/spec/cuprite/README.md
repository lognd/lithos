# 7. cuprite: electrical, board and system design

Status: current

Since 1.0: the pages of [1.0](1.0/README.md) go before the older text on their topics.

Cuprite is the electrical language in which a system is boards, harnesses, mates and external ports, and a board is a set of claims over typed part facts. Compiling either proves, relative to the part facets it is given ([7.3b](7_3b_facet_files.md#what-a-facet-row-is-worth)), every electrical obligation (a claim the board must prove; [chapter 1, 1.5](../lithos/01_overview/1_5_words_met_early.md)) at every point of the case space (power mode x rail state x corner x mating x silicon revision x supply event x life; a corner is one extreme mix of temperature, supply and part tolerance), or refuses with the missing fact named; there is no warning tier: every code is `error` except the `report` class of [7.18](7_18_diagnostics.md); a waivable code is waived only per site, by a counted `assume(..)` or `assumed(..)` with a reason and an expiry, never by a policy line; and a `report` row never proves an obligation. Ports sit at the edges and are instances of the protos of [chapter 3](../lithos/03_syntax/README.md); nets live inside boards. The released netlist is a carry (a typed, hashed file another product reads; [chapter 1, 1.5](../lithos/01_overview/1_5_words_met_early.md)) that firmware, RTL, mechanical and thermal work read, so no pin, address, polarity or tolerance is ever restated. What cuprite cannot prove alone it publishes as `Obligation@1` rows that the owning product proves (CANON K8). Cuprite also owns the electrical and electromechanical plant of a drive and the sense chains firmware reads. Syntax is the family syntax of [chapter 3](../lithos/03_syntax/README.md); this specification defines the system and board model, the reference layer, the port bands, the rule set, the budget machinery and the carries cuprite exports and imports.

Binding shared rules: [CANON](../lithos/registry/CANON.md) (cited `CANON Kn`). Conformance cards: [cards/CARDS.md](cards/CARDS.md).

New to electronics? Read the Hardware words table ([chapter 1, 1.5](../lithos/01_overview/1_5_words_met_early.md)), then the first board in [7.19](7_19_complete_example.md#first-board) with the facets it uses in [7.3b](7_3b_facet_files.md), then the Objects table of [7.3](7_3_board_model.md); [7.2](7_2_system_scope.md) matters once there are two boards. Then read the complete boards in [7.19](7_19_complete_example.md) (each line marked `// v0.5` is outside v0, as that section's head says); [7.3](7_3_board_model.md) to [7.18](7_18_diagnostics.md) are reference.

Know KiCad, new to lithos? Read [chapter 1, 1.7](../lithos/01_overview/1_7_starting_a_new_design.md), the [first board](7_19_complete_example.md#first-board), the [linear regulator facet](7_3b_facet_files.md#a-linear-regulator) and the [first MCU and USB-C receptacle facets](7_3b_facet_files.md#a-first-mcu-and-a-usb-c-receptacle), then [A USB-C sink](7_6_interface_protos.md#a-usb-c-sink); the ERC rows the first board prints are E1 to E4, E6 and E15 ([7.5](7_5_erc_obligations.md)), and what v0 does not check (decoupling among them) is listed in [7.21](7_21_v0_cut_and_tiers.md#not-checked-in-v0).

## Files

| Section | File | Contents |
|---|---|---|
| 7.1 | [7_1_thesis.md](7_1_thesis.md) | design rules, the field bugs cuprite refuses, what a skeptic gives up |
| 7.2 | [7_2_system_scope.md](7_2_system_scope.md) | containers (board, harness, system), ports, connector families and the mate table, cables and harnesses, systems, stub boards; `board_mech`, `cable_mech`, `system_mech` exports |
| 7.3 | [7_3_board_model.md](7_3_board_model.md) | objects, quantities, typed part facts (incl. CSA, ADC, gate-driver and FET facets), rails and `firmware_absent`, power modes (incl. drive modes) and boot, thermal assumption (`part_temp` rows), gate-driver and CSA datasheet facts, conduction paths, `boot <part> { }` with value sources and the derived `loaded` row, std patterns (`inst std.half_bridges`, `std.chopper`, `std.one_shot`) and the dead-time row, board obligation rows (`require <row_kind> ..`: `hard_fault`, `heartbeat`, `duty_max`, `phase_limit`, `drive_limit`, `part_temp`, `one_shot`), the `mech { }` block |
| 7.3a | [7_3a_grammar.md](7_3a_grammar.md) | the cuprite grammar: board, module, harness, system, value sources, the obligation row kinds, every row form, terminators, retired spellings |
| 7.3b | [7_3b_facet_files.md](7_3b_facet_files.md) | the `.cupp` facet file: form, header, what a row is worth as evidence, complete facets, the `states`, `paths` and `logic` sections, pin ranges and rating groups, an FPGA excerpt, what ships |
| 7.4 | [7_4_case_space.md](7_4_case_space.md) | case axes, state axes (`axis`, facet `states`, the product rule and the `cases.max` cap), supply events |
| 7.5 | [7_5_erc_obligations.md](7_5_erc_obligations.md) | ERC rows E1-E26, sense chains, latency-aware obligations (H1, H9, H14 and the other rows) |
| 7.6 | [7_6_interface_protos.md](7_6_interface_protos.md) | interface protos |
| 7.7 | [7_7_reference_layer.md](7_7_reference_layer.md) | reference layer: grounds, bonds, shields |
| 7.8 | [7_8_port_bands_impedance.md](7_8_port_bands_impedance.md) | port bands and impedance |
| 7.9 | [7_9_facility_power.md](7_9_facility_power.md) | facility power |
| 7.10 | [7_10_inline_versus_producer.md](7_10_inline_versus_producer.md) | inline analysis versus producers |
| 7.11 | [7_11_power_budget_by_mode.md](7_11_power_budget_by_mode.md) | power budget by mode |
| 7.12 | [7_12_netlist_demand_select.md](7_12_netlist_demand_select.md) | single-source netlist, `Supply` and `select` |
| 7.13 | [7_13_spice_as_producer.md](7_13_spice_as_producer.md) | SPICE as a producer; the plant composer (`Plant<s>`, `compose`, `electrical { }`); fidelity of analog models |
| 7.14 | [7_14_pcb_intent_layout.md](7_14_pcb_intent_layout.md) | PCB intent and layout check |
| 7.15 | [7_15_bring_up_plan.md](7_15_bring_up_plan.md) | bring-up plan |
| 7.16 | [7_16_views.md](7_16_views.md) | views |
| 7.17 | [7_17_carries.md](7_17_carries.md) | carries exported and imported |
| 7.18 | [7_18_diagnostics.md](7_18_diagnostics.md) | diagnostics |
| 7.19 | [7_19_complete_example.md](7_19_complete_example.md) | complete examples: first board, LDO and LED, a small MCU board, the sensor board, the BLDC inverter and its `esc_f` variant |
| 7.20 | [7_20_interchange.md](7_20_interchange.md) | interchange |
| 7.20a | [7_20a_manufacturing_handoff.md](7_20a_manufacturing_handoff.md) | manufacturing hand-off |
| 7.21 | [7_21_v0_cut_and_tiers.md](7_21_v0_cut_and_tiers.md) | v0 cut and tiers (v0, v0.5, v1) |
| 7.22 | [7_22_decision_index.md](7_22_decision_index.md) | decision index |
| cards | [cards/CARDS.md](cards/CARDS.md) | rationale cards and conformance cases; every cuprite code has a full case or a generated stub ([lithos 11.11](../lithos/11_testing/11_11_conformance_suite.md)) |

Next: [7.1 Thesis](7_1_thesis.md)
