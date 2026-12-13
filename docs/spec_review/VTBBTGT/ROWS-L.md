# Ticket ~VTBBTGT, package P-L: lithos side of the r4 audits
Status: current

Up: [docs index](../../README.md); merge record [ROWS-I.md](ROWS-I.md). Inputs: r4 audits `newbie.md`, `pessimist.md`, `compact.md`
(session scratchpad, 2026-12-13). Scope: `docs/spec/lithos/**` (not `registry/`, `grammar.ebnf.md`,
`keywords.md`), `docs/spec/README.md`, `docs/README.md`, `README.md`. Each finding was checked
against the cited text before the edit. No gate script from `_work/` ran. Nothing was built or
measured.

Row ids are proposed: N14-L400..L404 are the next free numbers in DECISIONS.md at the time of
writing; the integrator renumbers on a collision and respells the five ids cited in the edited
text (lithos 3.2, 4.3, 4.7, 4.11).

## 1. Proposed decision rows

| Id | Decision | Why | Applied in |
|---|---|---|---|
| N14-L400 | **Dispatcher decision, Logan may reverse.** `^` stays bitwise xor on bit types. A power is the call `pow(x, e)`: `pow(x, n)` (integer literal), `pow(x, p/q)` (exact rational constant), `pow(x, g)` (band, run-time or pi-carrying exponent). Typing, domains, tiers and `root(x, n)` are unchanged. `a^b` in a formula of the spec is mathematical notation; `^` in a unit bracket is the unit exponent. Amends N14-L386 (its respelling of `pow(x, y)` as `x^(p/q)` is undone). | compact 3.1: the PEG has `^` only in `bitwise`; `x^(1/2)` parsed as xor, the Walker form was `R10201 syntax_unexpected`; zero source uses of value `^` in fences or corpus (audit count, not rerun) | lithos 3.2 Operators, 4.3, 4.7, 4.12 |
| N14-L401 | Ladder exhaustion is one rule for every elementary member and for the comparison across pi powers: no pair, never a wider one, never exit class 5. A claim is `unproved: enclosure_limit`; a position that needs the value is `R25414 operand_outside_domain` (outside the inline domain). The power fallback above `exact_pow_bits` is built from correctly rounded pairs only (`ln` pair, exact product by `p/q`, `exp` pairs of the two ends), so its bytes are pinned. Amends N14-L387 ("the six earlier members keep exit class 5"). | pessimist P9: `exp(2^-3000)`, `cos(2^-1500)`, `sin(2^-3000)`, `ln(1 + 2^-3000)` and a rational agreeing with `pi` past about 620 digits are legal and exhaust 2048 bits; P10: "320 working bits" of unpinned routines is not unique | lithos 4.7 (Elementary enclosures, Power value tiers, Ladder exhaustion, Comparing exact values across pi powers), 4.11 (`R25414` row, `enclosure_limit` row) |
| N14-L402 | Erratum, applies N14-Q221 and N14-L399 to text that still described a C back end: no user build emits C, runs a C compiler or reads or writes a link script; archives and reviews hold `LIR@1` text, the annotation record and `.map`; the Q75 "traceability stops at the emitted C" half is replaced by the DWARF line table of quartzite s29. Licence text: generated-output lists drop "emitted C" and "link script"; "never linked by `qz`" becomes "never supplied by lithos" (a 41.10a object may carry a C library, CMSIS-DSP or a vendor library; its terms are the user's); item 4a takes the 27.4 wording; the `cc` pin has two readers (41.10a header check, test-oracle backend). | newbie H1, H3; pessimist P11 | spec README; lithos 1.2, 1.4, 1.5 (CMSIS row), 4.12, 10.2 (example manifest), 10.7, 11.7, 11.9, 11.12, 13.2, 13.6, 14.2, 14.5, 14.7.1 (table, items 3, 4a, 5) |
| N14-L403 | Erratum, applies N14-Q217 to the overview: quartzite `extern "C"` (41.10a) is v0, not v0.5 and not a toolchain 0.3 item. | newbie H2 | spec README (tier paragraph); lithos 1.4 (0.3 row, quartzite v0 and v1 cells), 1.5 (`kernel` row), 1.6 (table row "in, as checked design source", "What does not move") |
| N14-L404 | Erratum, entry pages: retired spellings leave the newbie path (`temp_assumed` -> `require part_temp`, `ambient { temp: }` -> `boundary { temp_amb: }`, applying N14-C115, N14-C117, N14-L346); `C53110 board_declaration_missing` lists four required lines (`layout` added, N14-C133); 1.7 Project 1 results copy cuprite 7.19 First board (`r1` is `unproved: missing_fact`, no `C53602`); `R25303` template names the plain scale unit, not `ddegC` (N14-L365, N14-L371); repository-state text says which crates hold code. | newbie H4, H5, M3, M4, M5, L2, L3, L6, L7 | README.md; docs/README.md; spec README; lithos 00_README, 1.3, 1.5, 1.7, 4.11, 10.1 First errors, 14.5.3 |

## 2. Edits by finding

| Finding | Verified | Edit |
|---|---|---|
| newbie H1 | yes, and five more sites the audit did not list (1.2:9, 11.7:46 to 49, 11.9 Q75, 13.2:29, 13.6:9, 10.7 Q679) | as N14-L402. 10.2 example keeps the `cc` line with `flags = []` and a comment that it is optional |
| newbie H2 | yes | as N14-L403 |
| newbie H3 | yes (1.5 said "never imported or linked"; 41.10a links `libarm_cortexM4lf_math.a`) | 1.5 CMSIS row; 14.7.1 items 3 and 4a |
| newbie H4 | yes | 1.5: the `temp_assumed` row is now the cuprite `part_temp` row; eleven other rows respelled; 1.3 three sites; 10.1 First errors |
| newbie H5 | yes | 4.11 `R25303` template |
| newbie M3, M4 | yes; `conformance/cuprite/_fixtures/pkgs/lib.generic/facets.cupp` exists, no `lithos.toml` | 1.7 |
| newbie M5, L6 | yes; line counts of `crates/` taken with `wc` (regolith about 25.9k lines, lithos-conformance 1.9k, lithos-protocol 0.2k; product crates under 30) | README.md state, layout, prerequisites, licence line; spec README; lithos 00_README; 1.7 |
| newbie L2 | yes (quartzite s29 Stage 9 by tier) | 1.4 |
| newbie L3 | yes: fluorite 8.0 prints the same row 1.7 quotes | sentence deleted |
| newbie L7 | yes; the ids are cited ("slice edit 4"), so the lines were reordered and no id changed | 14.5.3 |
| pessimist P9, P10 | yes | as N14-L401 |
| pessimist P11 | yes for the lithos lines (14.7:17, 25, 27, 28) | as N14-L402 |
| compact 3.1 | PEG lines 121, 130 read; the probe was not rerun | as N14-L400 |

## 3. Not done, routed

| Item | Where | Why not here |
|---|---|---|
| DECISIONS.md: rows above; "amended by" marks on N14-L386, N14-L387, Q397, Q45, 33.58, N14-Q14, N14-Q26, Q75, Q423 | DECISIONS.md | out of scope (registry owner) |
| CODES.md: `R25303` and `R25414` text; `Q84421`, `Q84422` tier v0; `enclosure_limit` | CODES.md | out of scope |
| GLOSSARY.md: `cross compiler`, `toolchain`, `ambient`, `temp_assumed`, `bounds.heat`, `cool`, `theta_jp`, `ref .pad`, `t_pad` rows | GLOSSARY.md | out of scope; 1.5 and GLOSSARY now differ on these rows |
| keywords.md:117, :787 "41.10a, v0.5"; `temp_assumed`, `ambient` rows; a `pow` row | keywords.tsv, keywords.md | registry, generated block |
| `x^(p/q)`, `x^g` source spellings outside lithos: quartzite s09, hematite 7.4 and 7.5 (Walker, N14-H78), fluorite prose | product specs | other packages; each needs the N14-L400 respell |
| `conformance` vectors: the exhausting arguments in `elementary_vector_01.json`; a `pow` refuse or accept case | conformance | other package |
| examples/bldc_esc/lithos.toml `cc` line; examples/blinky retired `ambient { temp: }`, no root manifest | examples/ | out of scope |
| `LICENSE-MIT-0` does not exist; 14.7.2 "not checked against the published text" stands (pessimist P12) | repo root, 14.7.2 | needs the publisher text; not invented here |

## 4. Open

1. N14-L401: which argument exhausts the ladder depends on the routine's working interval at
   2048 bits, which profile v1 does not pin, so two conforming kernels can differ at the
   boundary (the U property). 4.7 says so. Options: pin the working interval per step, or define
   exhaustion by a property of `f(x)` (distance to the nearest dyadic). Same shape: claim tiers
   P4, A4, A5 decide from working-precision enclosures (pessimist P10, second half).
2. N14-L401 uses `R25414 operand_outside_domain` for a value position; a dedicated code is the
   alternative (CODES.md allocates).
3. lithos 10.3 `host` still reads "compiled for the host" with no host compiler and no
   `native(<host>)` (pessimist P8, open_questions T7); 4.12 now says only that the law lowers to
   `LIR@1` for both.
4. 1.4 v0.5 "structural coverage": its object was the emitted C; no text names the new object.
5. 11.7: the review object for a qualified-tool argument is now "the `LIR@1` text and the image";
   this follows from N14-L399 (archives) and is not stated by a quartzite section.
6. 1.5 `obligation` row still counts "nine" keywords with `part_temp` listed for two products
   (3.6 says one kind); the count belongs to CANON K1.
7. Not taken: pessimist P15 (`asin(1/2)` exact point), P16 (coefficient size cap), P17; newbie L1
   (`.qzp` or `.qzf` in 1.6 and 14.1), M8 (probe driver), 14.8 risk rows for the back end (P1).
