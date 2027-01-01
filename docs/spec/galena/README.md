# galena (chapter 6): index

Status: current

Galena is the lithos hardware description language, FPGA first. Lattice only (ECP5 and iCE40 UltraPlus kits, on the open flow) through every 0.x tier; no soft CPU before v1; the flow engines are installed by the user and pinned in the lock, and simulation is the toolchain's own IR evaluator; no verb loads a bitstream on a board ([6.0](6_0_first_design.md)). This folder is the complete, normative galena specification. Shared rules are cited `CANON Kn` and live in [../lithos/registry/CANON.md](../lithos/registry/CANON.md); they are never restated here. Section ids (6.n) are stable anchors; every file carries Up / Prev / Next links.

| Section | File | Contents |
|---|---|---|
| 6.0 | [6_0_first_design.md](6_0_first_design.md) | a first design: blink on the kit board, what `top` is, the build commands, where the engines come from, how the board is programmed |
| 6 and 6.1 | [6_1_thesis.md](6_1_thesis.md) | chapter summary, reader routes, the design rules and their consequences |
| 6.2 | [6_2_type_spine.md](6_2_type_spine.md) | types (integers, encodings, fixed point `fixed<.., frac: n>`, angle `turn`, `vec`/`mat`, `event<d>`), parameter domains, domains are types, no width inference, polarity / encoding / validity, pins and constraints |
| 6.3 | [6_3_module_inst_state_protocols.md](6_3_module_inst_state_protocols.md) | `module`, `inst`, file-level items (one design per programmable device), `state`, `shared`, `mem`, port attribute records, reset style, memories, protocol ports and transfers, state machines (`enum` plus `match`), Verilog construct table |
| 6.4 | [6_4_model_and_impl.md](6_4_model_and_impl.md) | `model`, `impl refines .. map`, tolerance refinement (`refines within`, `encloses within`), coverage, when a model is required, vendor IP and wrapped SystemVerilog, versions, unwritten bodies, plant-solver lowering |
| 6.5 | [6_5_protocols_waves_properties.md](6_5_protocols_waves_properties.md) | the proto cycle layer, waves, properties |
| 6.6 | [6_6_pipes.md](6_6_pipes.md) | pipes (a `module` header with `latency n ii m`) |
| 6.7 | [6_7_clocks_resets_crossings.md](6_7_clocks_resets_crossings.md) | the `fabric` record, clock sources and their owners, the kit fact record, resets, the six crossing primitives, derived constraints, `require multicycle(..)` |
| 6.8 | [6_8_register_map.md](6_8_register_map.md) | register map and memory map: one source |
| 6.9 | [6_9_build_report_and_ledger.md](6_9_build_report_and_ledger.md) | build report, ledger, tests |
| 6.10 | [6_10_imports_and_exports.md](6_10_imports_and_exports.md) | imports and exports (carries), the `interface` literal, case-bound fields, binding per part and by name, pin-bound outputs, the ownership boundary |
| 6.11 | [6_11_complete_program.md](6_11_complete_program.md) | a complete program |
| 6.12 | [6_12_bugs_it_prevents.md](6_12_bugs_it_prevents.md) | bugs it prevents |
| 6.13 | [6_13_diagnostics.md](6_13_diagnostics.md) | diagnostics |
| 6.14 | [6_14_evidence_and_prior_art.md](6_14_evidence_and_prior_art.md) | evidence and prior art: mined bugs, primary documents, the former research targets with their decisions |
| 6.15 | [6_15_v0_cut_and_tiers.md](6_15_v0_cut_and_tiers.md) | v0 cut and tiers (v0 / v0.5 / v1), the v0 ECP5 and iCE40 UltraPlus kits |
| 6.16 | [6_16_decision_index.md](6_16_decision_index.md) | decision index (every former open question with its rule, tier and rationale) |
| cards | [cards/CARDS.md](cards/CARDS.md) | conformance cards: one per diagnostic galena emits, fills a role for, or is the subject of |

Reading order: 6.0 (a complete blink on the kit board), 6.1, then 6.3 (the `uart_tx` state machine) and 6.7 (the crossing table); 6.2 is reference. A reader from Vivado or Quartus starts at 6.12. A second design (blink plus UART echo) is the galena block of [lithos 3.7](../lithos/03_syntax/3_7_per_language_idioms.md). Galena authors no oscillator number (6.7, decision Q726), so a design builds against a board carry: a kit board package (6.0, 6.15) or a cuprite board the user writes.
