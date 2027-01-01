Up: [lithos](../00_README.md) | Prev: [11. Testing](../11_testing/README.md) | Next: [13.1 Scope and status](13_1_scope_and_status.md)

# 13. Compiler architecture

Status: current

**In one paragraph.** Every lithos compiler runs the same spine. regolith ships it as libraries: the one lexer, a lossless concrete syntax tree (CST), an abstract syntax tree (AST), a typed IR (intermediate representation: the program held in memory between parsing and output) carrying the type spine (representation, dimension, kind, domain, frame, band class, plus shape), and a claim IR in which every `require`, export, proof and registered diagnostic is an obligation the affine engine evaluates. Stages 0 to 2 are this shared front end; stages 3 to 9 belong to each product. Each product binary (`qz`, `gln`, `cup`, `hem`, `flu`) registers its keywords and body grammars, builds its own domain IRs off the typed IR, and returns a stream of records to `lithos`. Products meet only through carries, checked on the way in and returned on the way out; one crate, `lithos-io`, writes every file. A check lives at the earliest stage where its information exists, and its code carries that stage digit (CANON K30). This chapter fixes the stage boundaries, what each one guarantees, which crate owns it, which IR goes in and comes out, where each code family comes from, the compiler-to-CLI record protocol, determinism and caching, and the diagnostic format. A BLDC three-phase inverter is followed through all six facets, seam by seam, in 13.9.

**CANON wins.** The binding shared rules are [CANON](../registry/CANON.md), cited `CANON Kn` and never restated. Where a sentence of this chapter and a CANON row disagree, the CANON row is the rule. Codes are the v22 numbering ([RENUMBER](../registry/RENUMBER.md)), always written `<code> <slug>`.

New to compilers? This chapter is for implementers. Read 13.2 for the stage table and 13.9 for the worked example; the rest is reference.

| Section | File | What it holds |
|---|---|---|
| 13.1 | [Scope and status](13_1_scope_and_status.md) | normative versus guidance; what regolith ships and what a product registers |
| 13.2 | [The pipeline at a glance](13_2_pipeline_at_a_glance.md) | the stage table (stage, owner crate, input IR, output IR, carries, codes); the per-product fit; forward-only; exceptions to digit = raising stage |
| 13.3 | [Stage 0: the fact base](13_3_stage_0_fact_base.md) | carry acceptance, numeric profile, records, integrity and freshness |
| 13.4 | [Stage 1: lossless CST and AST](13_4_stage_1_cst_and_ast.md) | the lossless tree, error tolerance, lowering, directives, retired spellings, the semantic hash |
| 13.5 | [Stage 2: the typed IR and the type spine](13_5_stage_2_typed_ir.md) | spine axes, resolving a `use`, noise symbols |
| 13.6 | [Domain IRs](13_6_domain_irs.md) | each product's stage 3 to 9 structures and the interface every domain IR keeps |
| 13.7 | [The claim IR and the obligation graph](13_7_claim_ir.md) | claim records, posture evaluation, posture checks, outcomes and grades |
| 13.8 | [Carries at the seams and the record protocol](13_8_carries_at_the_seams.md) | every seam's direction and owner; the NDJSON record protocol; the one writer |
| 13.9 | [Worked example: a BLDC inverter through six facets](13_9_worked_example_bldc_six_facets.md) | cuprite, galena, quartzite, hematite enclosure, fluorite thermal path and the join, with every carry and obligation exchanged at each seam |
| 13.10 | [Determinism, incremental work and caching](13_10_determinism_and_caching.md) | the eight inputs, bit reproducibility, cache keys, the stale set |
| 13.11 | [Diagnostics: format and where codes come from](13_11_diagnostics.md) | code shapes by stage, the text and JSON format, fix-its, the shared stage 1 and 2 codes, the editor surface |
| 13.12 | [Decisions applied](13_12_decisions_applied.md) | the decision-register ids this chapter applies, one line each |

Products named in this chapter: regolith (kernel crates), lithos (the CLI, crate `lithos-cli`), quartzite (`qz`, [spec](../../quartzite/README.md)), galena (`gln`, [spec](../../galena/README.md)), cuprite (`cup`, [spec](../../cuprite/README.md)), hematite (`hem`, [spec](../../hematite/HEMATITE_SPEC.md)), fluorite (`flu`, [spec](../../fluorite/FLUORITE_SPEC.md)), feldspar (out-of-process producer packs), lithos-sim (the simulator).
