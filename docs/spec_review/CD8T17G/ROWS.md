# Rows for DECISIONS.md and CODES.md: products_rest, corpus_02, products_02 leftovers

Status: current

Ticket ~CD8T17G, 2026-12-12. Sources: audit `products_rest.md` (galena 6.2 -- 6.7, 6.9, 6.13, 6.15;
hematite 0 -- 10; fluorite 3 -- 5), audit `corpus_02.md`, and the S2 left in
products_02 REVIEW.md (ticket ~J5JZPZQ, not on main). Applied text is in
docs/spec/{galena,hematite,fluorite}/ on this branch. DECISIONS.md and CODES.md are not edited
here: the rows below are for the registry editor, in the DECISIONS table form. Every finding was
re-read against the current text before it was applied; amendments and rejections are stated.

## 1. Decision rows (append to the N14 table)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-m200"></a>N14-M200 | The shipped `Stream<T>` rule is `always past(fwd.valid and not back.ready, 1) implies stable(fwd);`; `past(x, k)` is the value `k` cycles earlier, a `bool` `past(..)` is `false` in the first `k` cycles after reset (a rule whose antecedent is a `past(..)` holds vacuously there), and `stable(x)` is `true` in the first cycle after reset. | under the registered `stable` ("keeps its value from the previous cycle") the old rule failed on the first stalled cycle of every offer, so every stalled `sim` was a test error and, as an assumption, it removed every environment that starts an offer while `ready` is low (products_rest G1, S1, soundness side); `past` had no value at reset | [galena 6.3](../../spec/galena/6_3_module_inst_state_protocols.md), [galena 6.5](../../spec/galena/6_5_protocols_waves_properties.md); lithos 3.6 `Apb3` (section 3, for the lithos editor) |
| <a id="n14-m201"></a>N14-M201 | The `debounce(t)` press-to-output latency is stated as `[t, (t.cycles_in(dom, .up) + 1) * dom.period.hi]`. | the old upper end `t + dom.period.hi` ignored the clock band: at `100MHz +/- 50ppm` and 20 ms the true worst case is about 2 us more (products_rest G2) | [galena 6.3](../../spec/galena/6_3_module_inst_state_protocols.md) |
| <a id="n14-m202"></a>N14-M202 | Width rows: `i<wa> + i<wb>` and `i - i` are `i<max+1>`; `int<a..=b> + int<c..=d>` is `int<a+c..=b+d>` and `-` is `int<a-d..=b-c>`, a range with a `u` or `i` operand is converted with `.to(u<w> \| i<w>, .exact)` first; a `u` compared with an `i` is `G22102 sign_mismatch`. | `s1 + s2` on two `i8`, `sel + 1` on a range and `s < uv` had no result type, and the comparison row ("value semantics") contradicted the l.130 example (products_rest G4) | [galena 6.2](../../spec/galena/6_2_type_spine.md) |
| <a id="n14-m203"></a>N14-M203 | A `mem` takes an optional last clause `init: [v0, .., v(n-1)]` or `init: "<path>"` (a package-relative file of `n` lines, one `T` literal per line, path and sha256 named in the build report). | `init:` was referred to twice and placed nowhere, so a `$readmemh` ROM (the 6.3 porting row) could not be written (products_rest G5) | [galena 6.3](../../spec/galena/6_3_module_inst_state_protocols.md) |
| <a id="n14-m204"></a>N14-M204 | Galena text fixes: the `.rose()`/`.fell()` register resets to "the level at which the edge cannot be seen"; in a pipe body `p.data` names `p.fwd.data`; the 6.7 rule 4 double comma is removed. | the main clause said "deasserted" and then `true`; `a.data` in 6.6 and its cards had no definition (products_rest G3, G6, G7) | [galena 6.2](../../spec/galena/6_2_type_spine.md), [galena 6.6](../../spec/galena/6_6_pipes.md), [galena 6.7](../../spec/galena/6_7_clocks_resets_crossings.md) |
| <a id="n14-m205"></a>N14-M205 | `G40201 unreachable_state` takes a counted waiver with `when: <param predicate>` that accepts the state as unreachable for those parameter values only (6.3), never the all-values error. | 6.13 pointed to the `G40101 match_overlap` waiver (timeout only), which forbids the 6.3 `when: div == 1` waiver (products_rest GB1) | [galena 6.13](../../spec/galena/6_13_diagnostics.md) |
| <a id="n14-m206"></a>N14-M206 | Only a property with neither a written `within` nor a derived default `k` is `unproved: bound_k`; every other `always P` row resolves at its printed depth (`proved` at grade `estimated` when it passes). | "an unbounded claim" was read two ways, so one implementation released and another refused the same BMC pass (products_rest GB2). Amended: the audit proposed listing rows that need the all-time reading; the text already says a bounded pass is `proved` at `estimated`, so only the `bound_k` sentence is narrowed and no new rule is added | [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md) |
| <a id="n14-m207"></a>N14-M207 | `policy { x_seeds: n }` (`n >= 1`) sets the seed count for reset obligations; a reset obligation closed on fewer than 2 seeds, which only such a policy admits, prints `estimated(seeds: k)`. | the paragraph said both "does not count" and "closed" for `x_seeds: 1` (products_rest GB3). Amended: the audit chose "does not count"; the policy override existed to lower the count, so the override reading is kept and made explicit | [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md) |
| <a id="n14-m208"></a>N14-M208 | 6.13 table fixes: `R26301 export_unproved` severity follows lithos 4.6 (report in plain `check` for `missing_evidence` or `no_prover`, error under `--release`); `G22303 spi_rate_exceeds_facet` is also re-read at stage 8 with the listed `t_in`; `G22105 width_for_param` names the `unproved: timeout` form; an `R` or `T` code of the "emits" table keeps its case in its letter directory; cards A22 (unassigned) and A25 (`G70101 refines_counterexample`) are stated; rows added for `R10201 syntax_unexpected`, `R25301 kind_mismatch`, `R26341 ledger_not_released`, `M00120 engine_missing`, `M00122 engine_absent`; `C51101 bank_rule` joins "does not emit"; `R26337`, `R26310`, `R26204` cite their lithos sections. | products_rest GB4, GB6, GB7, GB8, GB10, GB11, GB15 (each re-read; all held) | [galena 6.13](../../spec/galena/6_13_diagnostics.md); CODES (section 2) |
| <a id="n14-m209"></a>N14-M209 | `G50101 comb_depth_exceeded` belongs to 6.6 and is v0.5: its only rule is the `pipe` `depth <= <n>levels` clause. | 6.13 gave Section 6.7 and CODES tier v0, but pipes are v0.5 (6.15 Latency row) and card A65 is a pipe (products_rest GB5) | [galena 6.13](../../spec/galena/6_13_diagnostics.md); CODES (section 2) |
| <a id="n14-m210"></a>N14-M210 | `mtbf:` on a crossing primitive is v1; in v0 or v0.5 it is `G10001 construct_outside_tier`. | 6.7 read it as an open obligation (`unproved: missing_fact tau`), 6.14 and 6.15 as v1 (products_rest GB9) | [galena 6.7](../../spec/galena/6_7_clocks_resets_crossings.md) |
| <a id="n14-m211"></a>N14-M211 | Build report: the Fabric row lists the duplicate gate registers and the kit-derived configuration settings, Derived sizes lists the mapping of every multiplier and memory; `profile debug` (v0.5) may contain probe taps only and is `test_rig` for `G70201 rig_logic_in_release`; 6.15's back-reference to Block export reads "above". | three report rows were referenced and absent; "only `test_rig` may contain probe taps" contradicted `std.probe` under `profile debug` (products_rest GB12, GB13, GB16) | [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md), [galena 6.15](../../spec/galena/6_15_v0_cut_and_tiers.md) |
| <a id="n14-m212"></a>N14-M212 | Closed vendor flows through an external evidence adapter move from the galena v0 column to v0.5, with lithos 4.7 ("Adapters ship in v0.5"). | products_rest GB14 found no v0 route to an adapter; the check found the cause: lithos 4.7 ships adapters in v0.5, so the v0 cell promised a route that cannot exist. Amended from the audit's "state the route" | [galena 6.15](../../spec/galena/6_15_v0_cut_and_tiers.md), [galena 6.9](../../spec/galena/6_9_build_report_and_ledger.md), [galena 6.13](../../spec/galena/6_13_diagnostics.md) |
| <a id="n14-m213"></a>N14-M213 | The regmap subject in 6.8 is `galena:<design>.<block>.regmap` (`<design>` the design name, `top` when the manifest names none), as Q155 and 6.10 say. | 6.8 wrote `<top>` (products_02 S2-2) | [galena 6.8](../../spec/galena/6_8_register_map.md) |
| <a id="n14-h40"></a>N14-H40 | A holding bracket makes the `mass` upper limit `proved` only when every face of the producer body is of type `plane`; otherwise it grades `estimated` with the note `bracket_sampled`. | on a domed body the bracket containment is sampled, so `mass.wc.hi <= 40g` printed `proved` on a body that may exceed the bracket (products_rest H1, S0); 2.4, 7.10 and the 8.2 table follow | [hematite 2.4, 7.10, 8.2, 8.3](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h41"></a>N14-H41 | Fit clearance is `c = (D_hole - D_shaft) + d_nom * (alpha_hole * dT_hole - alpha_shaft * dT_shaft)`; `dT_hole` and `dT_shaft` are one shared source only when `over` is one band. | with a per-part map and one material the old form gave a thermal term of exactly 0 (products_rest H2, S1 with a soundness side) | [hematite 7.7](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h42"></a>N14-H42 | `tip` and `countersink` are subtracted in the `engagement_min` row only; `H52010 engagement_bottoms` always compares the geometric engagement. | a tip could sit past `tap_depth.lo` unreported (products_rest H3) | [hematite 5.5](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h43"></a>N14-H43 | Hematite text fixes: `block` extents with `from:` run into the material side of `X` and `Y`; stacks read finish `growth`, not thickness; source order decides three things, the fixed frame included. | two readings of `from: [x_hi, ..]`; 4.4 vs 3.8 on `t`; 2.2 vs 3.1 on the first `frame` (products_rest H4, H5, H10) | [hematite 2.2, 3.3, 4.4](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h44"></a>N14-H44 | `H50402 tol_table_missing` fires on a class literal or a general class; a literal `general_tolerance: +/- <t>` needs no table. | 4.7 refused what 2.1 and 4.1 allow (products_rest H6) | [hematite 4.7](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h45"></a>N14-H45 | An asymmetric source for `R25411 ksigma_on_asymmetric` is one whose distribution is not symmetric about its mean (lithos 4.4); `norm` and `uniform` over asymmetric limits are admitted with `sigma` from the half-width. | "asymmetric source" was undefined beside "asymmetric limits" in the 4.1 table (products_rest H7). Amended to cite lithos 4.4 rather than restate it | [hematite 4.3](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h46"></a>N14-H46 | Load routing: at most one route per load case; a case with no route adds nothing to the demand. | "MUST be exactly one route" refused every `load_path` beside an unrelated case, with no code (products_rest H8). Rejected part: the audit's `H52003 stack_path_absent` for a `load_path` no case reaches reuses a stack code for another meaning; a zero-demand `load_path` is left as is (open S2) | [hematite 5.6](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-h47"></a>N14-H47 | Buckling range guards read band ends: `.euler` needs `end_fixity.lo * L.lo / rho.hi >= pi * sqrt(2 * modulus.hi / F_cy.lo)`, `.johnson` needs `end_fixity.hi * L.hi / rho.lo <= pi * sqrt(2 * modulus.lo / F_cy.hi)`. | a slenderness band that straddles the transition was admitted or refused per implementer (products_rest H9) | [hematite 7.x method table](../../spec/hematite/HEMATITE_SPEC.md) |
| <a id="n14-f46"></a>N14-F46 | The valve-closure surge law checks each side with both signs: static plus the side's step against `rating`, static minus it against vapour pressure. | after the seat the wave returns inverted, so the upstream fall and the downstream rebound were never checked and a cavitating column printed `proved(bound)` (products_rest F1, S0). 8.1 recomputed: `supply` stays at least 112 kPa, `ret.in` rebound 47.2 kPa under 16 barg | [fluorite 3.8](../../spec/fluorite/FLUORITE_SPEC.md), [fluorite 8.1](../../spec/fluorite/FLUORITE_SPEC_part2.md) |
| <a id="n14-f47"></a>N14-F47 | A node inside a branch of a parallel list is bounded by `T_in.hi + Q_branch.hi / C_branch.lo` (no bound when the branch flow can reach 0); a loop with several rejecting elements takes the largest `T_in.hi`, each with the whole `Q_in.hi`. | "no loop node is hotter than `T_in.hi`" is false for a heated branch with a small share of the flow (products_rest F2, S0; F9, S2). Derivation: the branch inlet is a trunk node, at most `T_in.hi` | [fluorite 3.7](../../spec/fluorite/FLUORITE_SPEC.md) |
| <a id="n14-f48"></a>N14-F48 | In a pure series chain the upper enclosure takes `g.lo` and the lower enclosure takes every `bound: .lower` edge merged. | `g.lo` alone gave a lower enclosure above the true floor, so a `limit.lo` or authored `hold` lower end proved when false (products_rest F3, S0) | [fluorite 3.3](../../spec/fluorite/FLUORITE_SPEC.md) |
| N14-F49 (proposed, NOT applied) | See section 4: stagnant passage water in the RC bound. | products_rest F4, S0 candidate; needs a choice between two new words | -- |
| <a id="n14-f50"></a>N14-F50 | The `share_clause` tail is optional in the grammar, so `share .equal` alone parses and is `F50606 share_unowned`. | the EBNF refused as syntax the form the code diagnoses (products_rest F5) | [fluorite 5](../../spec/fluorite/FLUORITE_SPEC_part2.md) |
| <a id="n14-f51"></a>N14-F51 | `net_not_chain` leaves the fluorite `unproved` reason lists: a junction net in a `holds_for` state is `F50602 no_steady_state`, an error (F-D10). | an error stops the build, so the reason word could never print (products_rest F6). Scoped to fluorite: the cross-product copies are listed in section 3 | [fluorite 3.1, 3.5, 3.6](../../spec/fluorite/FLUORITE_SPEC.md) |
| <a id="n14-f52"></a>N14-F52 | A surge refutation needs the closure inside the least window (`within.hi <= 2 * sum(L_i.lo) / a.hi`) and a column of one flow area, besides an attained corner. | the window used `L.hi`/`a.lo` and the step `a.hi`, so no single corner existed and a slow closure could be refuted (products_rest F7) | [fluorite 3.8](../../spec/fluorite/FLUORITE_SPEC.md) |
| <a id="n14-f53"></a>N14-F53 | A `holds_for` state entered from another `holds_for` state is `F50602 no_steady_state` (reason `hold_chained`; remedy a `trace` carry). | `t0.hi` had no reading when the source state has no steady enclosure (products_rest F8). Amended: taking the source state's RC bound as `t0` breaks the steady-gradient premise of the RC soundness argument, so the refusal was chosen | [fluorite 3.6](../../spec/fluorite/FLUORITE_SPEC.md), [fluorite 7](../../spec/fluorite/FLUORITE_SPEC_part2.md); CODES (section 2) |
| <a id="n14-f54"></a>N14-F54 | The `dp` row is the drop once around the loop from its `Tank`; row grammar fixes each direction (`flow: >= q \| band`, `dp`, `power`, `surge: <= q`, authored `hold: <= q \| band`); `R10201 syntax_unexpected` is in the cited kernel codes. | the `dp` row named no points; `bound` derived directions 3.1 gives no obligation for; a cited code was unlisted (products_rest F10, F11, F12) | [fluorite 3.1, 5, 7](../../spec/fluorite/FLUORITE_SPEC.md) |
| N14-M214 (proposed, NOT applied) | See section 5: galena regmap reached over a link from another chip. | products_02 F3 (S1, open) | -- |

Ranges left free: N14-M215..M219, N14-H48..H59, N14-F55..F69.

## 2. CODES.md changes (exact old / new)

1. `G22105 width_for_param` (N14-M208)
   - old: `` | `G22105 width_for_param` | `<type>` is not representable at `<p> = <v>` | v0 | ``
   - new: `` | `G22105 width_for_param` | `<type>` is not representable at `<p> = <v>`; or `unproved: timeout` within `solver_steps`, narrow the domain of `<p>` | v0 | ``
2. `G22303 spi_rate_exceeds_facet` (N14-M208)
   - old: `` or leaves a capture half period shorter than the bound of 6.11.1.6; largest legal `f_sck` is `<f_ok>` | v0 | ``
   - new: `` or leaves a capture half period shorter than the bound of 6.11.1.6 (at stage 8: with the listed `t_in` `<t_in>`); largest legal `f_sck` is `<f_ok>` | v0 | ``
3. `G50101 comb_depth_exceeded` (N14-M209)
   - old: `` exceeds `<limit>`; fix-it `<stage or register>` | v0 | ``
   - new: `` exceeds `<limit>`; fix-it `<stage or register>` | v0.5 | ``
4. `F50602 no_steady_state` (N14-F53)
   - old: `` (reason: `<no_capacitance \| no_passage \| step_unpriced \| net_not_chain \| no_flow>`) ``
   - new: `` (reason: `<no_capacitance \| no_passage \| step_unpriced \| net_not_chain \| hold_chained \| no_flow>`) ``
   - The conformance case `F50602_no_steady_state` gains no stanza here; a `hold_chained` stanza is a corpus follow-up.

## 3. Outside this ticket's scope (for the named editors)

- lithos editor, N14-M200: lithos/03_syntax/3_6_shared_forms.md l.172 (chapter 3 `Apb3`), same defect:
  - old: `always (penable and not pready) implies stable(req);`
  - new: `always past(penable and not pready, 1) implies stable(req);`
  GLOSSARY l.1178 and keywords.md l.799 quote the rule elided (`always .. implies stable(fwd);`) and stay true.
- N14-F51 cross-product copies of the dead reason word `net_not_chain(<state>)` (harmless while left; remove for one list): CODES `C53905 thermal_intent_unproved` and `H52402 part_temp_unproved` templates; CANON K45 and K61; lithos 2.4 `unproved` reasons; cuprite 7.18 `C53905` row; hematite 11.5 (l.752), hematite 14 `H52402` row and the 14 reason table (l.314). Not edited here to keep the CODES templates and their product copies identical.
- N14-M212: CODES `P00206 adapter_tool_unlisted` is tier v0 and galena card A96 is a v0 case, while lithos 4.7 ships adapters in v0.5. The lithos registry editor should set the tier (and A96's tier) to v0.5 or state why a v0 case exists. 6.7 l.21 also says no closed-flow kit ships in v0.5; in v0.5 the adapter route is then reached only through Block export.
- corpus_02 F1, F2 (G50301, G60301 `at` columns): already applied as N14-M194; not repeated.
- corpus_02 F3 (broken relative links in `conformance/**/card.md`): the source links in galena and hematite CARDS.md are correct relative to `cards/`; the defect is in the conformance transcription, outside docs/spec. For the conformance editor.

## 4. Open S0 candidate, not applied: stagnant water in the RC bound (fluorite 3.6, products_rest F4)

Verified: `c` and `c_wall` credit the entered element's passage water as part of one lump with the
wetted wall metal, and the soundness bullet assumes no edge gradient grows. When flow stops the
wall-to-water film conductance falls, so that gradient does grow; the no-step-up hypothesis covers
source power only. With 50 W, 50 J/K of metal, 5000 J/K of water and 60 s the bound is 0.6 K and the
metal can rise far more. Deletion (credit no water) is sound but breaks 8.1 `shut`, whose wall-side
bound rests on 497 J/K of plate water. Two options:

- (a) Sourced still-water film. The entered element may declare `ua_still: <band> source ".."`
  (wall-to-water conductance with no flow); water is credited only with it, and every RC node bound
  adds `q_wall.hi / ua_still.lo`; without it `c` and `c_wall` hold metal only. Cost: one new
  `Exchanger` field (2.2 table, 5 grammar comment, CODES none), 8.1 gains a sourced value and is
  recomputed, one card. Rows stay inline `proved(bound)`.
- (b) Authored hypothesis `well_mixed(<element>)` (2.10, as `affinity(<pump>)`): the water credit
  is admitted only under it and the row grades `assumed` with cause `authored well_mixed(<element>)`;
  without it metal only. Cost: one hypothesis word, 2.10 and the closed note list gain it; 8.1 `shut`
  rows are already `assumed` (authored `holds_for`), so its numbers and grades do not change.
- Recommendation: (b) for v0 (no new number to source, no example churn), (a) at v0.5 when a
  sourced still-water `ua` exists for the registered exchangers.

## 5. Open S1, not applied: galena regmap reached over a link (products_02 F3)

Re-checked: galena 6.8 l.90 still defines quartzite syntax (`soc_map.attach(link: uart, speaks:
UartRegbridge.txn)`, also quoted in lithos 2.6 l.33); quartzite has no `attach(`; quartzite 17.2a and
App G G.1b use `use galena:foc_current.regmap as regs;` and plain stores while the MCU reaches the
FPGA through the SPI register link. Two designs:

- (A) The import names its transport. Quartzite 17.2a:
  `use galena:<design>.<block>.regmap as <name> over <handle> speaks <proto>;`; every register
  operation is a transfer of `<proto>` on `<handle>`, returns `T!E`, takes `within d`, and enters
  the RTA row as the frame time at the link's `f.lo` plus the bridge latency; without `over` the map
  is MMIO on a bus region the program places. Galena 6.8 l.89 -- 90 drop the quartzite spelling and
  point to 17.2a (the "never retries" sentences stay). Cost: one quartzite decision and rule, a
  link-transfer lowering and WCET term in the 0.1 quartzite import layer, G.1b and lithos 2.6 gain
  `over`; the G.1b `regen` task (20 us period, 4 us budget) cannot afford a 32-bit SPI frame
  (3.2 us at 10 MHz before framing), so `brake_duty` moves out of `regen` or is batched. Keeps
  `esc_f` in 0.2.
- (B) v0 is MMIO only. A galena regmap import is legal only where the map sits on the program's own
  bus; a link-attached map is v0.5 (a tier refusal). Galena 6.8 l.90 and lithos 2.6 mark the
  attached form v0.5; `esc_f` drives the FPGA through an explicit quartzite `speaks` driver over SPI
  instead of typed register access. Cost: rewrite G.1b, the 6.11.2 narrative and cuprite 7.19's
  `esc_f` program text; the 0.2 exit criterion loses typed remote register access. Smaller
  toolchain; no new lowering.
- Recommendation: (A) if typed remote registers are a 0.2 goal; otherwise (B), which removes code.
  Either needs a quartzite-owned decision; galena's part (drop the foreign syntax) is the same in both.

## 6. Verification notes

- Every quote of products_rest was re-read in the current text; line numbers had drifted by 0 -- 2.
  The products_rest 6.9 l.101 "all-time reading" quote was not found; GB2 still held on l.61.
- Not done: no card was executed (no tool); the `hold_chained` corpus stanza and the cards that
  reach `mass` over a curved bracketed body were not written. Galena cards A61 -- A98 were not
  re-read for `stable(` / `past(` uses (grep: none outside 6.3, 6.5).
- Gates: `python -I tools/gates.py <wt>/docs/spec --baseline 730` gives the same three failures as
  on main before this change (quartzite registry count, codes index 3 lines, keywords gen 4 lines),
  none in this scope.
