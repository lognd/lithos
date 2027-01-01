Up: [13. Compiler architecture](README.md) | Prev: [13. Compiler architecture](README.md) | Next: [13.2 The pipeline at a glance](13_2_pipeline_at_a_glance.md)

# 13.1 Scope and status

Status: current

Two kinds of statement appear in this chapter, and each says which it is.

| Kind | Marker | Binds | Example |
|---|---|---|---|
| Normative | stated as a rule, or listed in a "Guarantee" column | every conforming compiler and every edition | a typed IR node always has a representation, dimension, kind, domain, frame and band class; no product code writes a file except through `lithos-io` |
| Implementation guidance | "Guidance" in the text (13.4, 13.10) | the first-party compilers only; another implementation may differ as long as the observable output stays the same | CST nodes in the Rowan style; item-level caches keyed by content hash |

The observable output of a compiler is fixed by the chapters around this one: the diagnostics with their codes, slugs and fix-its ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md), 13.11), the carries it returns ([lithos 4.8](../04_regolith/4_8_carries.md), CANON K8), the ledger rows its claims become ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)), the record stream it prints (13.8) and the view records `lithos view` renders ([lithos 10](../10_tools/README.md)). Any IR shape that reproduces that output exactly is conforming. Two things in this chapter are normative beyond the output: the stage table of 13.2 (which stage owns which check and which code digit), and the galena IR semantic ([galena 6.9](../../galena/6_9_build_report_and_ledger.md)), the one domain IR whose semantic defines behaviour. Everything else is the reference architecture the codes and records were designed around.

## What regolith ships and what a product registers

regolith never ships a front end and never ships a file extension other than the carry format (`.lart`, [lithos 4.1](../04_regolith/4_1_role_and_limits.md)). The shared pipeline is consistent with that rule because it is a set of library crates with no `main`, no extension and no product grammar: `regolith-syntax` (lexer, CST, AST, the K7 semantic hash), `regolith-tir` (name resolution, typed IR, `use` checks), `regolith-obligation` (claim IR, outcomes, grades, the ledger join), over `regolith-num`, `regolith-units`, `regolith-uncertain`, `regolith-structured`, `regolith-carry`, `regolith-hash`, `regolith-records`, `regolith-profile` and `regolith-diag` (the crate table is [lithos 4.10](../04_regolith/4_10_module_inventory.md); the dependency layers are the [implementation plan](../14_implementation_plan/README.md)).

A product binary links them and becomes the front end for its one extension. It registers through `impl FrontEnd` (decision U-D16). The keyword, unit and code tables are data, not code: `registry/keywords.tsv`, the unit fragments and the per-letter code rows of every product are compiled into the owning regolith crate (`regolith-syntax`, `regolith-units`, `regolith-diag`) by that crate's build script, which runs the merge checks below; each `impl FrontEnd` names its product column and supplies its body grammars and checks in code, so no crate needs to see another product's `impl FrontEnd` (decision N14-L216):

| Registered item | Where it lives | Checked by |
|---|---|---|
| product letter and file extension | `impl FrontEnd` | a second product with the same letter or extension is a build failure |
| keyword table with word classes (R item heads, C clause words) and body grammars | the product's rows of `registry/keywords.tsv` (data); the body grammars in `impl FrontEnd` | a product keyword that collides with one of the 14 G words or the five expression words, or with another product's item head, is a build failure of the `regolith-syntax` table merge; a shared keyword is a kernel keyword by definition |
| kind and unit rows | a `units.toml` fragment under the product crate's `data/` | merged into the one `regolith::units` table (CANON K22); products add rows, never rules |
| check-kind rows (`CheckKind`: `max_posture`, `hard_limit`) | the product's registry data | read by the claim IR (13.7) |
| relation restrictions | the product's K34 restriction table | read by `regolith-obligation` |
| diagnostic registry rows | one TOML file per product letter | merged by `regolith-diag`; a duplicate code or slug is a build failure; a code whose tier is at or below the toolchain's and whose product ships in this toolchain fails CI gate 4 ([lithos 11.15](../11_testing/11_15_ci_gates.md)) without a conformance case, so a 0.1 build does not wait on cases of later tiers (decision U-D26 as narrowed by N14-L204) |
| producer and checker signatures | the product's producer table | read by `lithos derive` and the kernel checkers |

Rule: no product crate depends on another product crate, regolith crates never depend on a product crate or on `lithos-io`, and products meet only through carries on disk and records over `lithos-protocol` (decision U-D3).
