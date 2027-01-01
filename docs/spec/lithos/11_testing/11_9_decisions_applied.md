Up: [11. Testing](README.md) | Prev: [11.8 CLI surface](11_8_cli_surface.md) | Next: [11.10 The derived ladder and its print](11_10_ladder_print.md)

# 11.9 Decisions applied

Status: current

This chapter has no open item. Every question the base text left to a later decision is decided below, with the rule it became and a one-line rationale; the register is [DECISIONS](../../DECISIONS.md). Q ids are rows of that register; U-D ids are the umbrella decisions; L6-D ids are decisions made in this chapter. Result levels are `sim | twin | bench` (CANON K12, U-D70); the base list of five levels and the field level are retired.

| id | decision | rationale |
|---|---|---|
| Q6 | lithos ships the compliance pack schema only; rows are user-supplied | a shipped row set would need a legal read per standard |
| Q15 | bench ledger entries live in a separate artifact store keyed by hash; the repository holds the ledger-index line | keeps measured data out of the source tree (CANON K21) |
| Q19 | bare `twin` means `twin(model)`; `twin(impl)` is always written | the common firmware case stays short |
| Q23 | no provisioning in v0; the provisioning tool is v0.5 | no half-specified provisioning evidence |
| Q27 | the tuning construct is later; family 507 of the `T` block is reserved | waits for `lithos identify` to settle |
| Q28 | no sampling plans in v0; a bench result never closes a population claim (`T50206 sample_insufficient`) | a plan needs a lot model first |
| Q29 | no v0 bench step loads a bitstream; a `configure` step is v0.5 | needs the galena release flow of toolchain 0.2 |
| Q30 | field telemetry is not a level; cut, later (U-D70) | no field data path exists |
| Q34 | a lot is recorded in request and custody, never sampled over in v0 | per-serial counting is CANON K17 |
| Q35 | one operator key set per workspace; local or single-writer store only | the append protocol is safe only there |
| Q36 | ship `std.instruments` class defaults; a hand entry overrides | bench entry resolution needs defaults |
| Q37 | `--mutate faults` covers declared fault sites; `sample n` within one test; fault mutation v0.5 | bounded cost, no cross-lot inference |
| Q38 | `feldspar-stats` approved for v0 | `identify` is a v0 verb (U-D17) |
| Q39 | vendor vectors copied by hand with `source`; `spec_vectors` later | no provenance carry yet |
| Q40 | no `verifies` clause or trace tag in v0; subject path and ledger row are the trace; `#[trace]` v0.5 | smallest honest trace |
| Q41 | rig fixture term stated by hand; chamber limits declared, not checked; rig fidelity model later | no rig model in v0 |
| Q42 | no end-of-line or lot verdict; verdicts per serial and per test | no lot model |
| Q43 | nonconformance text plus dispositions; richer rework record v0.5 | v0 needs only exclusion with a reviewer |
| Q46 | one privilege level, no MPU model in v0 | no partitioning argument is claimed |
| Q53 | the release record names the bitstream as `H_bit` (U-D55) | release evidence for an FPGA image |
| Q75 | no on-chip debug surface; the `#line` and line-map half is replaced by N14-Q221 (no emitted C; DWARF line table from `LIR@1` spans) | build-time debug data adds no image byte |
| Q79 | a bench-only test no `sim` or `twin` backend runs is exempt from `T50201 level_order` | nothing cheaper can run first |
| Q80 | a key is retired by ending its `valid` range; the row is kept | old signatures still verify |
| Q83 | `T50207 twin_disagreement`, `T50209 rev_netlist_changed`, `T50210 site_unresolved` are `report` under `std.policy`; `T50209 rev_netlist_changed`, `T50210 site_unresolved` error at release | policy may raise any |
| Q84 | lithos takes no certification position; no qualification kit; line and branch percentages gate nothing | no unverifiable conformance claim |
| Q88 | no supply-chain or time authentication in v0 | each needs a key-distribution design |
| Q94 | no unit record in v0 | ship decision stays with the CM |
| Q113 | a dirty tree's record binds no revision | evidence for image hashes only |
| Q120 | production evidence shares the design ledger and keys in v0; production ledger later | one ledger, one join |
| Q126 | exit order 5>4>3>2>1>0; `fail(tool_defect(..))` class 3, other fails class 1 (U-D22) | a tamper signal is never hidden |
| Q130 | the `sim_obligations` entry kinds are normative per compiler and edition | one meaning of "no open entry" per edition |
| Q148 | retiring a unit from the sample is a disposition with a reason | no silent sample shrinking |
| Q156 | the retest limit counts per (serial, step, `step_key`) (N14-L8) | rework at one step keeps the count at others |
| Q167 | nonconformance via `bench run --nonconformance`, an import column, or `bench dispose`; a later finding names the entry in `about:` | signed entries stay immutable |
| Q178 | a ported C driver's equivalence argument stays outside lithos in v0 | no function-to-transaction map yet |
| Q186 | edge times are 30%..70%; E17 converts; E10 checks every I2C net | one stated convention |
| Q187 | `retest(reason: measurement_setup)` names the instrument and does not count; `refuted (retest pending)`; `bench run` exits 1 on a fail or inconclusive | scripts cannot read a failed lot as success |
| Q216 | an unsuperseded inconclusive entry neither passes nor blocks once a later passing entry exists | no permanent block |
| Q218 | `--level bench` without a rig is `T50202 level_not_satisfied` naming `bench run`/`bench import` (U-D50) | the rig backend is v0.5 |
| Q230 | the release record counts rows per grade and hand-entered entries | an assessor often holds only the record |
| Q235 | `require x: evidence test <product>:<subject>.<test>;` cites another product's test | `requires:` stays local |
| Q236 | a quartzite test may name `twin(impl)` of a galena block | ties firmware to the logic that ships |
| Q250 | an `expects` fixture passes when its slug is among the refusals | a fixture tests one rule |
| Q253 | first `--accept` captures; bench re-seal takes `--by`, `--because` | one verb; attributed bench changes |
| Q260 | `--pack` lists retests and exclusions per serial | the pack is the assessor's print |
| Q280 | a golden is keyed per (level, backend), compared at run 0 | backends differ legitimately |
| Q281 | golden expectations never count toward mutation verdicts | a golden fails on any change |
| Q282 | v0: suites read by `--mutate` and `coverage`; `--suite` v0.5, flags narrow only (`T10104 suite_flag_widens`) | no silent widening |
| Q283 | a golden's request covers design and image hashes | design changes list it as stale |
| Q284 | a golden's lock line records the hash only; the committer is the acceptor | no second custody channel |
| Q285 | `lithos show --goldens` | inheritors can audit goldens |
| Q286 | wrong dimension is the spine's dimension mismatch, no separate code | already refused everywhere |
| Q314 | bench-failure-to-test link waits for the v0.5 trace tag | one reference mechanism |
| Q318 | waivers cite no accepting record in v0 | same |
| Q336 | an `always` test is `sim`-level; `refines` rows are proved by producer carries outside levels | formal tools add no level |
| Q345 | a waiver records no approver; the committer is the reviewer of record | review lives in VCS |
| Q346 | no as-found read in v0; dump with the probe vendor tool before 2a | returns out of scope in v0 |
| Q355 | `--pack` shows the `entered_by_hand` mark | assessor sees it per entry |
| Q357 | the runner prints a next action per inconclusive cause | an operator must know what to do |
| Q361 | no `cal` date is `T50208 cal_expired`; wider declared accuracy records `inconclusive(uncertainty)` | uncalibrated readings never count |
| Q364 | one disposition verb `lithos bench dispose` | retests and nonconformances are both dispositions |
| Q365 | a stated CSV layout and `bench sheet --csv` | template cannot drift from layout |
| Q366 | `bench plan --rig`; ids resolve against the rig list; rig and instrument windows, earlier expiry wins | rig is part of custody |
| Q372 | prose says "required test" for a `requires: tests` entry | no clash with `require` |
| Q380 | a quartzite program's name is its workspace member name | one name for subject, paths and selectors |
| Q396 | `geometry` = assembly `self_hash` plus sha256 of each bound STEP file | shops can compare by hand |
| Q399 | `reproduce` is an evidence verb of toolchain 0.2; it refuses in release recipe step 0 (N14-L31 narrows Q399) | no new refusal |
| Q419 | ledger rows no bench step confirms are marked `facet_derived` in the pack | visible, not hidden |
| Q423 | runtime substrate = fixed core with the toolchain plus generated tables | reviewable once |
| Q428 | 2a is always EOL; EOL runs before CM programming | step 3 needs 2a |
| Q429 | `--lot` on `bench run`/`bench import`; no lot report in v0 | makes the key writable |
| Q430 | `requires: tests [bench(eol)]` names a test called `eol`; EOL membership is never a requirement | no new code or grammar |
| Q439 | the build report lists unreachable code; no refusal in v0 | no qualification inputs yet |
| Q440 | no objective map in v0 | no unverifiable claims |
| Q462 | no route for FEA or CFD to close a `hard_limit` claim | keeps the grade lattice honest |
| Q494 | `ramp(a -> b, over: t)` and `step(a -> b)` | direction explicit, no reversed interval |
| Q496 | `sim` is an implicit host test build, a reserved name, not a variant | no tax on the first test |
| Q498 | seed order: line, suite, `--seed`; a test drawing from the RNG with none is `R26612 seed_missing` | kernel reads no clock; deterministic tests need no seed |
| Q499 | under `--readonly` a changed verdict on an identical request is `fail(tool_defect(nondeterministic))`; no CI retries | enforces principle 7 |
| Q506 | template and fix-it are separate registry fields, lowercase, no closing period | rustc convention |
| Q537 | an anchored expectation whose anchor never fires prints `pass(noted)` vacuous | never a silent pass |
| Q583 | `lithos why <row> --pack` | one-row evidence slice |
| Q623 | failing results may be committed; `coverage` is a committed carry (U-D57) | keeps a baseline |
| Q627 | a bound exceeded is `fail(tool_defect(bound_exceeded))`, class 3 | tool-side by definition |
| Q628 | a failing test no requirement reads does not block; `check --ladder`, `impact` list it | reverse trace without a new verb |
| Q629 | release CI runs every listed backend; disagreement is a tool defect (U-D49) | one result per backend |
| Q656 | the EOL sheet is the sub-procedure `bench_procedure.eol`; check regenerates with the recorded flags | EOL results stay fresh |
| Q675 | suite fields `world`, `bind`, `runs` (a count), `cost`, `mutate` defined | no undefined fields |
| Q676 | suite levels a test lacks are reported as open pairs | never silently intersected |
| Q730 | coverage entries are addressed by source path; any build of one source closes them | the `sim` build is not a variant |
| Q731 | `lithos coverage` prints a summary and `--against <rev>` | QA can report |
| Q747 | a bench required test is met when one serial passes and no kept result for the image fails | a fail on another serial is never hidden |
| Q771 | a reset count is a bound of the run-length chain | one chain |
| Q774 | `lithos test` stops in source order then path order | defined first failure |
| Q779 | superseded by N14-L8: bench entries keyed per step by `step_key` (11.6) | -- |
| Q818 | a firmware-internal event is bench-observable only through a declared report channel | a rig capture alone proves nothing about firmware timing |
| L6-D1 | Verilator's own coverage output is not read in v0 | galena coverage is its obligation list |
| L6-D3 | the printed sheet carries the `.wc` band; the runner shows both | one band column on paper |
| L6-D4 | a modal frequency enters the uncertainty budget with its frequency resolution (1 / record length) | bench modal steps need a resolution term |
| L6-D5 | excluding a serial that holds an unsuperseded `fail` refuses at release unless a counted `assume(..)` names it | no failing evidence drops without a reviewer |
| L6-D6 | conformance format: `expect.toml` (not `expect.json`), directory rules, extra `[[refuse]]` entries, `emitter_stage`, report cases, three carry fixture forms | admits every card with the fewest changes |
| L6-D7 | oracle and tool versions pinned as of 2026-11-08 (11.12, 11.15) | parity needs fixed oracles |
| L6-D9 | a `bench_result` is a bench-level `TestResult@2`, not a separate kind | one result kind (CANON K8, fluorite 3.10) |
| L6-D10 | new code `T10104 suite_flag_widens` | Q282 needs a refusal |
| L6-D11 | new codes `R26342 gating_debt_exceeded`, `R26343 residual_open_at_release`, `R26344 waiver_ceiling_exceeded` | CANON K10, K35 refuse release without a code |
