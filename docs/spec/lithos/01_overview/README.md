# 1. Overview

Status: current

Up: [lithos specification](../00_README.md) | Next: [1.1 The family](1_1_family.md)

lithos is a family of typed engineering languages that share one kernel, regolith (a shared base library, not an operating-system kernel). Each language covers one discipline: firmware (quartzite), FPGA logic (galena), boards (cuprite), mechanics (hematite), fluids and thermal (fluorite). The `lithos` command joins their results. A design fact is written once, by the product that owns it, and crosses to other products as a typed, hashed carry (one file that moves one design fact from its owner to a reader; not a processor carry flag). Every claim about it ends `proved`, `refuted(<witness>)` or `unproved: <what>` with a grade in one workspace ledger (the table `lithos check` writes of every claim with its outcome and grade), and a release refuses every row that is refuted, unproved without a counted waiver, or graded below what its claim and the policy admit. This chapter shows the family, the values it holds, one project traced end to end, the tiers of every product, the words a reader meets first, and how an existing project moves in.

| Section | File | Contents |
|---|---|---|
| 1.1 | [1_1_family.md](1_1_family.md) | the family in one picture: products, binaries, code letters, what each is for, what is not in the family |
| 1.2 | [1_2_design_values.md](1_2_design_values.md) | the nine design values and what each means for a build; the premises a firmware proof rests on |
| 1.3 | [1_3_tour.md](1_3_tour.md) | a battery sensor board traced through galena, cuprite, quartzite, hematite, fluorite and the join, in final syntax, with expected reports and edits |
| 1.4 | [1_4_tiers.md](1_4_tiers.md) | tier words and version kinds; the toolchain plan (0.1, 0.2, 0.3, later); the v0 / v0.5 / later table for all six facets and the tools |
| 1.5 | [1_5_words_met_early.md](1_5_words_met_early.md) | the seed of the glossary: words met early, words with several senses, hardware words, programming words, with final spellings and retired ones |
| 1.6 | [1_6_bringing_a_project_in.md](1_6_bringing_a_project_in.md) | moving an existing product in: board, FPGA blocks, CI, firmware; costs and what stays outside |
| 1.7 | [1_7_starting_a_new_design.md](1_7_starting_a_new_design.md) | what exists today (no released toolchain); starting a design from nothing: the first three projects as whole workspaces, placeholders, what to write first, what lithos does not hold |

Reading order: the newbie path of the [specification README](../../README.md) is the one order, and this chapter follows it: 1.1, then the first-reading list at the head of 1.5, then 1.2 (the left column and the first sentence of each row), then 1.4, then the syntax basics (3.2 and 3.4), then the tour (1.3), then 1.7. The tour needs those two sections of [chapter 3](../03_syntax/README.md) first; a reader of one discipline may read only that product's step and the table at the end of 1.3.

Up: [lithos specification](../00_README.md) | Next: [1.1 The family](1_1_family.md)
