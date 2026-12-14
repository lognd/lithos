# ROWS-Q -- package P-Q (ticket VTBBTGT, r4 audit fixes, quartzite)
Status: current

Source: r4 `pessimist.md` (P1 to P20) and `newbie.md`, quartzite items. Edited: `docs/spec/quartzite/**` only
(29, 29.5, 21.3 Body time, 24.3, 27.1, 31, 39, 41.10a, s32 stage 2, 3.2 cards, First programs). Not edited:
DECISIONS.md, CODES.md, RENUMBER.md, lithos, conformance. No git write. Checks run: `tools/ascii_check.py`,
`tools/link_check.py` over docs/spec/quartzite. No handoff gate (`_work/`) ran. Nothing was built or measured.
Row and code numbers are proposed; the integrator renumbers on collision (the spec text cites them).

## 1. Decision rows (for DECISIONS.md)

| Id | Decision | Finding | Where |
|---|---|---|---|
| N14-Q223 | `LIR@1` expressiveness (amends N14-Q221). `data` initialiser is a sequence of hex bytes, `zero n`, `addr @sym [+ n]` words; mark `vectors`; function address value is the profile's `fn_addr` rule (Thumb bit 0 set, AVR word address) and is the same in the interpreter and the image. Frame slots (`slot`, `slot_addr`), `bitcast`, `fn .. noreturn`, `bound .. unbounded` (only in a `noreturn` function). `bits` is 16 or 32. New LV11 (noreturn), LV12 (slot address does not escape), LV13 (addr and initialiser shape); LV3, LV4 extended. Ids LV1..LV10 unchanged | P2, P5, P19 | 29.5.1, 29.5.5 |
| N14-Q224 | Totality. `call_set .. miss <site>` traps on a miss; memory model LI6 (items and live slots only; `volatile` on an item reads it; other `volatile` and `mmio1` are scripted); LI1 gets an address map, foreign-call results and writes, a step limit; LI2 ends in return, trap, `fact_violated` or `step_limit`. `bound` is back-edge executions per loop entry. `bound`, `range`, `slot_init` are named premises, trusted under A3a. Float: `ftoi` toward zero, `itof`/`fcvt` nearest even, one canonical quiet NaN from every arithmetic result, `fneg`/`fabs` sign bit only, default-NaN mode a profile fact; LI4 compares NaN bits (all-NaN-equal only against the `cc` oracle); LI7 interpreter uses first-party soft float | P4, P5 | 29.5.1, 39 A3a |
| N14-Q225 | Code-section rows. `block_map`/`blocks` rows have `kind` (`block pool pad`, plus linker `veneer`) and `end` (`fall branch ret trap`). OB1, OB4, AN2, AN3 reworded for returns, exception return, literal pools, padding, veneers; no table branch is emitted (no multiway terminator in `LIR@1`). LK5: the linker writes the veneer's row. New OB7: loop shape kept, no unroll/rotate/peel/duplicate/cross-row inline until a bound-transfer rule and a corpus case exist. OB3 is a tested property. MC2 states two-word coverage. `binding` gains `weak` | P3, P6, P14 | 29.5.2 to 29.5.4 |
| N14-Q226 | Stage-9 independence. AN4: frame from every SP change on every path, not the prologue. New AN6: stage 9 rebuilds the CFG and natural loops from the decoded image; a loop without a bound row fails. AN5 lists trusted (bound and range values, target sets, row boundaries) against checked. Every static time or stack bound is `proved` under A1b and A3a. v0 straight-line bound: stage 9 checks one path itself; no `proved` bound crosses a helper call in v0 (helper intervals authored in v0, derived v0.5). A `proved` `step_wcet` above budget is `Q94503 region_bound_exceeds_budget`, not `Q64501 budget_estimate_exceeded`. AVR `timing: exact` waits for the analysis (build stage S4) | P6, P7 | 29.5.3, 21.3, 24.3, 27.1, 39 |
| N14-Q227 | Host `sim` engine, PROVISIONAL (open_questions T7 not answered by the owner): the `LIR@1` reference interpreter under a host scheduler, fakes as the LI1 script; no speed promised, rate measured; host `cc` accelerator not specified. A different T7 answer replaces 29.5.6 only | P8 | 29.5.6, 29.2, First programs |
| N14-Q228 | Stage 7 build order: S1 LIR verifier and interpreter (host `sim`), S2 `native(thumb)` ARMv7E-M FPv4-SP (STM32G4) with link, startup, stage 9, S3 ARMv6-M and soft float, S4 `native(avr)` ATmega328P and its timing analysis. Fallback: a target whose stage has not exited is `Q00001 tier_profile_feature_not_in_tier`; earlier stages ship; `sim` on `host` runs from S1. Not decided: speed gate, `cc` promotion (T1), whether a release is v0 before S4 (T4), T2, T3, T5, T6 | P1 | 29.1 Stage 7 build order |
| N14-Q229 | Foreign import details (amends N14-Q222): Arm only in v0 (`extern "C"` on an AVR target is `Q10001 tier_construct_not_in_tier`); weak kept, undefined weak and common refused (`Q84421 extern_object_escapes`); `SHF_MERGE` placed whole; debug, attributes and unwind sections not placed; ABI entry points with their own convention are `mc`-mnemonic shims with authored frame and interval; with no `cc` the guarantee's `foreign:` line adds `k headers unchecked` | P13 | 29.5.2, 29.5.5, 41.10a |

## 2. Codes (for CODES.md, RENUMBER.md, s32)

| Code | Action |
|---|---|
| `Q94503 region_bound_exceeds_budget` | new, stage 9, level report, v0: a `proved` region bound (`step_wcet`) is above the armed budget (21.3). Needs CODES row, s32 stage 9 row, stub case |
| `Q20302 spelling_kelvin_as_delta` | no trigger remains (N14-L365); s32 row now says so. Vacate in RENUMBER, or state a trigger |
| `Q84421 extern_object_escapes`, `Q84422 extern_header_mismatch` | CODES tier says v0.5; the checks are v0 (newbie H2). Retier |
| `Q84421 extern_object_escapes` | message reasons gain: undefined weak reference, common symbol |
| `Q84423 extern_relocation_unsupported` | "(number proposed)" dropped in 29.5.2 and 41.10a (newbie L5) |

## 3. Seams outside this package (not edited)

| Where | Needed |
|---|---|
| lithos 14.3 T23 | split into mc, lir (verifier, interpreter, host scheduler), native, link, rt, in the order S1..S4 of N14-Q228 |
| lithos 14.8 | risk rows for the backend (P1); none exist |
| lithos 14.6, 14.5 | 0.1 exit = S1 and S2 exits; says "both hosts" only |
| lithos 10.3:30, :90 | `host` = "compiled for the host" contradicts N14-Q227 (provisional) |
| lithos 14.7 :17, :25, :27, :28 | link script, pre-native 4a wording, `cc` "read only by the header check" (P11); CI-only `cc` pin for the oracle |
| lithos 14.4 IC-LIR, IC-OBJ | new fields and rules of N14-Q223 to N14-Q226 |
| open_questions T7 | "Stands in spec as" -> provisional 29.5.6 |
| 16.1 architecture profile | new facts named: `fn_addr`, `fp_default_nan`, the ABI shim table |
| conformance | LIR cases: vector table with `addr` words, `call_set` miss, slot, `noreturn` idle loop, NaN bits through `store`/`bitcast`, pool/pad/veneer rows, loop without bound row (AN6) |

## 4. Findings verified, and what was not done

- Verified against the text and fixed: P2, P3, P4 (all four), P5, P6, P7, P8, P13 (quartzite part), P14, P19, P20
  (status paragraph: ids stable, spellings proposed, changes by row), quartzite lines of P11; newbie M1, M7, L1
  (s39), L5, quartzite "emitted C" lines of H1, B1 (First programs now says the facets are not printed).
- P1: build order and fallback written; scope is not cut (ARMv6-M, soft float, AVR stay v0): cutting is T1/T4.
- P4 item 3 stays a trusted premise by design; it is now named (Premises, A3a) instead of denied.
- Not fixed: P9, P10, P12, P15, P16 (lithos 4.7, 14.7); P17, P18 (SPECULATION, not verified; s34 not read,
  no source for the Cortex-M stack aligner word); LI5 emulator not chosen (stated as open in 29.5.1).
- UNVERIFIED marks added: FPv4-SP `FPSCR.DN`, ARMv6-M wide immediates, AEABI conventions. Arm relocation list
  stays UNVERIFIED.
- Design choices a reviewer should look at: `call_set` miss is an emitted check (costs cycles per indirect
  call); `slot_init` is a premise, not a zero fill; table branches are forbidden; OB7 forbids loop-reshaping
  passes and cross-row inlining in v0.
