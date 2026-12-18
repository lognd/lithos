# lithos: orientation for the whole specification

Status: current

Ratified specification, edition 0.1. The implementation is partial (see the next paragraph). Every decision is made and recorded in the decision register; scope is cut into product tiers (v0, v0.5, later) rather than left open.

What exists today: No toolchain has been released and there is nothing to install: from this repository `qz check` and `qz build` run on `examples/blinky` for a subset of quartzite, and no other product verb runs yet ([1.7, What exists today](01_overview/1_7_starting_a_new_design.md)). Galena v0 is Lattice ECP5 kits only; there is no soft CPU before v1.

## What lithos is

lithos is a family of typed engineering languages built on one kernel, regolith. Each language is a product that owns one discipline and writes its own carries: quartzite (firmware for microcontrollers), galena (FPGA logic), cuprite (boards), hematite (mechanics) and fluorite (fluids and thermal). A design fact is written once, by the product that owns it, and crosses to other products as a carry: one typed, hashed `.lart` file with a role (`value`, `intent` or `proof`). The `lithos` command joins every product's results into one workspace ledger in which every claim ends `proved`, `refuted(<witness>)` or `unproved: <what>`, each with a grade; a release refuses every row that is refuted, unproved without a counted waiver, or graded below what its claim and the policy admit. Compilers never run an open-ended numerical search on their own (a compiler evaluates inline only a total method, 1.2); such search runs in out-of-process producers (the feldspar packs) whose results are carries a kernel checker rechecks or grades. Diagnostics are always printed as `<code> <slug>` with a fix-it.

This specification is the only material a planner or implementer needs. It is self-contained: every cross-reference points inside this tree, and external facts appear only as evidence lines (`[A] owner/repo@commit`, `[B] document and locator`, `[C] vetted secondary`).

Licenses: every shipped crate is MIT, and everything linked or copied into what ships is MIT-compatible with no added obligation; generated output carries no license condition (what lithos copies into it is MIT-0); external tools are installed by the user, never bundled; GPL appears only in the separate, test-only simavr-derived harness (its own Cargo workspace, never linked into or published with MIT code); this specification text and its cards are CC BY 4.0 ([14.7](14_implementation_plan/14_7_licensing_and_docs.md)).

## Product map

| Product | Directory | Binary | What it owns | First tier (toolchain) |
|---|---|---|---|---|
| lithos and regolith | [lithos/](00_README.md) | `lithos` (CLI, with magnetite inside), `lithos-sim`, `feldspar-*` producers; regolith is crates only | the kernel (numbers, units, kinds, type spine, bands, carry format and hashes, obligation spine and ledger join, numeric profile, `sym`, `lti`, diagnostic registry), the shared rules ([CANON](registry/CANON.md)), the workspace, CLI, manifest and lock, test levels, simulator, producers, release record, compiler architecture, conformance corpus | regolith core and CLI core verbs: 0.1 |
| quartzite | [../quartzite/](../quartzite/README.md) | `qz` | firmware: tasks with derived priorities, typed sensors and handles, budgets, supervision, storage; builds the image with its own backend and linker, no external compiler | v0: 0.1 |
| cuprite | [../cuprite/](../cuprite/README.md) | `cup` | boards: facets, netlist, rails, power modes, ERC rows, sense chains, the board's plant, the cross-product obligation rows | v0: 0.1 |
| galena | [../galena/](../galena/README.md) | `gln` | FPGA logic: domains as types, crossings, register maps, galena IR, Lattice ECP5 open flow | v0: 0.2 |
| hematite | [../hematite/](../hematite/README.md) | `hem` | mechanics: datum skeletons on STEP bodies, tolerancing, fits, stacks, mates, heat paths, strength checks | v0: 0.2 |
| fluorite | [../fluorite/](../fluorite/README.md) | `flu` | fluids and thermal: demands, flownets, media, operating points, thermal nets | v0: 0.2 |

Products meet only through carries on disk and records over one wire schema: no product crate depends on another, regolith depends on no product, and one crate (`lithos-io`) writes every file. Who owns which fact and which carries may cross which edge is [chapter 2](02_boundaries/README.md) with the edge table CANON K4. The full product table, tiers for every facet and the toolchain plan are in [chapter 1, 1.1 and 1.4](01_overview/README.md).

## Reading order for a planner or implementer

Reading order for a newcomer: the newbie path of [docs/spec/README.md](../README.md). The list below is the planner's view of the same order.

1. This file, then [chapter 1](01_overview/README.md): 1.1 (the family), 1.4 (tiers and the toolchain plan), the first-reading list of 1.5 (words), 1.3 (the tour, the acceptance example of toolchain 0.2).
2. [registry/CANON.md](registry/CANON.md): the binding shared rules K1-K48, K60-K72 and K80 (K49-K59 and K73-K79 reserved), cited everywhere as `CANON Kn` and never restated. [registry/RENUMBER.md](registry/RENUMBER.md) records how codes reached their final numbers.
3. The lithos chapters: [2 Boundaries](02_boundaries/README.md) (ownership, carries, roles, edges), [3 Syntax](03_syntax/README.md) (the shared lexical and declaration grammar), [4 regolith](04_regolith/README.md) (the kernel), [13 Compiler](13_compiler/README.md) (pipeline, IR levels, records protocol, determinism), [10 Tools](10_tools/README.md) (CLI, manifest, lock, release record, exit codes, CI recipe, producers), [11 Testing](11_testing/README.md) (test levels, scenarios, bench flow, conformance corpus, parity suites), and the [implementation plan](14_implementation_plan/README.md) (repository layout, dependency order, work breakdown, critical path, the first vertical slice).
4. The product specifications, for toolchain 0.1 cuprite and quartzite first, then galena, hematite and fluorite for 0.2. Each has its own index, its cut table (v0 / v0.5 / later) and a `cards/` folder of conformance cards.
5. Reference, at the top of `docs/spec/`: `DECISIONS.md` (every decision with its rationale), `GLOSSARY.md` (every keyword and shared word, with retired spellings), `CODES.md` (every diagnostic code with its slug, emitter, stage and owning section).

The acceptance test of the whole specification is the first vertical slice (a BLDC three-phase inverter, toolchain 0.1) in the implementation plan: if an expected line cannot be produced from this specification alone, the specification is defective.

## Directory layout

```
docs/spec/
  README.md              entry point for the whole specification
  DECISIONS.md           decision register (Q, U-D, product decision ids), one line each with rationale
  GLOSSARY.md            keywords, shared words, the hashes, retired spellings (old -> new)
  CODES.md               every diagnostic code: <code> <slug> | emitter | stage/family | section
  lithos/
    00_README.md         this file
    registry/            CANON.md (K1-K48, K60-K72, K80), RENUMBER.md, keywords.tsv, units.tsv
    01_overview/         chapter 1: family, values, tour, tiers, words met early, bringing a project in, starting a new design
    02_boundaries/       chapter 2: ownership, carries and roles, edge table, flows
    03_syntax/           chapter 3: shared lexical and declaration grammar, quantities, intervals, term grammar
    04_regolith/         chapter 4: the kernel
    10_tools/            chapter 10: lithos CLI, magnetite, lithos-sim, feldspar, release record
    11_testing/          chapter 11: test levels, scenarios, bench, conformance, parity
    13_compiler/         chapter 13: compiler architecture
    14_implementation_plan/  repository layout, crate DAG, work breakdown, critical path, vertical slice
  quartzite/             quartzite sections s00-s41 by part (00_front .. 08_appendices), cards/
  galena/                galena chapter 6, one file per section 6.1-6.16, cards/
  cuprite/               cuprite chapter 7, one file per section 7.1-7.22, cards/
  hematite/              hematite specification, cards/
  fluorite/              fluorite specification, cards/
```

Every lithos chapter directory holds one file per section plus a `README.md` index; every file carries Up / Prev / Next links.

## How to cite

- **Shared rules:** `CANON Kn` (K-numbers are permanent; a retired K keeps its number).
- **Sections:** lithos chapter sections by number (`lithos 4.6`, `lithos 10.1`); quartzite by section id (`quartzite s21`, `qz s21.4`); galena `6.n`; cuprite `7.n`; hematite and fluorite by their section numbers. Section ids are stable anchors and never renumbered.
- **Spec items:** labels such as `CU-B5`, `CU-M1`, `H14` are stable anchors defined in the owning specification.
- **Codes:** always `<code> <slug>` (`R26332 fit_unpinned`), never a bare number. Code letters: `R` regolith, `Q` quartzite, `G` galena, `C` cuprite, `H` hematite, `F` fluorite, `T` tests, `M` workspace and CLI, `P` producers; `A` is reserved for calcite. Within one edition a code is stable and means one thing; a number is never reused for another meaning within the 0.x line (CANON K30).
- **Decisions:** `decision Q<n>`, `U-D<n>` and the product decision ids are rows of `DECISIONS.md`; a specification states the decided rule inline and cites the id.
- **Evidence:** `[A]` mined from a repository (`owner/repo@commit (date: subject)`), `[B]` a primary document with a locator, `[C]` a vetted secondary source with its vetting line; a sentence with no tag is a decision of this specification.

## Conventions

ASCII only; `--` for an aside; snake_case in code and identifiers, CamelCase for kind schema names (`SenseChain@1`); worst case is the default evaluation; every printed number rounds toward the refuting side.
