# ROWS-N-Q -- package N-Q (ticket X6J5VT2, numerics and overnight decisions, quartzite)
Status: current

Files edited: 31 under docs/spec/quartzite/ (groups 00..08). Not edited: cards/CARDS.md and
05_build_policy_and_semantics/s33_decision_index.md (Wave C), DECISIONS.md, CODES.md, CANON, keywords.tsv,
lithos/, conformance/. No git write. frob: `frob work '~X6J5VT2'` once (lease). No gate, parser or grammar
check was run. ASCII and CR checked by script (clean). Nothing was measured or computed: no cycle count,
sweep time, error bound or licence text in this package is verified.
Inputs: decisions_overnight.md (Z2, Z4, Z5, L3, L4, L5, S8, N3, ND1, ND3, ND5..ND8, ND10, ND12, ND13, C12),
numerics_design.md, PLAN.md 13-16. Authority of every row below: delegated decider or dispatcher under the
overnight mandate (PLAN 14); Logan may overrule.

## 1. Premises checked

| Row | Premise | Verdict | Evidence |
|---|---|---|---|
| ND5 | v0 has no static timing; AVR is not named for it | CONFIRMED | 21.3 Body time, 31.1.3, 39 Timing, 29.1 |
| ND5 | a zero-wait region is expressible today | CONFIRMED | part facet `timing: exact` per region (21.3); region kind `fast` (24.1). No new form written |
| ND5 | an AVR cycle table exists | FALSE | `avr8.qzp` is named in 16.1 with a "cycle model"; no table is printed. Written as a condition: `exact` only once every row has a `source` |
| ND12 | no build-time estimate exists | CONFIRMED | no hit for an estimate line in quartzite; `qz explain` has `errors ferr memory size waits` only |
| ND12 | every budgeted region has a countable worst path | CONFIRMED | C6 trip bounds (21.3), static call graph |
| ND12 | `fp_env.libm` is the only elementary-function record | CONFIRMED | 28.1 names `fp_env`; the record text is lithos 4.2 and CANON K19, not quartzite |
| ND13 | the spec lets toolchain library code into the image | CONFIRMED | 27.1 and 27.4a name `__aeabi_uidiv`; 24.3 said "compiler-rt routines"; 41.10a `cc_support` |
| Z2 | foreign C, asm, intrinsics are cut from v0 | CONFIRMED | 31.1.32, 41.10, 41.10a, 31.2.39, 31.3 (N14-Q212; its reason column says "owner instruction", which is wrong: see Open 1) |
| Z2 | an inline-assembly or intrinsic production exists | FALSE | only 37 (e), prose, v1. None written here |
| Z4 | no bootloader jump form in v0 | FALSE | `exit to(..)` is 16.2 text with `Q82104`, `Q43010`, card B16.6, and no 31 row cuts it. Stated v0; nothing added |
| Z4 | a board stub form exists | FALSE | first programs said none; cuprite 7.2 "stub board" is an interface-only `todo;` board, a different thing |
| ND6 | quartzite holds a Walker form or a band exponent on a dimensioned base | FALSE | no "Walker" in quartzite. `pow(x, 1/3)` (2.3, 2.5, 3.1) has a rational constant exponent, legal on a dimensioned base |
| ND8 | 40.3 uses a Chebyshev form | CONFIRMED | 40.3 trusted check, with numbers computed for that form |

## 2. Decision rows (for DECISIONS.md)

| Id | Decision | Reason | Where |
|---|---|---|---|
| N14-Q214 | Per-build cycle estimate. Stage 6 counts LIR operations on the worst structural path of each budgeted region and prices them with the architecture cycle model. One report line per region, `qz explain kernel <name>` per std kernel. Grade `estimated`, labelled; no bound, no proof input, never an error. `estimate.hi > budget` is `Q64501 budget_estimate_exceeded` at level `report`. A missing helper interval is `Q34623` at level `report` in v0 | ND12, N3: a v0 budget is a guess until a board exists | 27.4, 27.1, 29.1, 28.4, 39.5 |
| N14-Q215 | v0 static bounds. (a) A straight-line region (std kernel instance, anytime step) on M0+/M3/M4 that runs from and reads only `timing: exact` regions gets a stage-9 cycle bound, `proved` under A1b only where every table row read has a `source`; behind a flash accelerator it is an `estimated` upper bound. `step_wcet` is printed; the declared `step budget` stays the armed value. Context posture, `C_i` and A5 unchanged. (b) An AVR target may declare `timing: exact` once `avr8.qzp` has a fully sourced cycle table; A5 then retires at `proof`. Whole-context WCET on Cortex-M stays v0.5; M7 and cached cores v1 | ND5 | 21.3, 15.6, 39, 39.1a, 39.5, 31.1.3, 29.1, 0.1, 0.5 |
| N14-Q216 | Device elementary functions. Default: first-party `std.math` kernels with kernel-proved bounds; no target `libm`. `sqrt` lowers to the FPU only under a sourced profile fact `fpu.sqrt: ieee`. `fp_env.elem` rows (`fn`, `impl`, `bound`, `domain`, `basis`) replace the single `libm`; a claim is never graded above the row's `basis`. `periph` and `rom` are v0.5, reserved in the `elem` row only. An exhaustive on-target sweep gives a `.shop_measured` row, `measured`, never `proved`. Domain obligations for `tan`, `x^(p/q)`, `root(x, n)` | L5, ND1, ND3, ND7, ND10, ND12 | 9.1, 14.5, 16.1, 28.4, 39.5 |
| N14-Q217 | Foreign code is v0: the 41.10a contract form, for compiled C and assembled objects, plus the module name `std.intrinsics` (no SIMD). Every call is a counted `unsafe` site; every claim that reads a foreign number is `assumed`. No inline-assembly production. Amends 33.58 and N14-Q14; replaces the "no C, assembly, intrinsic" sentence of N14-Q212 | Z2 (PLAN O2), C12 | 41.10, 41.10a, 41.0, 31.1.16, 31.1.32, 31.2.39, 31.3, 0.5, 2.4, s32 |
| N14-Q218 | `exit to(..)` is v0 (already text). A board stub is admitted in v0; its form is cuprite's. USB: nothing in v0; v0.5 a `std` USB-FS CDC driver and a foreign object that owns one vector; native descriptor DMA v1 | Z4 (PLAN O7), S8 | 16.2, first programs, 31.2.40, 31.3 |
| N14-Q219 | Image provenance at stage 9. The image links freestanding; helpers and soft-float routines are first-party (the EABI symbol names stay). Every section and symbol maps to an object this build compiled or to a 41.10a object, else `Q94421 image_object_unprovenanced` (error). Report: `image provenance: n objects, first-party; third-party: m`, and with `m > 0` the line that the output carries third-party terms. lithos reads no licence text. A4's first clause becomes a check | L4, ND13, Z5 | 27.1, 27.4, 24.3, 29.1, 39.1 |
| N14-Q220 | The one affine family is lithos 4.7 min-range. 40.3 gains a head item saying so and marking its Chebyshev wording and numbers as not recomputed | ND8 | 40.3 |

## 3. Codes (numbers proposed; C-2 allocates; none is in CODES.md)

| Code | Level | Stage | Section |
|---|---|---|---|
| `Q64501 budget_estimate_exceeded` | report | 6 | 27.4, 21.3 |
| `Q94421 image_object_unprovenanced` | error | 9 | 27.4, 39.1 |

Changed text, same code: `Q34623 timing_helper_interval_missing` (report in v0, error from v0.5); `Q84421`,
`Q84422`, `Q29203`, `Q29204` lose "emitted from v0.5"; `Q30001` also covers a written `timing: exact` on a
target not admitted; `Q10001` in firmware now covers only an `extern` C binding (kernel form).
Used, defined elsewhere: `R25414 operand_outside_domain`, `T50805 lowering_field_missing`.

## 4. Keywords and registry (C-2)

- No reserved word added. `elem` row field names `fn impl bound domain basis` and variants `law intrinsic libm`
  (v0), `periph rom` (reserved, v0.5): `fp_env` schema, home lithos 4.2 / CANON K19.
- `std.facts@1`: architecture fact `fpu.sqrt: ieee`.
- CLI: `qz explain kernel <name>`.
- 2.4 clause row "Foreign C (41.10a)" is now tier v0 (11 words, unchanged).
- Report lines: `<region>: budget ..; estimate ..; headroom ..`, `estimate: none (..)`, `image provenance: ..`,
  `output carries third-party terms (foreign, 41.10a)`.

## 5. Open, not done, to cross-read

1. Erratum (integrator): ROWS-B-Q (DAGZFH1) gives N14-Q212 the reason "owner instruction: no C, asm,
   intrinsics or USB in v0". There was no such owner instruction: the dispatcher held the item open until the
   owner answered. The merge writes N14-Q212's reason as "held by the dispatcher pending the owner; superseded
   by N14-Q217 (Z2)". N14-Q217 (admit C and asm, `assumed`) stands; Logan may overrule as for any overnight row.
2. `std.intrinsics` has a name and a calling rule, no member list. Inline `unsafe asm` (C12) has no production:
   hand-timed code is an assembled object under 41.10a.
3. Board stub: quartzite half only. No cuprite production was seen; the cuprite editor must write it or the
   sentence in first programs is empty.
4. `elem` row spelling is taken from numerics_design 4.2; cross-read with the lithos 4.2 and K19 edit.
   `policy { math.<fn>: .. }` selection (nd 4.2) was not written: no decision row names it.
5. 40.3: wording and example numbers are still the Chebyshev form's. Recomputing them is a separate task.
6. 9.1 still writes `log(x)` where lithos writes `ln`. 2.5 card `pow(x, 1/3)` should read `x^(1/3)` with
   `x >= 0` (C-3, with CARDS.md).
7. s33 row 33.58 and cards still say foreign C is v0.5 (Wave C).
8. `step_wcet` above a declared `step budget` is report level (`Q64501`), because a single-path sum of interval
   upper ends is a bound, not a witness. Owner may prefer an error.
9. The stage-9 check names no licence: an object's licence is never read. "Licence check" means provenance.
10. The v0 AVR subset (0.5) text was not widened; whether its corpus exercises `timing: exact` is undecided.
11. S1 part numbers are not written into quartzite (unverified).

## 6. Integrator seams (N-L, N-Q, N-H read together, 2026-12-13)

- Row ids: 40 rows across the three files, all unique; none appears in DECISIONS.md, docs/spec or another
  docs/spec_review ticket; every new id cited in the spec diff has a row, and every row is cited.
- Board stub: N-Q's quartzite half now points at cuprite 7.2 "Stub boards" (N14-C148, written by N-H); cuprite
  7.2 respelled `exit to(image)` -> `exit to(..)` (qz 16.2).
- Image provenance: lithos 14.7.1 item 4a now names `Q94421 image_object_unprovenanced` (proposed) and spells
  the report line as quartzite 27.4 does. N-L's code need for a toolchain member is that code: allocate once.
  N-L's "cost estimate exceeds budget" need is `Q64501 budget_estimate_exceeded` (proposed).
- `fp_env.elem` row `{ fn, impl, bound, domain, basis }`: lithos 4.2 and quartzite 9 / 39.5 agree.
- OPEN, not fixed (too wide for an integrator edit): L6 / GA-55 applied to galena only. lithos 1.1, 1.4 (0.2,
  0.3 rows), 2.3, 2.4, 10.3, 10 README, 11.3, 11.7, 14.1, 14.3 T25, 14.7.1, keywords `twin` still make
  Verilator the v0 executing engine and `twin(impl)` v0. A lithos follow-up package owes the respelling.
- OPEN: lithos 4.3 still says `ddegF` waits for a row; N14-H79 / N14-F76 retire it per product; C1 has no
  lithos row yet.
- tools/gates.py, main c04d730 -> this ticket: codes_lint unregistered 72 -> 81 (the 9 new cites are the three
  proposed codes C53120, Q64501, Q94421, which wait for CODES.md); codes_index, link_check, ascii_check,
  keywords_check pass on both; conformance_lint unchanged (7 differential_required_missing, 8 missing,
  1 unregistered_code on both). Not run: the strict PEG grammar gate or any parser over the new text.