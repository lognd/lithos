# 10. Tools

Status: current

Up: [lithos specification](../00_README.md) | Prev: [chapter 4 regolith](../04_regolith/README.md) | Next: [10.1 The lithos CLI](10_1_lithos_cli.md)

**In one paragraph.** The products that are not languages: the `lithos` CLI (the workspace join, the lock and evidence verbs, and, through the `lithos-io` crate, the one writer of every derived file), magnetite (the manifest, packages, keys and hash pinning, a crate inside the CLI), the simulator `lithos-sim`, the `feldspar-*` producer packs, and the reservations for graphite and calcite. None is linked by a language; each reads and writes carries ([lithos 2](../02_boundaries/README.md)) and owns nothing a compiler could decide. Language semantics stay in regolith ([lithos 4](../04_regolith/README.md)); the tools are front ends, producers and checkers around it. Product boundaries (who owns, imports, exports, must never) are [chapter 2](../02_boundaries/README.md); this chapter specifies behaviour: every command with its synopsis, inputs, outputs, exit classes, codes, determinism and tier, and every file format with its schema and a worked example.

**CANON wins.** The binding shared rules are [CANON](../registry/CANON.md), cited `CANON Kn`; this chapter applies K1 (subject and carry ids), K8 (the `Ledger@1` row and the hash rule), K10, K17, K20 (engine hash), K21 (store and lock file), K32 (proof staleness), K33 (re-derivation in every `check` and the gate edge), K35 (`hil_debt`) and K36 (the cycle graph) and restates none of them. Codes are always `<code> <slug>`.

New to the command line? Read [First errors](10_1_lithos_cli.md#first-errors) and the sample under [Workspace check](10_1_lithos_cli.md#workspace-check-join-and-ledger). A CI owner reads [Continuous integration](10_1_lithos_cli.md#continuous-integration); someone taking over a workspace reads [Inheriting and handing over a project](10_1_lithos_cli.md#inheriting-and-handing-over-a-project).

| Section | File | What it holds |
|---|---|---|
| 10.1 | [The `lithos` CLI](10_1_lithos_cli.md) | command conventions, verb index by tier, the command reference (one record per verb), exit classes and the JSON stream, the records protocol, First errors, the per-compiler surface, Workspace check and the ledger, the release record (schema, request, rules, example), `lithos.lock` (schema, writers, write protocol, ledger-index rule, origins, merges), the CI recipe, inheriting a project, the `.view` format, `why` / `vary` / `diff --with`, identification, the blob and ledger stores (layout, index-entry schema, append protocol), file extensions, the M and P code table with exit classes |
| 10.2 | [magnetite](10_2_magnetite.md) | the `lithos.toml` schema (every table and key) with a worked example, the `[package]` schema and package hash, keys and a leaked key, the toolchain pin and distribution, engines, store backends, data packages |
| 10.3 | [lithos-sim](10_3_lithos_sim.md) | what the simulator executes, backends with tiers, determinism, galena execution, consumes and emits, the cosim wire protocol, licensing and GPL isolation |
| 10.4 | [Worst-case and RSS engine](10_4_worst_case_and_rss_engine.md) | the kernel interval engine; inline symbolic work versus `feldspar-sym` |
| 10.5 | [feldspar](10_5_feldspar.md) | the packs with tiers and `max_posture`, the producer protocol (invocation, request schema, response, determinism, example), refusals, optional packages, compiler caches, graphite |
| 10.6 | [calcite](10_6_calcite.md) | the reservation (letter `A`, `.cal`) |
| 10.7 | [Decisions applied](10_7_decisions_applied.md) | the decision-register ids this chapter applies |

**Tiers at a glance** ([lithos 1.4](../01_overview/1_4_tiers.md) for the toolchain plan):

| Tier | Toolchain | Tools |
|---|---|---|
| core (v0) | 0.1 | `lithos` core verbs plus `test --level sim` and `identify`; magnetite (path packages); `lithos-sim` `host`; `feldspar-stats`, `feldspar-net` |
| v0 | 0.2 | `lithos-sim` `verilator` and the cosim master; `feldspar-cad`, `feldspar-mech`, `feldspar-fea`, `feldspar-media`, `feldspar-trace` |
| evidence (v0.5) | 0.2 | the remaining `test` levels and flags, `cosim`, `coverage`, `bench`, `impact`, `adapter pin`, `view inspect`, `gc`, `reproduce`; the adapter runner; `lithos-sim` `renode` |
| v0.5 | 0.3 | `lithos-sim` `galena` IR and `rig` backends; `feldspar-lti`, `feldspar-linalg`, `feldspar-tol`, `feldspar-alloc` |
| analysis (later) | 0.3 | `vary`, `diff --with`, `build` |
| later | -- | `feldspar-sym`, `feldspar-cfd`, remote stores, package registry with transport |
