Up: [lithos](../00_README.md) | Prev: [10. Tools](../10_tools/README.md) | Next: [11.1 Principles](11_1_principles.md)

# 11. Tests, simulation, bench and conformance

Status: current

**In one paragraph.** A test is a first-class item in every lithos language, spelled one way: a `test` is a scenario (stimulus, world, latent variables, faults, seed) plus expectations stated as bands, plus the result levels it may run on. Result levels are three, family-wide: `sim`, `twin` and `bench` (CANON K12); below them the compiler, written `proof`, decides claims and the compiler-level tests. SIL, PIL and HIL are rungs of the same ladder, written `level/backend` (`sim/host`, `twin/target(<mcu>)`, `bench/rig(<name>)`). The same expectation runs at several levels and the results are compared, so a model is validated by the bench that it predicted, and a bench sheet is generated from the design it checks. Every result is a carry (`TestResult@2`, `Trace@1`), and a bench result carries chain of custody. No level upgrades a grade: `proved` comes only from the compiler, and `measured` only from a person or an instrument on real hardware. The ladder of a release is derived and printed by `lithos check --ladder` with its `hil_debt` (CANON K35). The chapter also specifies how the toolchain itself is tested: one conformance case per diagnostic code, parity suites against pinned oracles at 100 percent containment, the GPL simulator harness isolated in a test-only workspace, the golden-file policy, and eleven CI gates.

Three things are called "test", and they never share a rule: a `test` item (11.1 to 11.10, output `TestResult@2`), a conformance case (11.11, output pass or fail of the toolchain) and a parity suite (11.12, output a containment report).

New to test engineering? Read the `test` form in 11.2, the levels in 11.3, then the bench flow in 11.6; the latent variables and `world` of a scenario are in 11.4. Implementers of the toolchain start at 11.11.

| Section | File | What it fixes |
|---|---|---|
| 11.1 Principles | [11_1_principles.md](11_1_principles.md) | the ten rules every test, level and result obeys |
| 11.2 The `test` form and the expectation grammar | [11_2_test_form.md](11_2_test_form.md) | grammar, clauses, run length, expectation forms, verdict enum, examples per product |
| 11.3 Test levels | [11_3_test_levels.md](11_3_test_levels.md) | `sim`, `twin`, `bench`; the SIL/PIL/HIL ladder; twin forms; ordering, grading, serials; `TestResult@2` |
| 11.4 Scenario, world and fault vocabulary | [11_4_scenarios_worlds_faults.md](11_4_scenarios_worlds_faults.md) | `world`, `bind`, `suite`, rigs, the fault registry, property tests, coverage as obligations, goldens |
| 11.5 Co-simulation and signal ports | [11_5_cosimulation.md](11_5_cosimulation.md) | the master, ports, rates, loops, backends; the `T` code block |
| 11.6 Design for test and the bench flow | [11_6_bench_flow.md](11_6_bench_flow.md) | testpoints, the generated procedure, the runner, the bench ledger, dispositions, commissioning, inspection, HIL, end of line |
| 11.7 Producers | [11_7_producers.md](11_7_producers.md) | emulation, FEA, CFD postures; the validation loop; the certification stance |
| 11.8 CLI surface | [11_8_cli_surface.md](11_8_cli_surface.md) | the test and bench verbs with their tiers; verdict exit classes |
| 11.9 Decisions applied | [11_9_decisions_applied.md](11_9_decisions_applied.md) | every decided question of this chapter |
| 11.10 The derived ladder and its print | [11_10_ladder_print.md](11_10_ladder_print.md) | the `check --ladder` print format and the release refusals |
| 11.11 The conformance suite | [11_11_conformance_suite.md](11_11_conformance_suite.md) | case layout, `expect.toml` schema, runner rule, card mapping, non-conforming cards |
| 11.12 Parity suites | [11_12_parity_suites.md](11_12_parity_suites.md) | oracle table per product with pinned versions and gates |
| 11.13 Simulator harness and licence isolation | [11_13_harness_and_licence.md](11_13_harness_and_licence.md) | what `lithos-sim` owns; the GPL simavr workspace; the wire format |
| 11.14 Golden-file policy | [11_14_goldens.md](11_14_goldens.md) | design goldens and corpus goldens |
| 11.15 CI gates, fuzzing and mutation | [11_15_ci_gates.md](11_15_ci_gates.md) | the eleven gates |

Tiers in this chapter (product tiers v0 / v0.5 / later; the toolchain plan is [lithos 1.4](../01_overview/1_4_tiers.md)):

| v0 | v0.5 | later |
|---|---|---|
| the `test` form in every product; `lithos test --level sim` (`host`); `TestResult@2`, `Trace@1`; `sim` goldens; `lithos identify`; `check --ladder` and the release refusals; quartzite program mutation; the conformance suite, parity suites and CI gates | `twin` (emulators, PIL `target(<mcu>)`, `twin(model)`, `twin(impl)`), `cosim`, `coverage`, `impact`; the bench verbs (`plan`, `sheet`, `run`, `import`, `dispose`), shipping in toolchain 0.2; fault mutation; `test --suite`; the rig backend (HIL, toolchain 0.3); hematite inspection; the fluorite inspect gate; a bitstream `configure` step; the trace tag; `reproduce` (toolchain 0.2), `vary`, `diff --with` (toolchain 0.3) | field telemetry; sampling plans and lot verdicts; the tuning construct; a production ledger |

The chapter owns the `T` code block (11.5) and the release-ladder codes `R26342 gating_debt_exceeded`, `R26343 residual_open_at_release`, `R26344 waiver_ceiling_exceeded` (11.10). Shared rules are cited `CANON Kn` ([registry](../registry/CANON.md)).
