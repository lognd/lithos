Up: [13. Compiler architecture](README.md) | Prev: [13.6 Domain IRs](13_6_domain_irs.md) | Next: [13.8 Carries at the seams and the record protocol](13_8_carries_at_the_seams.md)

# 13.7 The claim IR and the obligation graph

Status: current

The claim IR is shared again. Each obligation lowers to a `regolith-obligation` record ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)), and the records of one product form its **obligation graph**: its claims, the exports it owes another product, the proofs it offers, its waivers and its refinement rows. Edges run from a claim to the sources and paths it reads.

| Source construct | Claim IR record | Evaluated by |
|---|---|---|
| `require name: expr [over S] [at posture]` | `Claim{subject, name, expr_hash, case_set, posture, span}` | the affine engine over the expression's form, per case in `S` |
| `check name: kind(args) { .. }` | one `Claim` per `require` in the body, under the `CheckKind` row's `max_posture` and `hard_limit` flag | as above; `at rss(..)` on a `hard_limit` kind refuses (`R25407 rss_on_hard_limit`) |
| `require name: expr proved_by product:unit` (a named export) or a keyworded row (`duty_max`, `dead_time`, `hard_fault`, `heartbeat`, `progress`, `drive_limit`, `part_temp`, `part_temp`, `speed_sync`; CANON K1) | an export: a named claim, or an `Obligation@1` row with `bounds`, `named_carries` and `expr_hash` (CANON K8); unproved until `lithos check` joins a proof to it | the ledger join |
| a proving stage's claim that `proves product:subject.name` (or the row id) | a proof: when it passes or is refuted, the stage returns a `Proof@1` record with `proves` = the export's `expr_hash` (or a term's `term_hash`) | the affine engine, then the ledger join |
| `assume(..)`, `assumed(..)`, `#[allow(..)]`, an `unsafe` site (quartzite 27.4) | one `Waiver` record bound to the site's content address | counted as [lithos 4.6](../04_regolith/4_6_obligation_spine.md), Grade and count, states |
| an `unmodelled` term (CANON K9, K34) | a `Term{ident, kind, observable, band, source, retire, term_hash}` | its `retire:` level closes it (CANON K12); unretired terms enter the ladder (`hil_debt`, CANON K35) |
| a registered diagnostic | an obligation proved at compile time by a closed-form pack ([lithos 4.1](../04_regolith/4_1_role_and_limits.md)) | the stage that owns the code |

**Evaluation.** For each claim and each case, the engine encloses the quantity's affine form at the claim's posture.

| Posture | What the engine computes | Outcome when the bound fails | Marker and grade when it holds |
|---|---|---|---|
| `at wc` (default) | the outward-rounded enclosure over every source at every extreme | `refuted(witness)`, where the witness is the source assignment and case that cross the bound | `proved` (or `proved(bound)`, `proved(linearised)` when the enclosure is of that kind) |
| `at rss(k sigma)` | the root-sum-square of the symmetric source deviations at `k sigma`, shifted by the interval enclosure of the bound-only terms ([lithos 4.4](../04_regolith/4_4_affine_engine_and_two_bounds.md)) | `refuted` at the stated confidence | printed `statistical(k sigma)`, grade `estimated` |
| `at q(p)` | the quantile from the sources' distributions | `refuted` at `p` | grade `estimated` |
| an input missing (a producer not run, an instrument not read) | nothing | `unproved: <what>`; a release refuses it | as [lithos 4.6](../04_regolith/4_6_obligation_spine.md) assigns; the row has no code ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)) |

The posture checks split by the information they need. `R25407 rss_on_hard_limit` (the check kind's row) and `R25412 rss_confidence_missing` (is `k sigma` written) depend only on the claim's text and the kind row, so they are decided at stage 2. `R25408 rss_kink` (a kink on the path), `R25409 stat_without_distribution` (a distribution on every tolerance source) and `R25411 ksigma_on_asymmetric` (every source symmetric) need the quantity's form, so they are decided where the form is built: stage 2 for a plain arithmetic claim, hematite stage 5 for a stack claim, once the path query has run (an exception to digit = raising stage, 13.2). The outcome belongs to whatever stage the quantity's form came from.

**Proofs, staleness and release.** A `Proof@1` names what it proves by hash and lists in `inputs` every carry its stage read (an `Obligation@1` entry as `<id>@<expr_hash>`). The kernel decides at the join whether it is stale (CANON K32: its stored `request_hash` against one recomputed from the current `expr_hash` or `term_hash` and the prover's current inputs; `R26310 proof_stale`) and admits only the proof records of this run (CANON K33; the run cache is rebuilt by every run, and a `Proof@1` file in the tree outside it is `R26204 proof_hand_written`). A row with no `proved` or `refuted(..)` proof gets, at the join, its owner's absence code, at level `report` in plain `check` while its prover is not in the workspace or returned `unproved: missing_evidence`, else `error` (CANON K3; [lithos 10.1](../10_tools/10_1_lithos_cli.md), Workspace check step 3) (CANON K3: `C53722 dead_time_unproved`, `C53723 regen_latency_unproved`, `C53724 settle_window_unproved`, `C53808 panic_path_unproved`, `C53905 thermal_intent_unproved`, `H52402 part_temp_unproved`, `F50608 speed_sync_unproved`); a refutation is the prover's refutation code and never both. No proof reads another proof.

**Guarantee.** Every obligation in a product ends a compile with exactly one outcome and one grade, and every grade is one of the eight of the [lithos 4.6](../04_regolith/4_6_obligation_spine.md) lattice (`unspecified`, `sketch`, `allocated`, `contract`, `assumed`, `estimated`, `measured`, `proved`). A compiler never joins two products' obligations. It returns its obligation graph as records, and `lithos check` joins every product's graph with the same regolith functions (R1 to R3 and closure, [lithos 4.6](../04_regolith/4_6_obligation_spine.md)).
