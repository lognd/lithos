# S47N490 package A-C rows (cuprite 7.5, 7.21, 7.3b "What ships")
Status: current

Plan: the r3 change plan (session file, not in the repository), sections 1 (E3, E4, E5), 5 (decisions 7, 9), 6 (Wave A, A-C). Edited only
`docs/spec/cuprite/7_5_erc_obligations.md`, `7_21_v0_cut_and_tiers.md`, `7_3b_facet_files.md` ("What ships").
DECISIONS.md, CODES.md, 7.18, 7.22, CANON, cards and conformance were not edited (Wave C). No gate ran.

## Premises checked

| Row | Premise | Verdict |
|---|---|---|
| N14-C104 | 7.5:5 says E11 is v0.5 and bank legality is unchecked; galena 6.15:30 emits `IO_TYPE=<standard>` unchecked | confirmed |
| N14-C104 | the check is "a table lookup" on data the facet already has | NOT confirmed: no cuprite file defines a bank, a VCCIO pin group or a per-standard table. galena 6.11 cites a "cuprite 7.3 `fpga` facet" (`board.fpga.io.t_co`) that 7.3 does not print. A facet section had to be named (`io_banks`) |
| N14-C105 | 7.3b says "no other facet ships"; galena 6.15:35, :48 ship two board packages; names printed nowhere | confirmed. Only galena 6.15 names the packages; neither exists under `conformance/cuprite/_fixtures/pkgs/` |
| N14-C106 | DECISIONS row N14-C76 has no amended-by mark | NOT confirmed: DECISIONS.md:1400 already ends "(Cascaded `i_draw` moved to v0 by N14-C90, confirmed by N14-C96.)" and 7.21 already said so. Residue is 7.22:121 only |
| N14-C107 | duplicate Not-checked rows | confirmed, three pairs: copper (2 rows), arc flash / SCCR (2 rows), switching loss (2 rows) |

## Decision rows (for DECISIONS.md and 7.22)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-C104 | E11 splits in two halves. IO-standard half, v0, `C51102 io_standard_illegal`: for each `fpga_if` port whose `Interface@1` field states an `io_standard`, the solved band of every `vccio` pin of the bound ball's bank, at every case point where that pin's rail is `on`, lies inside the facet `io_banks.<bank>.standards.<standard>` band for the port direction (`out`, `in`; `inout` both). No bank for the ball: `unproved: missing_fact <part>.io_banks`; no table row: `unproved: missing_fact <part>.io_banks.<bank>.standards.<standard>`. Bank-rail half (one VCCIO rail per bank, bridge placement group), `C51101 bank_rule`, stays v0.5. Method grade of the v0 half: `proved` (inline enclosure row of the 7.5 grade table) | LVCMOS33 on a 1.8 V bank built and released silently (PLAN E4) | cuprite 7.5 E11, 7.21 |
| N14-C105 | The kit board packages `cuprite:kit.lattice.ecp5_evn@1` and `cuprite:kit.lattice.ice40up_brk@1` are first-party fixtures, not a part library. 7.3b prints their names: part `fpga`; nets `osc`, `btn_rst`, `led<i>`, `btn<i>`, `uart_tx`, `uart_rx`; connectors `j<n>` with nets `j<n>_<position>`; rails `vccio<bank>`. FPGA facet section `io_banks: { <bank>: { pins, vccio, standards: { <std>: { out, in } } } }` | 7.3b said no other facet ships while galena 6.15 shipped two (PLAN E5) | cuprite 7.3b What ships |
| N14-C106 | No rule change. 7.21 now cites "N14-C76, amended by N14-C90, confirmed by N14-C96". The DECISIONS row already carried the mark | hygiene (PLAN E3) | cuprite 7.21 |
| N14-C107 | The three duplicate pairs of the Not-checked table are one row each; no rule changed. One row added for the bank-rail half of E11 left at v0.5 | one failure, one row; the table feeds the hand-review checklist (N14-C132) | cuprite 7.21 |

## Codes (for CODES.md, 7.18; no new number)

| Code | Change |
|---|---|
| `C51102 io_standard_illegal` | tier v0.5 -> v0. Message: "IO standard `<std>` of port `<port>` (pin `<pin>`) is illegal at bank `<bank>`: `<vccio pin>` on `<rail>` is `<band>`, legal `<band>`". CODES.md:894 points at 7.18; the rule is 7.5 E11 |
| `C51101 bank_rule` | stays v0.5; text "all pins of an IO bank share its VCCIO rail" narrows to the `vccio` pins of `io_banks` |
| `C10001 construct_outside_tier` | none; `io_banks` is a v0 facet section |

New `unproved` reasons use the existing `missing_fact` form; no registry row.

## Stale text outside this package (owners)

- cuprite 7.18:46-47, CODES.md:893-894: tier and message (C-2).
- cuprite 7.22:121 (N14-C76 row lacks "amended by N14-C90"), new index rows C104..C107 (C-1).
- galena 6_2_type_spine.md:166 "E11 is v0.5 .. a v0 build does not check FPGA bank legality" (A-G / B-G).
- cuprite 7_19:474 cites E11 note `placement_group` v0.5: still true.
- CANON cut register: E11 half move (C-1).
- conformance: `C51102_io_standard_illegal` becomes a v0 case; one `[[unproved]]` case per missing_fact form (C-3).

## Open for B-C (not decided here)

1. `io_banks` spelling against N14-C123 (`group io_bank0` rating groups) and N14-C125 (FPGA facet excerpt): one form must win; 7.3 and 7.3a do not yet admit the section, and the 7.3b class and section list above "What ships" was not edited.
2. The pad timing rows `fpga.io.t_co` etc. that galena 6.11 reads have no cuprite definition.
3. Kit package sources are not written; LED, button and header counts and every band come from the vendor documents. The `io_banks` bands printed in 7.3b are form only, not data sheet values.
4. E11 v0 half and galena GA-38 (`G90105 constraint_unsupported`, note `bank_vccio`) refuse the same fault twice; say which emits first (cuprite ERC runs before the kit flow).
5. N14-C100 sentence "none of the Not-checked rules enters v0" will be false once N14-C122 (divider) lands.
