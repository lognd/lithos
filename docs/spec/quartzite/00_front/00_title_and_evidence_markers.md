# Quartzite specification

Status: current

Up: [00_front](README.md) | Next: [How to read this document](how_to_read_this_document.md)

Quartzite is the firmware language of the lithos stack: a program over a typed board import, compiled by `qz` from `.qz` sources to a checked binary, a simulation image and a build report. This tree is its normative specification for spec edition `0.1` (the `edition` of `lithos.toml`; the toolchain, product-tier and carry-format version lines are defined in the lithos release chapter). Every rule, grammar production, diagnostic and card is printed here in full; nothing is carried by reference to a document outside `handoff/`. Shared kernel rules are cited `CANON Kn` and live in [../../lithos/registry/CANON.md](../../lithos/registry/CANON.md); a rule cited that way binds this spec and is never restated here.

Licence: the specification text and the cards are CC BY 4.0; all software, including the conformance fixtures, is MIT; the simavr-derived AVR test harness is a separate GPL artifact that never links into MIT code (decision Q815).

## Where things are

- Section 0 (this group) gives the goal, the 21 rules, the key ideas and the implementation tiers. Every later section is an instance of a rule or key idea listed there.
- Sections 1 to 41 are the language, grouped by topic; [../README.md](../README.md) is the section index.
- Appendix A is the spelling cheat sheet; Appendix B lists the cards without mined or incident evidence; Appendix C lists the external references; Appendix D checks the bug-class coverage against the incident corpus (D.2 adds the mined classes N1-N19); Appendix E collects the assumptions and the facts held at evidence grade [R]; Appendix F records the design decisions and the alternatives weighed. All six are in [../08_appendices/](../08_appendices/).
- Conformance cards: [../cards/CARDS.md](../cards/CARDS.md) prints the bug-class cards (Part A) and the three-line cards it lists (Part B); a code marked `row` in section 32 has its case built from its table row and is not printed there. The bug-class cards inside the sections (`B<section>.<n>`) are rationale; the conformance cards are the executable test of each code.
- Decision ids `Q<n>` with one to three digits (`Q135`, `Q815`) name rows of the decision register `handoff/DECISIONS.md` ([../../DECISIONS.md](../../DECISIONS.md)). A diagnostic code is a letter plus five digits and is always written with its slug, `R25001 narrowing_without_mode`; the code table is section 32 and the workspace-wide list is [../../CODES.md](../../CODES.md).

## Evidence markers

Every factual claim that a rule rests on carries one of four evidence grades:

| Grade | Meaning | How it is written in this tree |
| --- | --- | --- |
| [A] | mined from a public repository at a named commit | `repo@sha` (for example `PX4@7902349f7`, `zephyrproject-rtos/zephyr@538816fe`), optionally with a date and a one-line summary; `*(verified)*` after a SHA means it was resolved against a mirror of its repository and its full message read (`*(verified, message and diff read)*` adds the diff); `[title]` means the SHA resolves and only its subject line supports the match; `[partial]` means the citation resolves but does not show the card's mechanism; an unmarked `repo@sha` was taken from the mining pass and resolves to the repository named |
| [B] | a primary document, datasheet, reference manual or standard, with a locator | `*(checked: <document>)*`, or `[B] <document> <locator>` |
| [C] | a vetted secondary source, with its vetting line | `[fetched]` (read at the page or abstract), or `[C] <document> (<vetting line>)` |
| [R] | recall | `[R]` or `[R: <what>]`; an [R] value appears only as an example value in a worked program or a fixture number, never as the basis of a design conclusion; Appendix E lists every [R] fact and the check that would raise it |

Incident references `[I-nn]` are rows of Appendix D, from postmortems, advisories and standards rationale. A card with neither a commit nor an incident says so in its header, as a mechanism card or *(no mined evidence)*, and Appendix B lists it. External references (Appendix C) were checked against abstracts, document pages or the primary post, not full text.

Values marked *example* or *profile* in a worked program are illustrative numbers that a real board's profiles must state; the rule that consumes them is normative, the number is not.
