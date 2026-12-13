# ROWS-T -- package T (ticket PK3D574, first-party toolchain)
Status: current

Up: [docs index](../../README.md). Source: [toolchain_design.md](../../notes/toolchain_design.md) (recommendation and
section 7). Owner direction 2026-12-13: "I think we need our own tool chain from start to finish, including linking".
Section 8 of the note is not answered: T1 to T7 in [open_questions.md](../../notes/open_questions.md).

Edited: docs/spec/quartzite (s18, s19, s20.3, s24, s27, s29 + new 29.5, s31, s39, s41.10a, group 05 README),
docs/spec/lithos (00_README, 1.1 to 1.7, 2.6, 4.3, 10.1, 10.2, 10.3, 10.7, 11.3, 11.7, 13.2, 13.10, 14.1, 14.3,
14.4, 14.5, 14.6, 14.7), docs/notes, docs/README.md. Not edited: DECISIONS.md, CODES.md, CANON.md, keywords.md,
keywords.tsv, units.tsv, vectors, 3.A, cards, s33, conformance/, board_study/, tools/, crates/, design/.
No git write. Checks run: `tools/ascii_check.py docs` (clean), `tools/link_check.py docs`,
`tools/grammar/check_grammar.py` (results in section 6). No handoff gate script (`_work/`) was run. Nothing was
measured, built or computed. Row and code numbers are proposed; the integrator renumbers on collision.

## 1. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-Q221 | Firmware is built first-party from LIR down: code generator, encoder, linker, startup, helpers, image writers. Stage 7 is "select and encode", `LIR@1 -> Obj@1`; `native(thumb)` and `native(avr)` are v0, `native(rv32)` later. Stage 8 lays out from the 24.1a region tables; no link script. The `cc` backend is a test oracle in v0, selected by no user build. Three contracts: `LIR@1` (text form, verifier LV1..LV10, interpreter LI1..LI5 as the meaning), `Obj@1` (OB1..OB6, linker LK1..LK7), the image annotation (AN1..AN5); `mc` tables MC1..MC4. A3 splits into A3a (lithos backend) and A3b (pinned `cc`, only where read). Lowering shapes hold by construction on native targets in v0; their stage-9 check stays v0.5. Debug info: DWARF line table and static-object symbols. No general compiler framework in any tier. Replaces 31.1.13 (LLVM) and "C is the only backend"; supersedes L3 and Z3 of decisions_overnight in part | owner direction; note sections 0, 3, 4, 5, 7 | quartzite 29.1, 29.2, 29.3, 29.5, 24.2, 24.3, 27.1, 27.3, 27.4, 31.1.13, 31.1.35, 39, 18, 19.1, 20.3 |
| N14-Q222 | 41.10a under a native build. Wrappers and exports are lowered from `LIR@1` (C calling convention at these boundaries only). The header checks (b), (c), (e), (f), (d) initialiser run only where `[toolchain].cc` exists, as a check-only compile whose object is discarded; with no `cc` they do not run, the report says `header check: not run (no cc)`, and the declared C types stay authored. Foreign import: ELF32 LE relocatable and `ar`; a named Arm relocation subset; anything else is `Q84423 extern_relocation_unsupported`. Reading DWARF instead is not specified | note section 7 (s41.10a) | quartzite 41.10a, 29.5.2 |
| N14-L399 | lithos side of N14-Q221. `[toolchain].cc` is optional (replaces Q397; `M00113 toolchain_mismatch` and `M00125 manifest_incomplete` no longer fire for its absence); tour and slice manifests drop it. `quartzite-emit` splits: `quartzite-mc`, `-native`, `-link`, `-rt` (MIT-0), `-flash`; `-emit` keeps stage 9, the sim image, the manifests and the test-only `cc` backend; `LIR@1` is exported from `quartzite-mid`. New IC-LIR, IC-OBJ (no Rust block yet). 14.7.1 item 5: no firmware build needs an external compiler; provenance holds by construction. `qz flash`: the probe driver stays a separate replaceable process; two first-party ports are named and not spelled (serial bootloader v0, UF2 v0.5). Archives hold `LIR@1` text and the annotation instead of stage-7 C and a link script | note section 7 | lithos 10.1, 10.2, 10.7, 13.2, 13.10, 14.1, 14.3, 14.4, 14.5, 14.7, 1.1 to 1.7 |

No row: Verilator text (erratum under GA-55), `ddegF` (erratum under N14-L365, N14-H79), listing respells (errata
under the rows of section 4).

## 2. Codes (proposed; none is in CODES.md)

| Code | Level | Stage | Section |
|---|---|---|---|
| `Q84423 extern_relocation_unsupported` | error | 8 | 41.10a, 29.5.2 |

Changed text, same code: `M00113 toolchain_mismatch` (no longer raised for a missing `cc`; 4.11 line 391 and CODES
still say "stage-7 C compiler"), `M00125 manifest_incomplete` (`cc` not required), `Q94421 image_object_unprovenanced`
(AN2). Rule ids `LV LI OB LK AN MC` are contract rule ids for corpus cases, not diagnostic codes.

## 3. Choices this package made (Logan may overrule)

- Text-form spellings, operation names, record field names and rule ids of 29.5 are proposed here; the note gives
  only the outline. Totalisation choices: shift count at or above the width (0 or sign fill); NaN to integer under
  `sat` is 0; division traps.
- The Arm relocation list is from memory: UNVERIFIED, marked so in 29.5.2. No AVR relocation is accepted.
- With no `cc` the header check does not run (the note's other option, reading DWARF, is left unspecified).
- Report line `header check: not run (no cc)` is a new print form.
- The annotation record has a `v: 1` field and no schema name.
- `quartzite-emit` is kept for stage 9 (the note's crate list names no home for the verifier).

## 4. Listing respells (lithos 1.3, 2.6, 14.5)

| Old | New | Row |
|---|---|---|
| `tx: out bool io_standard lvcmos33 [drive d] [role r]` | `tx: out bool { io_standard: .lvcmos33, .. }` | GA-40, N14-L350 |
| `sys: board.osc at 50MHz via pll buffer global`; `sys_rst: power_on release_sync sys stretch 16cycles` | record forms of galena 6.7 | GA-40 |
| `ambient { temp: .. }`; `ground gnd { }`; `no_connect { }`; `boot { mode: option_bytes(..), debug: .swd on { } }`; `identity: strap([..], levels:)` | `boundary { temp_amb: .. }`; `ref gnd: ground { }`; `unused { }: nc;`; `boot u2 { mode: register(.., reset: 0b01), debug: swd }`; `strap(.., levels:)` | N14-C108..C121 |
| `require part_temp x: .. [proved_by s] at assumed source "..";` | `.. source ".." [proved_by s] at assumed;` | N14-L346, N14-H60 |
| `sensor n: adc ..`, `sensor enc: count ..` | `let n = <ch>.sense(..)`, `board.tim3.count(per_rev: ..)` | N14-Q188 |
| `tick: t at f periodic`; `init: zero(.bss) copy(.data from flash)` | `tick: periodic(t, at: f)`; `init: [zero(.bss), copy(.data, from: flash)]` | N14-Q187 |
| `unused pins: ..;` | policy `pins.unused: ..` | N14-Q195 |
| `hyst(on_below:, off_above:)`, `low = r;` | `hyst(on: hi < a, off: lo > b)`, `low.feed(r);` | N14-Q201 |
| `policy { }` inside `assembly`; `heat_path h = [a, b, c];` | file level; `a -> b -> c` | N14-H62, N14-H58 |
| `cool: ta cases { .. }`; state key `ta: run` | `cool: ta`; `case: ta.<mode>` on each state | N14-F67, N14-L349 |

Not changed: `fixed<i16, n>` (quartzite s08 and G.1 still use it; N14-L369 touched lithos 3.5 only), cuprite
`unused u2: analog;` (as cuprite 7.19).

## 5. Seams and routed work

- Open T5: lithos 1.6 "out (export)" promised stage-7 C that builds without lithos; now marked open there.
- Open T7: lithos 10.3 `host` backend still reads "the `sim` variant image compiled for the host"; which compiler
  does that is unstated. Also 11.x pages that say "emitted C" for coverage and b2b (11.1, 11.3, 11.7 lines 46 to 49,
  11.12 GCC / Clang parity row, 11.13), quartzite 28, 0.3, 36.8.
- CANON K80 clause 13 and lines 582, 597, 608 ("at the pinned toolchain only"), K20 (`verilator` among pinned
  engine ids), lithos 10.2 Engines list, 14.7 engines row: Wave C.
- keywords.md 557, keywords.tsv 74 (`twin(impl)` on Verilator): generated; registry owner.
- units.tsv: drop `ddegF` (and `ddegC`), add `degR`; vector_k7_01.json uses `9ddegF`, `1ddegF` (hash changes once).
- 3.A still lists `5ddegC`, `kdPa`, `temp_rise: 0ddegC..=10ddegC` as the "use" form: Wave C-1.
- s33 row 33.77 and quartzite cards still say C backend. CODES.md: `Q84423`; `M00113`, `M00125` text.
- cuprite: `boot` record spelling for a serial bootloader and a UF2 port (lithos 10.1 waits on it).
- crates/quartzite/quartzite-emit, design/*.grmb (`emits_and_links_c`, T23 notes), 14.2 text: follow N14-L399.
- lithos 10.1 lock format row `cc` (line 634) and 10.2 full-manifest example keep `cc` as the optional key.
- 14.8 risks: the note's section 6 risk table is not copied into 14.8.

## 6. Gate results (2026-12-13, this worktree, while another agent was editing cards and grammar)

- `ascii_check.py docs`: ascii 0, em_dash 0, ctrl 0, odd_fences 0.
- `check_grammar.py docs/spec`: every fence of 1.3 and 2.6 passes; 14.5 passes except the cuprite board fence, which
  stops at `unused { .. }: nc;` (the PEG does not hold that form yet; cuprite 7.19 fails the same way). Whole-spec
  totals moved during the run for reasons outside this package and are not quoted.
