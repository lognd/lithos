Up: [11. Testing](README.md) | Prev: [11.9 Decisions applied](11_9_decisions_applied.md) | Next: [11.11 The conformance suite](11_11_conformance_suite.md)

# 11.10 The derived ladder and its print

Status: current

The ladder of a release is derived, never authored: from the claims a release names in `requires: ladder [..]`, the `unmodelled` terms those claims read (CANON K34), the results on disk grouped by `fidelity`, the proofs and fits in the ledger, and the release `policy` and `envelope`. `lithos check --ladder` (core verb, v0) prints it; `lithos check --release` computes the same view and refuses on it. The rules it applies are CANON K9 (bands and the exact rule), K10 (retire rules, premises, waivers, retire rows, bench scopes), K11 (eps naming), K12 (the closure map), K16 (PIL posture), K17 (serials), K19 (b2b compare modes), K20 (engine changes), K34 (term grammar, `omits`, `covers`) and K35 (`hil_debt`, `gating_debt`); this section cites them and fixes only the print and the release refusals. Product views of the same ladder: [quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md) (28.1, Release and debt), [galena 6.9](../../galena/6_9_build_report_and_ledger.md) (Residual retire flow), [hematite 9](../../hematite/HEMATITE_SPEC.md), [fluorite 4](../../fluorite/FLUORITE_SPEC.md).

## What the print contains, in order

1. **Header.** `LADDER <release subject> <relation>` (`quartzite:esc.release within(rel_eps)`, a cuprite or hematite release subject with its `requires: ladder` relation), then `as_of`, `lock`, `policy` and `envelope` on one line.
2. **`rungs`.** One line per fidelity group of the results the claims read: `<level>/<backend>  fidelity=<first 8 hex>  models <n>  manifest <first 8 hex>  results <n> (<p> pass, <f> fail)`, then one `compare` line per `compares[]` entry (`b2b bitexact <observable> ref <rung> pass`). Groups sort by level (`sim`, `twin`, `bench`), then backend, then digest.
3. **`claims`.** One block per claim named in `requires: ladder`, sorted by id. The first line is `<claim id>  <outcome>  margin.wc.lo <value>  grade <grade>` (`outcome` `proved`, `refuted(<witness>)` or `unproved: <what>`). Indented below it: `transfers` lines (`<from rung> -> <to rung>  <grade>`, CANON K5 G1; a claim kind that does not transfer prints `R26325 claim_not_transferable` with its note); `terms:`, one line per term the claim reads, sorted by ident, with its status (table below); and the claim's `hil_debt about <d>  gating_debt <g>`.
4. **`bench_residuals:`** every open `bench(<scope>)` and `identify(<run>)` term over all claims, with its reason when it reopened (`retire_expired(<cause>)`, `engine_changed`).
5. **`premises:`** every `premise(<reason>)` term with its `premise_debt about <d>` (CANON K10).
6. **`latent_exceptions:`** every term held closed by an unexpired `retire` row that would become an ordinary exception on expiry (CANON K10).
7. **`exception_activated`** lines, printed at the first check after a retire row expired: `exception_activated <term> (retire row expired: <reason>)` (CANON K10).
8. **`open(fidelity):`** every obligation no run covered (a ladder status, not a retire level, CANON K34; commit coherence of a rung coarser than its `commit at` event, CANON K25).
9. **`not verifying:`** every test whose results no required test, `require .. evidence` row or `sim_obligations` entry reads (decision Q628).
10. **`totals`.** `hil_debt about <sum>  premise_debt about <p>  gating_debt <g> (max_hil_debt <h> | no envelope)`; `waivers <w> of <n>  dep_waivers <v> of <k>  retire_waivers <r> of <m>  min_serials <s> (policy <q>)` (the relaxed form of CANON K17 when the envelope value is below the policy value).
11. **`verdict`.** `admits release`, or `refuses release:` followed by every release refusal below, lowest code first.

Term statuses, one per term line (`<ident> <term_kind> on <observable>  <status>`):

| Status | Meaning | Class (CANON K35) |
|---|---|---|
| `closed <rung> <grade>` | closed by a result on the rung the K12 map names (`closed twin/target(stm32g474) estimated`) | closed at `estimated`; band as closed |
| `closed proof(<proof name>)` | closed by a non-stale `Proof@1` with `outcome: proved` whose `proves` is the `term_hash` | band as closed |
| `closed exact` | the K9 exact rule holds (proof present, non-stale, `proved`, re-derived at release) | contributes 0 |
| `closed(derived)` | a compiler-derived term (galena intra-step switching) | contributes 0 |
| `closed fit <subject>#fit=<n> serials <k>` | an `identify(..)` term closed by a fit with `serials >= min_serials` | 0; the narrowed band enters through the pin |
| `open <retire level>  dObs <c> width <w>  debt <d>` | open; `bench(..)` and `identify(..)` at 0 in the margin and summed, `sim`, `twin`, `proof` at `.wc` in the margin and not summed | per the K35 row |
| `open fallback <band> reason refuted(<witness>)` or `reason unproved:<what>` | an authored `exact` term whose exactness is not established, at its fallback band (CANON K9) | open at the fallback band |
| `excepted (waiver)` | an ordinary exception against `policy { waivers }` | per the K35 excepted rows |
| `retire row <hash8> (replay)` | closed for residuals by an unexpired, unvoided `retire` row; confers no grade | summed and gated; one against `retire_waivers` |
| `open bench(<scope>) reason retire_expired(<cause>)` | a retire row expired on `H_img`, `#fit`, `term_hash` or `engine_hash` (CANON K10, K20) | open bench |
| `open <level> reason engine_changed` | a closing result's engine changed in the lock after ingestion (CANON K20) | open |
| `premise(<reason>)` | an unretirable premise (CANON K10) | summed as premise debt, never gated |

Numbers. Margins print rounded down and debts rounded up to two significant digits, toward the refuting side (the printing convention of the whole specification); every debt is first order and prints with `about`; a claim whose margin is not positive prints `margin.wc.lo <value>`, outcome `unproved`, and debt `inf` (CANON K35). `--format json` prints the same content as one NDJSON object per line with `"v": 1` and `"kind"` one of `ladder.header`, `ladder.rung`, `ladder.claim`, `ladder.term`, `ladder.residual`, `ladder.premise`, `ladder.latent`, `ladder.activated`, `ladder.open_fidelity`, `ladder.not_verifying`, `ladder.totals`, `ladder.verdict`; exact values print as decimal strings.

## Release refusals

`lithos check --release` refuses when the ladder of a release does not admit it. Each condition has its own code, emitter `kernel(ledger_join)` (decision L6-D11: CANON K10 and K35 state the conditions and no code was registered for them):

| Code | Condition |
|---|---|
| `R26342 gating_debt_exceeded` | `gating_debt > max_hil_debt` of the release `envelope` (CANON K35); premise debt never triggers it |
| `R26343 residual_open_at_release` | a claim named in `requires: ladder` has an open `bench(..)` or `identify(..)` term that its `residuals_closed_except [..]` does not list, including a term reopened by `retire_expired` (CANON K10) |
| `R26344 waiver_ceiling_exceeded` | the counted exceptions exceed `policy { waivers: n, dep_waivers: k }`, or the retire rows exceed `policy { retire_waivers: m }` (CANON K10) |

A claim refuted or unproved by its own checker keeps its own code; the quartzite rung breach is `Q44302 release_eps_breach` ([quartzite s27](../../quartzite/05_build_policy_and_semantics/s27_budgets_variants_waivers_policy_the_build_report/00_27_budgets_variants_waivers_policy_the_build_rep.md)).

## Example

The current-loop claim of the first vertical slice, after a `sim/host` run, a `twin/target(stm32g474)` run with a `b2b bitexact` compare, and no bench run yet (values illustrative; the arithmetic is shown below the print):

```text
LADDER quartzite:esc.release within(rel_eps)   as_of 2026-11-08  lock sha256:5c1e..  policy waivers 0 dep_waivers 0 retire_waivers 0  envelope max_hil_debt 0.50 min_serials 3
rungs
  sim/host                fidelity=3f2a91c0  models 2  manifest 91c04e7a  results 14 (14 pass, 0 fail)
  twin/target(stm32g474)  fidelity=8b17d2e4  models 2  manifest c2d9a1f0  results 6 (6 pass, 0 fail)
    compare b2b bitexact i_a_q ref sim/host pass
claims
  quartzite:esc.current.i_track  proved  margin.wc.lo 0.60A  grade estimated
    transfers sim/host -> twin/target(stm32g474)  estimated
    terms:
      a5 delay on i_a                     closed twin/target(stm32g474) estimated
      a6 param on i_a_q                   closed proof(a6_manifest)
      dead_time_distortion delay on duty  open bench(motor_article)  dObs 4.0A/us width 0.040us  debt about 0.27
      offset_drift add_out on i_a         open bench(motor_article)  dObs 1 width 0.060A  debt about 0.10
      regen_short premise(destructive)    dObs 1 width 0.030A  premise_debt about 0.05
    hil_debt about 0.42  gating_debt 0.37
bench_residuals:
  dead_time_distortion  bench(motor_article)
  offset_drift          bench(motor_article)
premises:
  regen_short  premise(destructive)  premise_debt about 0.05
latent_exceptions:
  none
open(fidelity):
  none
not verifying:
  test blink_smoke (no required test, evidence row or sim_obligations entry reads it)
totals
  hil_debt about 0.42  premise_debt about 0.05  gating_debt 0.37 (max_hil_debt 0.50)
  waivers 0 of 0  dep_waivers 0 of 0  retire_waivers 0 of 0  min_serials 3 (policy 3)
verdict  refuses release: R26343 residual_open_at_release (dead_time_distortion, offset_drift not in residuals_closed_except)
```

Arithmetic (CANON K35): `margin = 2.0A - 1.4A = 0.60A`; the two open bench terms contribute `4.0[A/us] * 0.040us = 0.16A` and `1 * 0.060A = 0.060A`, debts `0.16 / 0.60 = 0.267` (printed `about 0.27`) and `0.060 / 0.60 = 0.100` (printed `about 0.10`); the premise contributes `0.030 / 0.60 = 0.050`; `hil_debt = (0.16 + 0.060 + 0.030) / 0.60 = 0.417`, printed `about 0.42`; `gating_debt = hil_debt - premise_debt = 0.367`, printed `0.37`, under the envelope's `0.50`, so `R26342 gating_debt_exceeded` does not fire. The release is refused only because the two bench terms stay open and are not excepted; listing both in `residuals_closed_except` would need `policy { waivers: 2 }` (else `R26344 waiver_ceiling_exceeded`), and a bench run on the motor article that closes them leaves `gating_debt` 0.
