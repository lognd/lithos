# How to read this document

Status: current

Up: [00_front](README.md) | Prev: [Title and evidence markers](00_title_and_evidence_markers.md) | Next: [0. Goal, rules, key ideas](s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md)

**Reading order.** To write something small first, read [First programs](01_first_programs.md): four complete programs with their board, and a quick reference. Then Section 0 (0.1 and 0.2, then 0.3 as the index to the later sections and 0.5 for what each tier contains). A blink three ways, with what each costs the part, is Appendix G.0. Section 1 is a larger complete program, for shape only: everything in it is defined later. Section 2 is needed to read any code. After that the groups can be read in order or by topic through [../README.md](../README.md).

**Bug-class cards.** Every design decision that costs the user a keystroke is paid for by a **bug-class card** with six parts, in this order: **C** (the bug as written in C, Rust or C++, from the cited commit or lightly paraphrased) / **Quartzite, naive** (the same code typed by a C programmer) / **Error** (the diagnostic `<code> <slug>`, the pipeline stage from section 29 that produces it, and the fact that makes it checkable there) / **Quartzite, correct** / **C, correct** (the fix the project shipped, or idiomatic defensive C) / **Why** (keystrokes, things the reader no longer has to know, whether the bug can return after a refactor). If correct Quartzite is longer than correct C, the card says what the extra characters buy; a rule whose card cannot say it is not in the language.

Cards are numbered `B<section>.<n>`; a card number is stable, and a new card is appended at the end of its section. These cards are rationale. The conformance cards in [../cards/CARDS.md](../cards/CARDS.md) are the executable form: one `refuse/` and one `accept/` workspace and an `expect.toml` per code.

**What is language.** A second test governs what goes into the *language* at all (section 2.0): **does it need a new keyword or a new typing rule?** If a feature is expressible as a `const fn` or a library over kernel types, it is std, not language, however important it is. A controller block fails this test and is section 34's library list (`std.control`).

**Citations.** `CANON Kn` is a shared kernel rule ([../../lithos/registry/CANON.md](../../lithos/registry/CANON.md)); a bare section number (`21.3`) is a section of this spec; `cuprite N.M`, `galena N.M` and `regolith` name sections of the sibling specs in `docs/spec/`; `Q<n>` with one to three digits is a decision-register row, and so is `N14-<letter><n>` (`N14-L584`, `N14-Q295`, `N14-M234`): every such id is a row of [DECISIONS.md](../../DECISIONS.md), whose id families table lists the letters, and its anchor is the id in lower case (`DECISIONS.md#n14-l584`); `<letter><five digits> <slug>` is a diagnostic code, never printed without its slug ([CODES.md](../../CODES.md)). To find a section by number, search its heading: `grep -rnE "^#+ 21\.4" docs/spec` from the repository root (the heading level varies, so `^#+`). Tier words are `v0`, `v0.5` and `v1` (0.5).

---
