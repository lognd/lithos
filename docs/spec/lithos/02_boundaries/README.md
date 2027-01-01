Up: [lithos specification](../00_README.md) | Prev: [1. Overview](../01_overview/README.md) | Next: [2.1 The model in one page](2_1_model_in_one_page.md)

# 2. Boundaries: who owns what, and how products talk

Status: current

**In one paragraph.** Every fact in the lithos family has exactly one owner: the kernel (regolith) if two implementations could disagree on it inside a proof, otherwise the product whose source a human edits to change it. A fact crosses a product line only as a **carry**: one typed, hashed item of a registered kind, with a role (`value`, `intent` or `proof`), imported by `use` (or one of the two pinned read forms of 2.1, which are a `use` in every respect), checked at the `use` site by the same type rules as inside a file, and moved along a fixed set of one-way edges. Anything that must see two products at once runs in the `lithos check` workspace step, never inside a compiler. Syntax is chapter 3 ([3. Syntax](../03_syntax/README.md)); the kernel machinery (carry file, hashes, ledger join) is chapter 4 ([4. Regolith](../04_regolith/README.md)); this chapter owns the boundary rules and presents the ownership and carry registry.

**CANON wins.** The binding shared registry is [CANON](../registry/CANON.md) (rows K1-K72 and K80, cited `CANON Kn`; the K-MAP at its end maps every decision-proposed row number to its permanent K row). This chapter is a readable presentation of it: the ownership table (2.2), the carry kinds (2.4.4), the edge rules and every cross-product flow (2.4.7, 2.6). It restates no hash rule, id grammar or code row; it cites the K id. Where a sentence of this chapter and a CANON row disagree, the CANON row is the rule and the sentence is a defect. Diagnostic codes are the v22 numbering ([RENUMBER](../registry/RENUMBER.md)) and are always written `<code> <slug>`.

New to lithos boundaries? Read 2.1 first; 2.2 and 2.4 are reference.

| Section | File | What it holds |
|---|---|---|
| 2.1 | [The model in one page](2_1_model_in_one_page.md) | three homes, one carry with three roles, one-way edges, the join, inline vs producer, the product-pair summary |
| 2.2 | [Ownership table](2_2_ownership_table.md) | one row per fact, grouped by owner (eight groups: regolith, the lithos CLI and magnetite, the five products, producers), with the CANON row for each |
| 2.3 | [Product sheets](2_3_product_sheets.md) | owns / imports / exports / must never, per product and tool |
| 2.4 | [Interface catalogue](2_4_interface_catalogue.md) | naming and ids, the carry file per role, the posture lattice and resolution set, the carry kind registry, obligations across a boundary, the checks at a `use`, the edge table |
| 2.5 | [Deciding where a new feature goes](2_5_deciding_where_a_feature_goes.md) | six questions and two worked examples |
| 2.6 | [Cross-product flows](2_6_cross_product_flows.md) | nine end-to-end flows, each as a step table (producer, consumer, carry or obligation, CANON row, hash rule) |
| 2.7 | [Forbidden patterns](2_7_forbidden_patterns.md) | the refusal list, by area |
| 2.8 | [Decisions applied](2_8_decisions_applied.md) | the decision-register ids this chapter applies, one line each |

Products named in this chapter: regolith (kernel library), lithos (the CLI and the family name), magnetite (packages and workspace), quartzite (firmware, [spec](../../quartzite/README.md)), galena (HDL / FPGA, [spec](../../galena/README.md)), cuprite (electrical / board, [spec](../../cuprite/README.md)), hematite (mechanical, [spec](../../hematite/README.md)), fluorite (fluids and thermal, [spec](../../fluorite/README.md)), feldspar (out-of-process producer packs), lithos-sim (the simulator). calcite (civil) has its letter `A` and extension `.cal` reserved and nothing else.
