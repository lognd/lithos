# lithos specification

Status: current

Ratified specification, edition 0.1, with shared rules CANON v22. The implementation is partial (see the next paragraph). This directory is the complete material for planning and implementing the lithos toolchain: every cross-reference points inside it, every decision is made and recorded in [DECISIONS.md](DECISIONS.md), and scope that v0 does not build is cut into named tiers rather than left open.

What exists today: No toolchain has been released: there is nothing to install, from this repository `qz check` and `qz build` run on `examples/blinky` for a subset of quartzite, and no other command in this specification runs yet. Planned hosts are Linux and macOS, and Windows for build, flash and simulation without bit identity; three MCU parts and two kit boards are to ship with first-party facets, and part generators start others from vendor files the user supplies; the FPGA flow is Lattice ECP5 kits only; there is no soft CPU before v1 ([lithos 1.7, What exists today](lithos/01_overview/1_7_starting_a_new_design.md)).

## What lithos is

In plain terms: each lithos language describes one part of a product (its firmware, FPGA logic, circuit board, mechanics, or fluids and cooling), and the `lithos` tool checks that the parts agree with each other and that every limit the design states is met, or says which are not met yet. The words in the next paragraph are defined in [1.5 words met early](lithos/01_overview/1_5_words_met_early.md) and the [GLOSSARY](GLOSSARY.md).

lithos is a family of typed engineering languages built on one shared kernel, regolith. Each language is a product that owns one engineering discipline and writes the facts of that discipline once: quartzite (firmware for microcontrollers), galena (FPGA logic), cuprite (circuit boards), hematite (mechanics and tolerancing) and fluorite (fluids and thermal). A fact crosses to another product only as a carry: one typed, hashed `.lart` file with a role (`value`, `intent` or `proof`). The `lithos` command joins every product's results into one workspace ledger in which every claim ends `proved`, `refuted(<witness>)` or `unproved: <what>`, each with a grade, and a release refuses every row that is refuted, unproved without a counted waiver, or graded below what its claim and the policy admit. Compilers never run an open-ended numerical search on their own (a compiler evaluates inline only a total method, lithos 1.2); such search runs in out-of-process producers (the feldspar packs) whose results are carries a kernel checker rechecks or grades. Diagnostics are always printed as `<code> <slug>` with a fix-it.

## The six specifications and the kernel

| specification | binary | owns | index |
|---|---|---|---|
| lithos (umbrella) and the regolith kernel | `lithos` (CLI with magnetite inside), `lithos-sim`, `feldspar-*` producers; regolith is library crates only | numbers, units, kinds, the type spine, bands and intervals, the carry format and hashes, the obligation spine and ledger join, the numeric profile, `sym` and `lti`, the diagnostic registry; the workspace, manifest, lock, CLI, test levels, simulator, producers, release record, compiler architecture, conformance corpus and the implementation plan | [lithos/00_README.md](lithos/00_README.md) |
| quartzite | `qz` | firmware: tasks with derived priorities, typed sensors and handles, budgets, supervision, storage; compiled, assembled and linked by the toolchain itself (no C compiler needed; decision N14-Q221) | [quartzite/README.md](quartzite/README.md) |
| galena | `gln` | FPGA logic: clock domains as types, crossings, register maps, galena IR, the Lattice ECP5 open flow | [galena/README.md](galena/README.md) |
| cuprite | `cup` | boards: part facets, netlist, rails, power modes, ERC rows, sense chains, the board's plant, the cross-product obligation rows | [cuprite/README.md](cuprite/README.md) |
| hematite | `hem` | mechanics: datum skeletons on STEP bodies, tolerancing, fits, stacks, mates, heat paths, strength checks | [hematite/README.md](hematite/README.md) |
| fluorite | `flu` | fluids and thermal: demands, flow networks, media, operating points, thermal nets | [fluorite/README.md](fluorite/README.md) |

How they relate:

- **One kernel, no product-to-product links.** Every product compiler is a front end over regolith: stages 0-2 (fact base, lossless syntax tree, typed IR) are shared, later stages belong to the product ([lithos 13](lithos/13_compiler/README.md)). No product crate depends on another, regolith depends on no product, and one crate (`lithos-io`) writes every file.
- **Carries are the only interface.** Who owns which fact, and which carries may cross which edge, is the edge table of CANON K4 ([lithos 2](lithos/02_boundaries/README.md)). Examples: cuprite exports `board_netlist` and `board_mech`; quartzite and galena read the netlist and prove the board's obligation rows (dead time, ADC settle window, heartbeat, panic path); hematite exports heat-path conductances; fluorite proves cuprite's `part_temp` rows and returns `Proof@1 thermal_intent`. A plant `input .. from <product>:<path>` is a port binding (CANON K4 footnote): it names a published handle id, moves no value, and an unresolved one is `R20201 name_unresolved` at the join.
- **One shared syntax and one rule registry.** The lexical and declaration grammar is shared ([lithos 3](lithos/03_syntax/README.md)); the binding cross-product rules are CANON K1-K48, K60-K72 and K80 (K49-K59 and K73-K79 reserved), cited as `CANON Kn` and never restated ([CANON](lithos/registry/CANON.md)).

## Reading order for a planner or implementer agent

**Newbie path** (no prior knowledge of the family; read in this order):

1. This file, then [lithos/00_README.md](lithos/00_README.md) (orientation, product map, citation rules).
2. [lithos 1](lithos/01_overview/README.md), in this one order (the other entry files defer to it): [1.1 the family](lithos/01_overview/1_1_family.md), [1.5 words met early](lithos/01_overview/1_5_words_met_early.md) (only the "Read these first" list at its head; look the other rows up as you meet the words), [1.2 design values](lithos/01_overview/1_2_design_values.md), [1.4 tiers and the toolchain plan](lithos/01_overview/1_4_tiers.md), then the syntax basics of [3.2 lexical grammar](lithos/03_syntax/3_2_lexical_grammar.md) and [3.4 quantities](lithos/03_syntax/3_4_quantities.md), then [1.3 the tour](lithos/01_overview/1_3_tour.md) (one sensor board end to end), then [1.7 starting a new design](lithos/01_overview/1_7_starting_a_new_design.md) and [10.1 First errors](lithos/10_tools/10_1_lithos_cli.md).
3. Write something small, one product at a time (each link is that product's smallest complete file): [cuprite 7.19 First board](cuprite/7_19_complete_example.md#first-board); quartzite [appendix G.0](quartzite/08_appendices/app_g_worked_examples.md#g0-the-smallest-programs-v0) (then the program of [s01](quartzite/01_core_language/s01_a_complete_program/00_intro.md)); [hematite 15.0](hematite/HEMATITE_SPEC_part2.md) (first file); [fluorite 8.0](fluorite/FLUORITE_SPEC_part2.md) (one chip, one heatsink, no imports); galena 6.0 (blink on the kit board, in the [galena specification](galena/README.md)); and the `test` form of [11.2](lithos/11_testing/11_2_test_form.md). The workspace around each (manifests, package paths, expected output) is [lithos 1.7, First three projects](lithos/01_overview/1_7_starting_a_new_design.md); the firmware project still lacks a printed board listing, as 1.7 states.
4. [lithos 2 Boundaries](lithos/02_boundaries/README.md) (ownership, carries, roles, edges); optionally, [lithos 13.9](lithos/13_compiler/13_9_worked_example_bldc_six_facets.md) (the BLDC inverter through six facets, written for implementers) to see every seam once.
5. [The implementation plan, lithos 14](lithos/14_implementation_plan/README.md), in particular [14.5 the first vertical slice](lithos/14_implementation_plan/14_5_first_vertical_slice.md) and [14.9 how to use this handoff](lithos/14_implementation_plan/14_9_how_to_use_this_handoff.md) (reading order per implementer role).
6. The product specification of the task at hand: cuprite and quartzite first (toolchain 0.1), then galena, hematite and fluorite (toolchain 0.2). Each index lists its sections, its cut table and its cards.
7. Look words up in [GLOSSARY.md](GLOSSARY.md) as they appear.

**Reference path** (an implementer who knows the shape and needs the rule):

1. The owning section, by its stable id (`lithos 4.6`, `quartzite s21`, `galena 6.7`, `cuprite 7.5`, `hematite 15.5`, `fluorite 3.3`).
2. [CANON](lithos/registry/CANON.md) for the shared rule it cites (`CANON Kn`).
3. [CODES.md](CODES.md) for any diagnostic code (slug, emitter, stage, owning section) and the product's diagnostics section for its template.
4. [DECISIONS.md](DECISIONS.md) for why a rule is as it is (`decision <id>`), and the product cut table for its tier.
5. The interface contracts of [lithos 14.4](lithos/14_implementation_plan/14_4_interface_contracts.md) and the work breakdown of [lithos 14.3](lithos/14_implementation_plan/14_3_work_breakdown.md) for the crate that implements it.

The acceptance test of the whole specification is the first vertical slice: if one of its expected outputs cannot be produced from this directory alone, the specification is defective.

## Directory map

```
docs/spec/          (named handoff/ in older documents)
  README.md        this file: entry point
  DECISIONS.md     decision register: every decision with id, rule, rationale and the sections it lives in
  GLOSSARY.md      every keyword and shared word, the hashes, retired spellings (old -> new)
  CODES.md         every diagnostic code: <code> <slug> | emitter | stage/family | owning section
  lithos/          umbrella and regolith kernel: 00_README.md, chapters 01, 02, 03, 04, 10, 11, 13, 14, registry/
  quartzite/       quartzite sections s00-s41 in parts 00_front .. 08_appendices, cards/
  quartzite/1.0/   the compact reference of the release 1.0: a page there goes before every older text on its topic
  galena/          galena chapter 6, one file per section 6.1-6.16, cards/
  cuprite/         cuprite chapter 7, one file per section 7.1-7.22, cards/
  cuprite/1.0/     the same for boards
  hematite/        hematite specification in three parts (sections 0-19, appendices A-C), cards/
  fluorite/        fluorite specification in three parts (sections 0-13, appendices), cards/
```

| top-level file or directory | index |
|---|---|
| [README.md](README.md) | this file |
| [DECISIONS.md](DECISIONS.md) | decision register |
| [GLOSSARY.md](GLOSSARY.md) | glossary |
| [CODES.md](CODES.md) | diagnostic code list |
| [lithos/](lithos/00_README.md) | [lithos/00_README.md](lithos/00_README.md); chapters [1](lithos/01_overview/README.md), [2](lithos/02_boundaries/README.md), [3](lithos/03_syntax/README.md), [4](lithos/04_regolith/README.md), [10](lithos/10_tools/README.md), [11](lithos/11_testing/README.md), [13](lithos/13_compiler/README.md), [14](lithos/14_implementation_plan/README.md); registry [CANON](lithos/registry/CANON.md), [RENUMBER](lithos/registry/RENUMBER.md) |
| [quartzite/](quartzite/README.md) | [quartzite/README.md](quartzite/README.md) |
| [galena/](galena/README.md) | [galena/README.md](galena/README.md) |
| [cuprite/](cuprite/README.md) | [cuprite/README.md](cuprite/README.md) |
| [hematite/](hematite/README.md) | [hematite/README.md](hematite/README.md) |
| [fluorite/](fluorite/README.md) | [fluorite/README.md](fluorite/README.md) |

Every chapter and section index carries an Up link; lithos, galena and cuprite section files also carry Prev and Next.

## Tiers

A tier is a release step of one product, set by the manifest key `[<product>] version` in `lithos.toml`; it is not a rank and not a compiler stage ([lithos 1.4](lithos/01_overview/1_4_tiers.md)).

| tier | meaning |
|---|---|
| v0 | the first complete, shippable language of the product: every rule in its specification except the rows its cut table places later. A construct outside the compiler's tier is refused at stage 1 with the product's tier code (`Q10001 tier_construct_not_in_tier`, `G10001 construct_outside_tier`, `C10001 construct_outside_tier`, `H10001 construct_outside_tier`, `F10001 construct_outside_tier`; quartzite's slug differs from the other four), never ignored. |
| v0.5 | specified now and built next: items that need a producer, an engine or a model v0 does not ship (for example the dead-time driver half, the FPGA-HIL rig backend, k-induction, `regolith-lsp`). |
| v1 | specified in this edition as a tier statement and built later (hematite and fluorite call this step "later"): items that need a model or data path no v0.5 product provides. |

Tiers are delivered by toolchain releases, all 0.x: 0.1 (kernel core, CLI core, cuprite v0, quartzite v0, the vertical slice), 0.2 (galena, hematite and fluorite v0, the evidence verbs, which are the first v0.5 tools items, and the tour), 0.3 (the first v0.5 language items: galena block export, the skeleton importers; and the analysis verbs; quartzite `extern "C"` is v0, decision N14-Q217), later (v1). Each product's cut table is the normative list: [quartzite s31](quartzite/05_build_policy_and_semantics/s31_scope_cuts_and_tiers.md), [galena 6.15](galena/6_15_v0_cut_and_tiers.md), [cuprite 7.21](cuprite/7_21_v0_cut_and_tiers.md), hematite section 16 and fluorite section 9 (in their part 3 files), and the [cut register](DECISIONS.md#cut-register).

## The BLDC running example

One BLDC three-phase inverter runs through every facet; each facet cites the same canonical facts.

| facet | where | what it shows |
|---|---|---|
| lithos | [14.5 first vertical slice](lithos/14_implementation_plan/14_5_first_vertical_slice.md), [13.9 six facets](lithos/13_compiler/13_9_worked_example_bldc_six_facets.md) | the toolchain 0.1 workspace `examples/bldc_esc/` and its eight expected outputs; one claim through every compiler stage and the join |
| cuprite | [7.19 complete examples](cuprite/7_19_complete_example.md) | the board `esc_a` (MCU-timer PWM) with its expected check results, and the variant `esc_f` (PWM in fabric) |
| quartzite | [appendix G worked examples](quartzite/08_appendices/app_g_worked_examples.md) | the FOC current loop `esc` (G.1) and the same drive with PWM in fabric (G.1b) |
| galena | [6.11 a complete program](galena/6_11_complete_program.md) | the BLDC current loop in fabric for `esc_f`, with `std.heartbeat_watchdog` and `std.half_bridge` |
| hematite | [part 2, section 15](hematite/HEMATITE_SPEC_part2.md) | 15.5 the enclosure `esc_box` for `esc_a`, 15.5a the heatsink-wall variant `esc_sink`, 15.6 rotor dynamics |
| fluorite | [part 2, section 8](fluorite/FLUORITE_SPEC_part2.md) | 8.1 the chiller loop the BLDC pump drives, 8.2 the inverter heatsink in a sealed enclosure |

## Registry documents

| document | what it is | how it is cited |
|---|---|---|
| [CANON](lithos/registry/CANON.md) | the binding shared rules K1-K48, K60-K72 and K80 (K49-K59 and K73-K79 reserved) (ids, edges, carries, hashing, obligations, codes); K-numbers are permanent | `CANON Kn` |
| [RENUMBER](lithos/registry/RENUMBER.md) | how diagnostic codes reached their final numbers; vacated numbers are never reused | by edition record |
| [CODES.md](CODES.md) | every live diagnostic code once: code, slug, meaning, tier, defining section and case path (the stage is the first digit of the code; the emitter is in the registry row and the product's diagnostics table) | `<code> <slug>`, never a bare number |
| [GLOSSARY.md](GLOSSARY.md) | every keyword and shared word with its meaning, owner and section; retired spellings with their replacements | by word |
| [DECISIONS.md](DECISIONS.md) | the decision register: stable id, the rule, a one-line rationale, the sections where it lives | `decision <id>`; anchor `DECISIONS.md#<id in lower case>` |

## Conformance cards and cases

Each product has one cards file: [quartzite/cards/CARDS.md](quartzite/cards/CARDS.md), [galena/cards/CARDS.md](galena/cards/CARDS.md), [cuprite/cards/CARDS.md](cuprite/cards/CARDS.md), [hematite/cards/CARDS.md](hematite/cards/CARDS.md), [fluorite/cards/CARDS.md](fluorite/cards/CARDS.md). Kernel, test, workspace and producer codes (`R`, `T`, `M`, `P`) are cased from their registry rows in [lithos 4.11](lithos/04_regolith/4_11_diagnostic_registry.md), [10.1](lithos/10_tools/10_1_lithos_cli.md) (the `M` and `P` table) and [11.5](lithos/11_testing/11_5_cosimulation.md) under the `lithos/` case directory.

- **Rationale card** (bug class): title; evidence line (`[A] owner/repo@commit (date: subject)` or a datasheet locator); the naive design; the lithos form that is refused with `<code> <slug>`; the correct form; one sentence of why.
- **Conformance case**: the directory `conformance/<dir>/<code>_<slug>/` with `refuse/` (a minimal workspace the verb must refuse with exactly that diagnostic), `accept/` (the same workspace with the one fix applied), `expect.toml` (schema 1: code, slug, emitter stage, the expected span and message substrings, allowed other codes) and `card.md`. Every registered code has a case directory and the registry build fails otherwise. A case is `full` (sources, stanza, card) or a `stub` generated from the code's registry row; the cards files hold the stanzas of the `full` cases (`tools/conformance_lint.py` prints the current counts), every other code starts as a stub that the task implementing the check converts to `full`, and a toolchain release lists its remaining stubs as `uncased` (lithos 11.11, Coverage of the registry). The format, directory rules and coverage rules are [lithos 11.11](lithos/11_testing/11_11_conformance_suite.md); parity suites against reference tools are [lithos 11.12](lithos/11_testing/11_12_parity_suites.md).

## License

- Software, every crate, the conformance fixtures and the card test cases: MIT. The std packages and all first-party code that lands in a user image (runtime, startup, helpers, law source): MIT-0.
- This specification text and the cards: CC BY 4.0.
- Everything linked or copied into what ships is MIT-compatible with no added obligation (MIT, MIT OR x, MIT-0, 0BSD, Unlicense). Generated output (C, HDL, runtime snippets) carries no license condition: lithos claims nothing over it, and what lithos copies into it is MIT-0. No toolchain library (C library, `libgcc`) is linked into a firmware image; the build checks it. External tools are installed by the user and never bundled.
- GPL appears only in the separate, test-only simavr-derived harness (its own Cargo workspace), which is never linked into or published with MIT code.
- Copyright holder line: `Copyright (c) 2026 Logan Dapp`.

The license texts, the per-artifact table and the GPL isolation mechanics are [lithos 14.7](lithos/14_implementation_plan/14_7_licensing_and_docs.md) (decisions [DR-1.1](DECISIONS.md#dr-1-1), [Q815](DECISIONS.md#q815), [U-D5](DECISIONS.md#u-d5)).

## Implementation plan

[lithos 14](lithos/14_implementation_plan/README.md) is the plan: repository and crates (14.1), dependency DAG and build layers (14.2), the work breakdown into tasks T01-T45 with done-criteria as conformance cases and the critical path (14.3), the interface contracts (14.4), the first vertical slice (14.5), the release plan and versioning (14.6), licensing and documentation (14.7), implementation risks (14.8) and how to use this handoff per implementer role (14.9).
