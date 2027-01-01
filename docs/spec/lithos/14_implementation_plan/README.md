# 14. Implementation plan

Status: current

Up: [lithos](../00_README.md) | Prev: [13 Compiler](../13_compiler/README.md) | Next: [14.1 Repository and crates](14_1_repo_and_crates.md)

This chapter turns the specification into a build plan: one monorepo, one Cargo workspace, a layered crate DAG, a work breakdown in which every crate and every spec section family has one owning task, the interface contracts those tasks freeze against, the first vertical slice that is the acceptance test of the whole handoff, the release and versioning plan, licences, the implementation risk register, and a reading order per implementer role.

The chapter is normative for repository shape, crate names and their dependency rules, task ownership, interface names and invariants, done-criteria, release scope and licences. It defines no language semantics: the semantics are the lithos chapters 2, 3, 4, 10, 11, 13, the shared rules [CANON](../registry/CANON.md) and the five product specifications. Where this chapter and a semantic chapter disagree on meaning, the semantic chapter and CANON win; where they disagree on a crate name, a file path or a task boundary, this chapter wins.

## Sections

| Section | File | What it fixes |
|---|---|---|
| 14.1 | [Repository and crates](14_1_repo_and_crates.md) | monorepo layout, every crate with its responsibility, product-internal crates, feldspar packs and producer ids, std packages, the conformance tree |
| 14.2 | [Dependency DAG and layers](14_2_dependency_dag_and_layers.md) | the machine-read crate graph and its derived build-order layers, the dependency rules (no product links a product), the run-time process graph, how the rules are enforced |
| 14.3 | [Work breakdown](14_3_work_breakdown.md) | tasks T01-T45: owner crate, inputs and outputs, interface contract, spec sections to read, done-criteria as conformance cases, tier; the coverage matrix (every crate, every spec section family, every K-rule has an owning task); critical path |
| 14.4 | [Interface contracts](14_4_interface_contracts.md) | the IC blocks: purpose, Rust signature shape, invariants, rules implemented, fixtures, owning task; the shape-freeze procedure |
| 14.5 | [First vertical slice](14_5_first_vertical_slice.md) | the BLDC inverter workspace `examples/bldc_esc/`, its sources, and the eight expected outputs that define toolchain 0.1 |
| 14.6 | [Release plan and versioning](14_6_release_plan_and_versioning.md) | the version kinds, the scope-cut toolchain plan 0.1 / 0.2 / 0.3 / later (all 0.x), release exit criteria, code policy, compatibility promises |
| 14.7 | [Licensing and documentation](14_7_licensing_and_docs.md) | licence per artifact, the final `LICENSE` and `LICENSE-DOCS` texts, GPL isolation mechanics, the documentation set and its lint rules, frob and grimble |
| 14.8 | [Implementation risks and mitigations](14_8_implementation_risks_and_mitigations.md) | the risk register as implementation risks with owner task, trigger and mitigation |
| 14.9 | [How to use this handoff](14_9_how_to_use_this_handoff.md) | reading order per implementer role (kernel, quartzite compiler, galena, cuprite, hematite, fluorite, CLI and tools, test harness), the working rules for a team or a solo implementer |

## The plan in one page

- **Shape.** One repository `lithos/`, one root Cargo workspace (Rust, edition 2024, MSRV pinned), every shipped crate MIT. Kernel crates `regolith-<module>`; workspace crates `lithos-protocol`, `lithos-io`, `magnetite`, `lithos-cli`; product binaries `qz`, `gln`, `cup`, `hem`, `flu` with product-internal crates `<product>-<module>`; the simulator `lithos-sim`; producer packs `feldspar-<pack>`. The GPL simavr adapter is a separate workspace under `test-only/`, never linked, never published (14.1, 14.7).
- **Layers.** Derived from one machine-read crate graph: L0 (no workspace dependency) up to L8 (the products and the CLI). A crate depends only on lower layers; no product crate depends on another product's crates; products meet only through carries on disk and records over `lithos-protocol`; one crate (`lithos-io`) writes every file (14.2).
- **Work.** Forty-five tasks. T01-T30 are the thirty parallel tasks of the umbrella plan, T31-T45 own the crates and artifacts the thirty did not name (kernel support crates, hematite and fluorite producers, std packages, galena and cuprite back ends, CI, the architecture graph). A task that consumes an interface starts against a frozen shape: a stub crate with the `pub` signatures and `todo!()` bodies (14.3, 14.4).
- **Done means conformance.** Every registered diagnostic code has a conformance case (`conformance/<product>/<code>_<slug>/`); a task is done at its unit exit (a refuse and an accept test per code it owns, 14.3.1), with its parity suite green and its share of the vertical slice printing the expected lines; the cases pass through the runner at the integration exit, owned by the CLI task and gate 4 (14.3, decision N14-L214).
- **Acceptance test.** Toolchain 0.1 is the BLDC inverter slice: cuprite board `esc_a` plus quartzite program `esc`, eight expected outputs on two hosts. If an expected line cannot be produced from the handoff alone, the handoff is defective (14.5).
- **Releases.** Everything is 0.x: 0.1 (kernel core, `lithos` core verbs, `cup` v0, `qz` v0, `lithos-sim` host backend, `feldspar-stats`, `feldspar-net`, the slice), 0.2 (`gln`, `hem`, `flu` v0, evidence verbs, the tour), 0.3 (the first v0.5 items), later (v1 items). Each release cuts scope; none leaves a hole (14.6).

## Decisions made in this chapter

The chapter applies the umbrella decisions U-D3, U-D5 to U-D7, U-D17, U-D26 to U-D42, U-D49 to U-D55, U-D60 and U-D74 (rows of [DECISIONS.md](../../DECISIONS.md)) and records these implementation decisions (ids `IP-n`, also rows of DECISIONS.md):

| Id | Decision | Rationale |
|---|---|---|
| IP-1 | A product is one binary crate (`qz`, `gln`, `cup`, `hem`, `flu`) plus optional product-internal library crates named `<product>-<module>` (`hematite-tol`, `fluorite-thermal`, `quartzite-mid`); the no-product-links-product rule applies to the whole group | the hematite and fluorite specifications already split their compilers this way; separate crates are the unit of parallel work and of incremental Rust builds |
| IP-2 | Producer packs are crates `feldspar-<pack>`, one binary each; a producer is addressed by its producer id `feldspar.<pack>.<function>` (`feldspar.cad.step`, `feldspar.network.op_point`; cuprite's SPICE `trace` keeps `sim.transient`); the table in 14.1 maps every producer id named in the specifications to its pack and tier | the specifications name producers by dotted id and packs by crate; one table removes the two-name ambiguity |
| IP-3 | T01-T30 keep the umbrella ids and scopes; T31-T45 are added so that every crate, every spec section family and every K-rule has exactly one owning task | the thirty tasks left eleven crates and the hematite and fluorite producers without an owner |
| IP-4 | Conformance directory per product letter: `conformance/{quartzite,galena,cuprite,hematite,fluorite}/` for product codes and `conformance/lithos/` for every `R`, `T`, `M` and `P` code (kernel, tests, workspace, producers); parity corpora under `conformance/parity/`, the numeric-profile corpus under `conformance/profile/`, the hash test vectors under `conformance/lithos/hash/`, the vertical slice under `conformance/lithos/slice_bldc/` | the case format fixes `lithos` as the kernel product name; one name per directory |
| IP-5 | Product crates may read packages through `magnetite`'s read-only resolver (`magnetite::resolve`); no product crate writes a package, a lock or a manifest | hematite tables packages and fluorite media packages are read at stage 0; the resolver is the only place package hashes are checked |
| IP-6 | The vertical slice uses the cuprite 7.19 board `esc_a` with three edits: `compose rotor = hematite:arm.rotor.dynamics#fit=0` resolves to a fixture carry committed with `lithos adopt` (hematite ships in 0.2); the `compose load` line is removed (no pump in 0.1); the `supply_event` line of port `vin` is removed (supply events are exercised by the 0.2 tour) | toolchain 0.1 has no `hem` or `flu`; an adopted fixture exercises `adopt`; with these edits every expected line of the slice has one cause |
| IP-7 | Slice 1 drops the `requires: ladder [..] envelope { .. }` line of the quartzite program so the release verdict is decided by the ledger rows alone (`refused(C53905 thermal_intent_unproved)`); the ladder envelope is exercised in 0.2 | one refusal cause per expected output keeps every expected line unambiguous |
| IP-8 | The release record is written under `--readonly` (it is an archive file under `derived/ledger/`, gitignored, never a committed carry); `M00115 carry_would_change` covers committed carries and, under `check --release --readonly`, an absent unlocked result carry (reason `absent`) | the CI recipe runs `check --release --readonly` and archives the record |
| IP-9 | `regolith-lsp` (v0.5, toolchain 0.3) is a kernel crate at layer L5; each product binary embeds it as `<prod> lsp` | the LSP needs `tir` and `obligation`, both below L5 |
| IP-10 | The interface-contract blocks of 14.4 are the API freeze: names, field sets and invariants are binding; exact Rust types (borrowing, generics, error enums) are the owning task's choice and change through a documented IC bump | a frozen shape lets dependent tasks start; types settle with the first implementation |
| IP-11 | `magnetite` depends on `regolith-hash` and `regolith-diag` only and returns lock entries as data; the caller writes them through `lithos-io` | products link the read-only resolver (IP-5) and must not pull the writer in through it |
| IP-12 | Every source file carries an SPDX header (`MIT`; `GPL-3.0-or-later` in `test-only/`); gate 1 checks it and the release scan refuses any `GPL` identifier in an archive | makes the licence of every file machine-checkable, which the GPL isolation rule relies on |
