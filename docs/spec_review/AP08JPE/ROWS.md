# ROWS for ticket ~AP08JPE (r2 vet and newbie audits, lithos front)

Status: current

Inputs: the r2 veteran audit of lithos ch 1, 2, 3, 10, 11, 13 and registry (findings S1-1..S3-14) and the
r2 newbie audit (findings N1..N17), both in the session scratchpad (not committed). Every finding was
re-verified against the text before any change. Scope applied here: lithos 01, 02, 03, 10, 11 (not
11.11, leased by ~XH6SC52), 13, registry, and docs/spec/README.md. DECISIONS.md, CODES.md, 4.x,
00_README.md, 11.11, cuprite and quartzite are owned by another editor: their rows are in sections 2 and 3.
Back: [spec review index](../lithos/REVIEW.md).

The ids below are placeholders (`P-AP-n`); the DECISIONS editor assigns the next free N14-L numbers
when appending. The tools/grammar checker still does not exist: nothing here claims a fence parses.

## 1. Decision rows for the changes made (to append to DECISIONS.md)

| id | decision | rationale | lives in |
|---|---|---|---|
| P-AP-1 | Until `tools/grammar/check_grammar.py` runs, the parser-equals-grammar clause is the intent, not a verified fact; a disagreement is a spec defect settled by a decision row; the accept and refuse corpus of every X, L, T and W rule is the checker's first deliverable, apart from the fences. | vet S1-1: the normative PEG has never been executed (N14-L225 already orders the checker) | grammar.ebnf.md (head) |
| P-AP-2 | After a `<NAMELESS>` head (naming `nameless` or `either`), a path or call followed by a relop is the nameless form and is tried before `named` (`item := .. (<NAMELESS> [STRING] &(postfix relop) unnamed \| head_word named \| <NAMELESS> [STRING] unnamed)`); 13.4 Declaration row says so. | vet S1-3: PEG ordered choice made `require x <= y;` a row named `x` (CST check 1 then fired on `Vout`; `f(a)` became params) | grammar.ebnf.md (`<NAMELESS>` row, `item`), 13.4 |
| P-AP-3 | The PEG refuses the control words `if match for while loop select` as a name in value position (`CTRL`, `refuse_control_name`, R10102). `return break continue` already parse as `jump`. `derived` is left out (see Q-AP-1). 13.11 R10102 text gains the N14-L226 words. | vet S2-1, S3-5: N14-L226 decided it, but no production refused `let x = loop;` | grammar.ebnf.md, 13.11 |
| P-AP-4 | `R10107` and `R25415` (fixed `report`, N14-M199) are named as the exception to "not waivable is always `error`" in 13.11 (One printer row and Shared stage 1 and 2 codes). | vet S2-2, editorial half: 13.11 contradicted the decided N14-M199 | 13.11 |
| P-AP-5 | 10.1 Workspace check step 3: the report-level absence rule is restated as two cases, (a) no prover (incl. N14-L227 fluorite `demand` with no `refines`) and (b) `missing_evidence` for a result not yet produced; anything else is `error`. No change of meaning. | vet S2-6: the N14-L227 insertion detached the qualifier from `missing_evidence` | 10.1 step 3 |
| P-AP-6 | A `progress` claim's `on` argument `<postfix> within <NUMBER>` lowers to (observable, duration) of CANON K34; any other shape is `R10201 syntax_unexpected`. | vet S2-9: the `deadline` rule absorbs `within` into the clause argument and no text said how K34 gets its parts | grammar.ebnf.md (after the K34 reference) |
| P-AP-7 | 3.2 Arithmetic row names `/\|` (saturating float division, quartzite s09) and `.* ./` (element-wise, quartzite s14); the Forms-by-product table grants them to quartzite only. Notation: `( )?` in `logic` rewritten `[ ]`. | vet S3-1, S3-2 | 3.2, grammar.ebnf.md |
| P-AP-8 | 3.2 Precedence row copies the X7 order (tightest first): `and`/`or` one level, then `implies`/`until`, temporal prefixes, pipe, `within`, `try`, `orelse`. | vet S3-3: 3.2 listed `and`, `or` as two levels and did not place pipe against implies | 3.2 |
| P-AP-9 | 13.11 R10212 text copies the CODES text (near_miss column or one/two edits). | vet S3-4 | 13.11 |
| P-AP-10 | 13.4 `use` header: `@` only on the two CANON K1 forms (cuprite board `@<rev>`, galena kit `@<version>`); no stage 1 check refuses it elsewhere yet (see Q-AP-9). | vet S3-6 | 13.4 |
| P-AP-11 | 11.14: host names leave the mask list (they never enter an output, 10.1 Determinism rule); no corpus golden prints an image hash (`H_img`, `H_rel`); a code whose witness is such a hash (`R26311 release_image_mismatch`) is cased at record level only. | vet S3-9 | 11.14 |
| P-AP-12 | 11.15: known limit of gate 4 (hook-only cases never run the release binary); test and release builds come from one revision, hooks behind one cargo feature, and gate 4 checks the release binary refuses `--inject-defect`. | vet S3-14 | 11.15 |
| P-AP-13 | grammar X2 states `5[1]` is the dimensionless quantity 5 and `5[3]` an index; the `<CLAUSE>` row gives `let n = count -1;` as a documented example (no value, clause `count(-1)`). | vet S3-11, S3-12 | grammar.ebnf.md |
| P-AP-14 | 3.5: absolute - absolute temperature is a delta (citing the 4.3 cross-member table). | vet S3-13 (4.3 already said it) | 3.5 |
| P-AP-15 | 10.1 diagnostic object table lists `emitter`, `subject`, `witness`, as the prose and the example already do. The severity vocabulary is untouched (Q-AP-3). | vet S2-3, editorial half | 10.1 Machine output |
| P-AP-16 | Newbie edits: README gains a plain-terms opening sentence, the newbie path adds 3.2/3.4 before the tour and a "write something small" step (cuprite 7.19 First board, quartzite s01, G.0, 11.2), marks 13.9 optional, and the 1.5 step says "list" (there is no table); the directory map root is `docs/spec/`; ch1 README states the same order. 1.7 first-five-minutes drops the nonexistent `conformance/cuprite/_fixtures/pkgs/lib.generic` and types the two 7.3b facets with no docs/ file (rows grade authored, 7.3b Header). 10.1 First errors: `Q37210` fix-it is `leaf <ctx>;` (bound derived, quartzite 21.4) and a new `Q03501 pin_role_unavailable` row for a `generic.mcu` stand-in. 11.2 skeleton shows `probe` (file item) and `var`. 1.3 explains band comparisons without `.wc`, names the power states on the `never_both` line and glosses `~ norm(3sigma)`. 1.1 std row moves the "regolith-checked spec" gloss to `std.control` (U-D58). | newbie N3, N6, N7 (partly), N8, N9, N11, N12, N13, N14 (partly), N15 (partly), N16, N17, Codes note | README.md, 1.1, 1.3, 1.7, ch1 README, 10.1, 11.2 |

## 2. Routed edits (outside this ticket's scope; no owner decision needed)

| target | edit | finding |
|---|---|---|
| 4.11:129 R10102 | add the N14-L226 control words, as CODES.md:1146 and 13.11 now read | vet S3-5 |
| 11.11:126 | "exits by the code's exit class (11.8)" -> "(10.1, Exit codes)"; add: a refuse run whose `also_allow` codes are of a higher class exits by that class | vet S3-8 (11.11 leased by ~XH6SC52) |
| 4.6 Waivers, 13.4:27 | `Waiver{slug, site, because, expires}` gains `when` (the `expr_hash` of the 3.2.2 `when:` expression); 13.4 Directive row follows | vet S3-7 (schema change in 4.6) |
| lithos/00_README.md | reading order (line ~30) must be the README newbie path; "handoff/" -> "docs/spec/"; keep the dense family paragraph here only | newbie N7, N14, N15 |
| conformance/lithos | accept cases `require a.b <= c;`, `require f(x) <= c;` pinning the nameless CST (P-AP-2); refuse case `let x = loop;` R10102 (P-AP-3); refuse case for a `progress` `on` argument of another shape, R10201 (P-AP-6) | vet S1-3, S2-1, S2-9 |
| quartzite s01 00_intro.md:3 | "(0.5)" -> "(section 0.5)" | newbie N5 |

## 3. Owner questions (needs Logan; normative text not changed)

| id | question | proposed option | finding |
|---|---|---|---|
| Q-AP-1 | `next`, `always`, `never`, `eventually` (and infix `until`) are tried first at every `implication` in every product, so `next(x)`, `next.f`, `next - 1` reparse as temporal. Reserve them, or make them contextual? | needs Logan. Proposed: contextual. `temporal` and `until` only inside `require`/`expect` bodies and galena `property` blocks (a PEG context flag); elsewhere they are names. Reserving four common words (option b) breaks linked-list and state-machine code. Also: `derived` is in N14-L226 but CANON K34 `eps_ref` writes it alone (`within(derived)`); proposed: drop `derived` from N14-L226 (it stays a callee and quartzite head) | vet S1-2, S2-1 |
| Q-AP-2 | Registry level class for R10107/R25415 | needs Logan. Proposed: a third class in 4.11 Levels, "fixed `report`, not waivable", with a CODES flag; 13.11 already names the two codes | vet S2-2 |
| Q-AP-3 | Diagnostic severity vocabulary: 10.1 table and 13.11 say `off \| report \| error`; 10.1 prose says `error`, `report` or `note` | needs Logan. Proposed: `error \| report \| note`; `note` = uncoded or informational (the computed-section notes); `off` = never emitted, so never a severity; generate `records.schema.json` from the 10.1 table | vet S2-3 |
| Q-AP-4 | `Q10401 attribute_unknown` vs `R10202 directive_unknown` in quartzite files (3.2.2 says left open, N14-L262) | needs Logan. Proposed: R10202 everywhere (K30 rules 8 and 11, "kernel codes keep R"); retire Q10401 to R10202 in RENUMBER and CODES, like Q10103 -> R10105 | vet S2-4 |
| Q-AP-5 | `T50301 custody_missing` is in no exit class (class 1 excludes `T503xx`) | needs Logan. Proposed: class 1 (a missing custody record is a fixable workspace refusal, not corruption); list every T503xx by name in 10.1 | vet S2-5 |
| Q-AP-6 | One error mode, one code: `R26004 carry_hand_edited` for a schema-invalid carry with intact `self_hash`; `R25407 rss_on_hard_limit` for a `Stat` in a bound position; `R26310 proof_stale` for an unrecorded read | needs Logan. Proposed new codes: `R00814 carry_schema_invalid` (stage 0), `R25416 stat_in_bound_position`, `R26346 read_set_incomplete` (class 3), with RENUMBER rows | vet S2-7 |
| Q-AP-7 | Is text output normative? Report cases compare `expect_report.txt` line for line, but the layout of 10.1 Summary line and Sample is shown, not defined | needs Logan. Proposed: compare report cases at record level; text goldens become non-normative first-party goldens; 3.2 already says checks are on code and line | vet S2-8 |
| Q-AP-8 | Toolchain 0.1 scope has no independently releasable step | needs Logan. Proposed: a 0.0.x "kernel and syntax" gate (syntax plus its checker, units, spine, carry and hash vectors, the join, one product's stages 0-2, the R1/R2 corpus); move `sym` and `network` to 0.2 unless a named slice output needs them | vet S2-10 |
| Q-AP-9 | Which code refuses `@` on a subject other than the two K1 forms? | needs Logan. Proposed: `R10201 syntax_unexpected` as a CST check at stage 1 (no new code) | vet S3-6 |
| Q-AP-10 | "Codes are obligations ... its result is a ledger row" (13.11, also 4.1:28) makes every stage 1 error a ledger row, which the 4.6 ledger schema and the join do not have | needs Logan. Proposed: restate in 4.1 and 13.11 as "a registered code's check is a closed-form check run at compile time; it prints a diagnostic and makes no ledger row" | vet S3-10 |
| Q-AP-11 | Q661 ("Blinky calls `board.led.output(initial: .released)` before `run`") contradicts quartzite s01 (`Q27001 pin_initial_restated`) and spells `.released` where the glossary has `initial: false` | needs Logan. Proposed: amend Q661: the pin level comes from `safe(off:)`; `.output(initial: ..)` only when the net has none | newbie N2 |
| Q-AP-12 | Member source set: which files `lithos check` compiles, and may one member hold two programs? Examples use `board/esc.cup`, `board/src/sensor.cup`, `firmware/src/ctl.qz` | needs Logan. Proposed: 10.2 rule "a member's sources are every file with its product's extension under the member directory, recursively, outside `derived/` and `.lithos/`; one program or board per item, several per member allowed"; link from 1.7 | newbie N4 |
| Q-AP-13 | Two unrelated boards named `sensor_board` (tour rev c battery board; cuprite 7.19 rev b IMU board, used by the 11.2 test) | needs Logan (cross-owner rename). Proposed: rename the 7.19 board `imu_board` and update 11.2 | newbie N10 |
| Q-AP-14 | Pressure: is absolute - absolute a delta too (4.3 states it only for temperature)? | needs Logan | vet S3-13 follow-up |

## 4. Deferred (out of scope)

- Newbie N1, a complete Blinky workspace (program, probe, test, member manifest, board, commands with expected output). Out of scope here. It needs: a pinned board with a picked MCU facet printed in full (not the abbreviated 7.19 rev b, which reads `lib.st`, `lib.ti`, `lib.bosch`, `lib.jst`, `lib.tag_connect` facets the spec does not print), Q-AP-11 decided (the `.output(initial:)` question), Q-AP-12 decided (where `fw/blinky.qz` lives), a `runtime`, `supervise` and `policy` that `check` accepts at v0, and a conformance workspace that runs it. The README newbie path now says no such page exists.
- Newbie N15 rewrite of the README into "two sentences and a five-line example": only the sentence was added; an example needs a fence the (missing) grammar checker can parse.
