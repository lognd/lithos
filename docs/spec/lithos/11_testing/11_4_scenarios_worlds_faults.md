Up: [11. Testing](README.md) | Prev: [11.3 Test levels](11_3_test_levels.md) | Next: [11.5 Co-simulation and signal ports](11_5_cosimulation.md)

# 11.4 Scenario, world and fault vocabulary

Status: current

Since 1.0: [17. Tests and the bring-up of a board](../../quartzite/1.0/17_tests_and_bringup.md) goes before this text.

The scenario grammar lives in regolith; every language binds its own nouns. Four declarations, each a typed hashable value usable in a carry's inputs:

| Declaration | Spelling | Content |
|---|---|---|
| `world name { }` | `latent temp_amb: degC = ou(mean: 24degC, sigma: 3degC, tau: 20min);` `latent sun: W/m2 = trace("data/sun.csv", sha256: "..");` `plant bed = dynamics(hematite:frame.bed.dynamics#fit=1);` `plant drive = plant(cuprite:esc_a.drive_a#fit=0);` | the truth, a hidden true process (statistics sense; not a latent defect, not latency): latent processes (`const(v)`, `ou(..)`, `norm(..)`, `uniform(..)`, `trace(..)`, `piecewise(..)`), correlations (`correlated(a, rho: ..)`), plants, each `plant <name> = <ctor>(<subject>#fit=<n>);` with `<ctor>` the CANON K8 row name of the carry read (`dynamics` for a `Dynamics@1`, `plant` for a `Plant@1`; no other constructor), read with a literal `#fit=` pin (`R26332 fit_unpinned`) |
| `bind name { }` | `bind bench_imu { board.u3: transducer(from: facet, noise: .declared, latent: world.rate); }` | transducer and actuator models attached to design objects; anything the facet does not declare is `not modelled: ..` in the result |
| `test` | 11.2 | one scenario |
| `suite name { }` | `scenarios: [..], world: w, bind: b, seed: 0x1d2c, runs: 3000, cost: [bcet, wcet], backends: [host, renode], levels: [sim, twin], mutate: faults` | a run set |

The suite fields (decision Q675):

| Field | Meaning |
|---|---|
| `scenarios: [..]` | the tests the suite runs, by name |
| `world: w` | the world applied to every listed test that names none of its own |
| `bind: b` | the binds applied to every listed test; a test `drive` on a bound port overrides the bind entry for that port (below) |
| `seed: s` | the suite seed: a test's own `seed` line wins, then this field, then `--seed` (11.2) |
| `runs: n` | a count: each (test, level, backend) runs `n` times with run index `0..n-1` under the counter-based RNG (11.5); `--runs n` has the same meaning |
| `cost: [bcet, wcet]` | the corners of every context's cost interval at which a `sim` or `twin` timing model is evaluated: `bcet` the best-case end, `wcet` the worst-case end; each run is repeated at each listed corner |
| `levels: [..]`, `backends: [..]` | the levels and backends run; a listed test whose `runs` lacks a suite level is reported as an open pair, never silently intersected (decision Q676) |
| `mutate: faults` | fault mutation (below); quartzite also takes `mutate: [limits, comparisons, constants] kill_min: <p>`, program mutation ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)); `mutate: faults` over a test with no `fault` clause is reported as an open pair (decision Q676) |

In v0 a suite is read by `lithos test --mutate <suite>` and by `lithos coverage`, and no verb runs a suite block as authored; the unit `lithos test [subject]` runs is the `test` (11.8). From v0.5 `lithos test --suite <name>` runs the block as authored, and each flag (`--seed`, `--runs`, `--level`, `--backend`) may narrow its field but never widen it: a widening flag is `T10104 suite_flag_widens` (decision Q282).

**Worlds and binds at bench.** At `sim` and `twin` the world generates every latent and every applicable `bind` attaches its models. At `bench` the article is real, so neither is generated unless a rig is present (11.6, HIL): a `bind` is not applied (the real transducer and supply stand in), a `plant` is the article itself, and a `world` latent is inert, printed in the result as `world bench_room: temp_amb, rate, vbat not generated at bench`. A latent a bench run would have to generate is `T50101 level_cannot_run` naming it: a test-local `latent` clause, a `drive` or `fault` whose value reads `world.<latent>`, or an `expect` conditioned on one; with a rig the `rig` backend generates it, and a test `drive` on the same port as the latent's `bind` source supplies it instead. A world latent the test never names (the example's `rate` and `vbat`, which only `bench_imu` consumes) therefore does not stop a test from running at bench, and `i2c_rise_on_bench` plans as sheet steps 12 and 13.

In toolchain 0.1 a `sim` or `twin` run generates `const`, `piecewise`, `trace` and `uniform` latents; a test whose run would draw a `norm`, `lognorm`, `trunc` or `ou` latent is `T50101 level_cannot_run` naming the latent, until the quantile member is in the profile.

**World plants and program pins.** When the tested program pins a plant
(`plant drive = cuprite:esc_a.drive_a#fit=0;`, quartzite s28), the world of a `sim` or `twin`
test of that program holds a `plant` line of the same subject and the same `#fit`; the local
names need not agree. A pin with no such world line has no model in the world:
`T50503 no_model` naming the pin. The run reads the world line; both read sites
enter `fidelity` as one `(subject, #fit, rate contract)` triple.

**What a world plant models.** A `Plant@1` is the world's model of: the claim behind each
`input .. from <unit>.<port>` binding, the ADC channel of each chain in `sense`, and the
counter timer on the nets of its `encoder` connector. Any other resource the program claims
needs its own model, or the test is `T50503 no_model`. Timers that only tick, the
watchdog and memory are modelled by the backend, never by the world.

**A world with no model of a claimed resource.** A test at `sim` or `twin` whose world has no model of a resource the program claims does not run and is not a pass: `T50503 no_model`; the release entry it would close stays `T50202 level_not_satisfied`.

**Rigs.** A rig and its instruments are declared in a `.scn` file beside `world` and `bind` (a `bind` attaches transducer and actuator models to design objects, 11.4):

```text
instrument dmm1: Dmm { model: "keysight 34465a", id: "MY5812", accuracy: { rel: 35e-6, abs: 0.6mV } source "datasheet table 4", cal: "2026-03-02", cal_interval: 365days, cal_cert: sha256:.. }

rig bench2 {
    injectors: [i2c_injector],           // fault injectors (testpoints with `inject:`, [cuprite 7.3](../../cuprite/7_3_board_model.md))
    captures: [scope, serial],
    instruments: [dmm1, scope1, psu1],   // scope1 and psu1 are declared like dmm1
    fixture: { contact_r: 0.02ohm..=0.08ohm },
    calibrated: "2026-09-01",
    cal_interval: 365days,
}
```

A rig's `instruments:` lists `instrument` names. A procedure selects its rig at planning: `lithos bench plan .. --rig <name>` writes the carry `bench_procedure.<rig>` ([lithos 2.4.4](../02_boundaries/2_4_interface_catalogue.md)), and a run of that procedure records the rig in its `---request` and custody; a procedure planned without `--rig` names no rig (decision Q366). The instrument id an operator types at a manual step resolves against the rig's `instruments:` list when the procedure names a rig, and against every declared `instrument` entry otherwise (an id that resolves to none is `T50301 custody_missing`). `T50208 cal_expired` judges each reading against both the instrument's `cal` window and the rig's own `calibrated` plus `cal_interval` window, and the earlier expiry wins (decision Q366). The rig's name enters the request hash and the chain of custody; a rig named on the command line or in a result with no `rig <name> { }` declaration is `T50213 rig_undeclared`. The fixture term (contact resistance, cable loss) enters the uncertainty budget of every reading taken through the rig (11.6). An environmental chamber is a rig whose instrument class is `chamber` (a class of the `std.instruments` package, decision Q36): its logged sensor supplies the world latent (temperature, humidity) as a measured value printed as an interval, entered through `lithos bench import` and marked `entered_by_hand` because no driver class reads it (11.6), so a test that names the latent runs at bench with the chamber and is `T50101 level_cannot_run` without it. A rig states its fixture term by hand, and a chamber limit is a declared range, not checked against the chamber; a modelled rig fidelity (what the rig cannot inject or capture, its bandwidth and jitter) and a fixture library are later (decision Q41).

**A test `drive` overrides a `bind` source.** When a test `drive`s a port that a suite `bind` also sources (`i2c_rise_on_bench` drives `j1.vin: 3.7Vdc` while `bench_imu` sources `board.j1.vin` from `world.vbat`), the test's drive replaces the whole bind entry for that port in that test, `r_series` included, and the result prints `override board.j1.vin: drive 3.7Vdc replaces bind bench_imu source(latent: world.vbat)`. The conditioned band (11.2, `over`) is derived over the interval the drive holds (3.69V..=3.71V), so the `twin` and `bench` results of one test are conditioned over the same interval and compared like for like; the bind still applies to every other test of the suite.

**The fault registry.** Faults are typed values from the regolith `FaultClass` registry, one row per site class, never booleans; activation is `at t`, `on transaction n`, `per transaction p`, `after n`, `during a..=b`, `for d`, `at <n>cycles`, `at <op>(n)`, where `at t`, `during a..=b` and `at <n>cycles` fix a time, `on transaction n` fires once on the n-th transaction of the site's bus, `at <op>(n)` fires once at the n-th call of an operation-counted site (`power_cut at flash.write(2)`; the operation analogue of `on transaction n`), `after n` first applies at the STOP of transaction n (once n transactions have completed, on an idle bus, before transaction n+1 can start; for an operation-counted site, at the end of operation n) and persists until a `for d` ends it, so a counted fault that must be transient is written `on transaction n` or `after n for d`, `per transaction p` fires on every p-th transaction and never ends; only the time-fixed forms (and `for d` after one) bound a run (11.2, Run length), the counted forms need a `duration` or a `within` from elsewhere; a `<n>cycles` quantity anywhere in a test (bound, fault width, activation) may be followed by `at <domain>`, which binds to the quantity, so a domain-qualified activation is written `at (120cycles at sys)`. Every fault has two events, readable by `expect` as test-local values: `<site>.<value>.start`, the instant the activation first applies the fault (for `per transaction p`, its first firing; for `after n`, the end of transaction n), and `<site>.<value>.release`, the instant the fault ends: a `for d` or `during a..=b` end, the end of a value's intrinsic duration (`glitch(width)`, `stretch(d)`, `break(d)`, `rail_droop(v, d)`; the earlier of the two if `for d` is also given), for `on transaction n` the end of that transaction, or for `at <op>(n)` the end of operation n unless the value has an intrinsic duration, which then applies (no release for a fault that never ends). The event name is the site plus the value's constructor head with no arguments (`board.btn0.glitch.start`, `i2c(board.u3.addr).nack.start`); two faults with the same site and constructor head in one test must each carry a label (`fault g1 = board.btn0: glitch(width: 40us) at 1ms; fault g2 = board.btn0: glitch(width: 40us) at 5ms;`, read as `g1.start`, `g2.release`), and an unlabelled duplicate is an error (`T20105 fault_unlabelled`). Faults on the same wire in one transaction obey a precedence rule: an electrical bus fault (`stuck_low`, `hang`, `short_to`) overrides a device-protocol fault (`nack`, `corrupt`, `stale`), which is not observable while the electrical fault holds, and coincidence is decided from the set of transactions each activation covers: `on transaction n` covers {n}, `after n` covers {n+1, n+2, ..} (it first applies at the STOP of transaction n, so it never acts on n itself; a `for d` bounds it only in time, so its upper end is treated as unbounded), `per transaction p` covers the multiples of p. A test whose electrical and device faults have transaction sets that definitely intersect (`fault i2c1.sda: stuck_low on transaction 3; fault i2c: nack after 2;`, `per transaction 2` against `on transaction 4`) is refused (`T20104 fault_ambiguous`), which stage 2 can decide statically; disjoint sets (`fault i2c1.sda: stuck_low after 2 for 20ms; fault i2c: nack(transaction: 2);`) are accepted. When the overlap depends on run-time timing stage 2 cannot know (a time-activated fault against a counted one), the test is accepted, the electrical fault overrides at run time, and the overridden fault is listed in the result's `overridden` field (a base field of `TestResult@2`, 11.3). A language registers its site classes here and nowhere else; the simulator and the bench rig read the same enum, and quartzite's `fault` statement lowers onto the same rows. A fault a site's model cannot represent is `T20101 fault_not_possible_here`.

| Site class | Owner | Fault values (excerpt) |
|---|---|---|
| i2c, spi, uart device and bus | cuprite facets, read by quartzite | `absent`, `nack` (optionally `nack(at: byte)`; bare `nack` refuses the address byte of the transaction), `stretch(d)`, `hang(.scl_low \| .sda_low, until)`, `stuck_low`, `corrupt(bits)`, `wrong_identity(v)`, `warm_reset`, `stale`, `stuck(ch, v)`, `arbitration_lost`, `glitch(at)`, `miso_stuck`, `bit_flip(rate)`, `framing(rate)`, `break(d)`, `baud_offset(pct)` |
| analog pin, net | cuprite | `open`, `short_to(rail \| ground)`, `stuck(v)`, `drift(rate)`, `gain_error(x)`, `saturate`, `parasitic(c: ..)` |
| power, clock | cuprite | `rail_droop(v, d)`, `brownout`, `power_cut`, `crystal_fail`, `clock_drift(ppm)`, `inrush_limit` |
| rtl signal, crossing (an `async(..)` input port of the galena top is an rtl signal site; a board pin wired to it, such as `board.btn0`, is addressed as that port) | galena | `glitch(width)` (a logic pulse on the signal, the inverse of its driven value for `width`, galena 6.9; not a supply glitch), `stuck(v)`, `bit_flip(at)`, `metastable(settle: d)`, `reset_skew(d)`, `clock_stop(d)` |
| mcu | quartzite | `reset(cause)`, `stack_overflow`, `flash_ecc(addr)`, `interrupt_storm(vector, rate)` |
| actuator | quartzite (control side), cuprite (electrical side) | quartzite: `stall`, `slew_limit(r)`, `encoder_loss(ch)`, `encoder_noise(rate)`, `brake_fail`; cuprite: `disconnect`, `overcurrent(i)`, `winding_short`, `back_emf(v)` |
| mechanical | hematite | `preload_loss(pct)`, `bolt_missing(id)`, `crack(feature, len)`, `thermal_offset(K)`, `misalignment(pose)` |
| fluid, thermal | fluorite | `blockage(element, pct)`, `leak(node, rate)`, `pump_degraded(pct)`, `fouling(hx, r)`, `sensor_offset(node, K)`, `valve_stuck(pos)` |

A fluorite pump trip or supply loss is not a fault class: it is a declared state, reached by `drive p1.speed: step(2900rpm -> 0rpm)` (a bench needs a contactor or VFD on the pump supply, listed in `test_access`), and its `holds_for` is observed at the `cool` node over the hold ([fluorite 3.6](../../fluorite/FLUORITE_SPEC.md), 3.8).

A fault class a facet declares is an obligation: every (site, class) pair must be exercised by some run at `sim` or `twin` (the `sim_obligations` entry), or waived. A failing run is shrunk (activation bisect, fault-set delta, magnitude bisect) into a `counterexample` carry replayed first in every later run of that test. Mutation of faults is the inverse: a `suite` with `mutate: faults` drops each injected fault in turn and requires that at least one expectation then fails; a fault no expectation notices is reported `undetected_fault`, so the suite's sensitivity to each declared fault is tested. A golden expectation fails on any trace change, so golden expectations never count toward the mutation verdict; detection is reported per non-golden expectation (decision Q281). `--mutate faults` covers declared fault sites only, and `sample n` draws within one test, never across lots (decision Q37); fault mutation ships with the evidence verbs (v0.5). Mutation of the design itself is quartzite's program mutation (`mutate: [limits, comparisons, constants] kill_min: <p>`; a surviving mutant is `Q18208 mutant_survived`), v0 ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)).

**Property and fuzz tests.** `test name forall x: Domain { }` quantifies the body over a domain: `forall x: int<0..=1000>` is exhaustive under 2^20 points and the result states `coverage: exhaustive(<n>)` (a sampled domain states `coverage: sampled(<k>, seed)`); `forall v: 3.0V..=4.2V sample 500` samples with the kernel RNG (a sampled domain draws from the RNG, so the test needs a seed, `R26612 seed_missing`); `forall m: power_mode` enumerates. The block form `forall x in d { expect .. }` ([quartzite s25](../../quartzite/04_execution_model/s25_persistent_storage.md)) is the same quantifier scoped to the expectations it encloses, used when the domain is a generator the body names (`sim.power_cuts([boot, swapping, reverting], inside: [erase, write], depth: 2)`). A failing point is shrunk and recorded as the witness. `anytime fn` and `pure fn` contracts are property tests by default over their declared input intervals.

```quartzite
world bench_room {
    latent temp_amb: degC = ou(mean: 24degC, sigma: 2degC, tau: 20min);
    latent rate: [rad/s] in frame.base = piecewise(at: [0s, 2s, 6s], value: [0[rad/s], 0.5[rad/s], 0[rad/s]]);
    latent vbat: V = ramp(4.1V -> 3.4V, over: 10s);  // falling (decision Q494)
}

bind bench_imu {
    board.u3: transducer(from: facet, latent: world.rate, noise: .declared);     // rate -> IMU counts
    board.j1.vin: source(latent: world.vbat, r_series: 50mohm +/- 10%);
}

suite nightly {
    scenarios: [imu_init_retries, imu_hang_recovers, bus_clear_on_bench, no_brick, i2c_rise_on_bench],
    world: bench_room,
    bind: bench_imu,
    seed: 0x1d2c,
    runs: 3000,
    cost: [bcet, wcet],
    levels: [sim, twin],
    backends: [host, renode],
    mutate: faults,
}
```

In v0 this block is read by `lithos test --mutate nightly` and by `lithos coverage`; from v0.5 `lithos test --suite nightly` runs it as authored (decision Q282). `levels: [sim, twin]` against `bus_clear_on_bench` (`runs [twin, bench]`) and `no_brick` (`runs [sim]`) reports the pairs (`bus_clear_on_bench`, `sim`) and (`no_brick`, `twin`) as open, never silently dropped (decision Q676). A golden a listed test reads is keyed per level and backend (11.14), so `host` and `renode` each compare against their own golden (decision Q280).

**Coverage as obligations.** Each compiler emits `sim_obligations` for its subject: the list of things a run at `sim` or `twin` must exercise. `lithos coverage` reports each `covered(test, level)`, `waived(because)` or `open`; an `open` entry in a release variant blocks the build (`T50501 sim_obligation_open`). A crossing or reset-group entry is `covered` only by a run in which the fault changed at least one first-stage sample of that crossing and the test holds an expectation on a signal in its fan-out; otherwise it stays `open` with the note `fault_without_effect` (decision N14-L56). A waiver binds to one entry's address, `assume(sim_obligation: board.u3.hang, because: "..", expires: "..")`, never to the code, and is counted. The `sim_obligations` list is a compiler output, so it is bound to the compiler version that computed it: a `[toolchain]` bump stales the carry like any compiler output ([lithos 10.2](../10_tools/10_2_magnetite.md)), and the relock diff is where entries appear or disappear. The table below is normative per compiler: the entry kinds of a language change only with an edition, never with a toolchain bump inside one, so two toolchain versions of one edition give one source the same meaning of "no open entry" (decision Q130). An entry's address is its source path (the error arm, mode edge, (part, fault class) pair or net it names), which is the same in every build of one source; the release reads the `sim_obligations` of the release variant's build report, and a `covered(test, level)` recorded on any build of the same source, the implicit `sim` build included (11.3), closes the release entry with the same address (decision Q730). `coverage` is a committed carry, and `T50501 sim_obligation_open` reads the carry; the `lithos coverage` report is a view of it (decision Q623, U-D57).

| Language | Obligation entries | Why the compiler knows them |
|---|---|---|
| quartzite | every handler (`orelse`, `catch`, `try`) and every error-set member a call can return; every fault class routed through the supervision ([quartzite s23](../../quartzite/04_execution_model/s23_errors_optionals_cleanup_panics/00_23_errors_optionals_cleanup_panics.md); `.task_error`); every mode edge; every `assume(..)` naming a model or world fact; every proved bound (reports observed maximum and observed/proved ratio); every (part, fault class) pair on every bus ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)) | the error sets, the `watchdog` line, the mode graph, the netlist and the bound table are in the build report |
| galena | one entry per model action, `covered(m.action)` ([galena 6.4](../../galena/6_4_model_and_impl.md), Generated coverage); every `match` arm of every `state` enum; every crossing whose output has a reader with `glitch` and `metastable` (a crossing nothing reads, such as the reset synchronizer of a declared domain that holds no other register, has no entry and is listed `unloaded` in the Crossings section, galena 6.9); every `fifo` `on_full` arm; every `reset_group` with `reset_skew`; every `assumed(domain_crossing)` | the model, the FSM table, the crossing list and the arrow graph are elaborated |
| cuprite | every external pin with `open` and `short_to`; every pull with `open`; every `power_mode`; every `require .. evidence` row; every testpoint touched by at least one bench step | the netlist, the mode set and `test_access` are total |
| hematite | every `load_case` in `boundary`; every `check` with a producer evidence row; every fitted parameter (`identify`) with a held-out validation | the `boundary` record and the producer list |
| fluorite | every `boundary.states` member; every element fault class; every correlation used near its validity edge (a Reynolds interval within 10% of the transition) | the network, the state set and the correlation ranges |

A galena action no test fires is `G70102 action_uncovered`; its entry resolves `unproved: missing_evidence` and is waivable only by a counted waiver. A bound never approached (observed/proved below 0.3 over the runs) is printed as pessimism; a bound exceeded is a compiler, profile or facet defect, never a design failure: the run's verdict is `fail(tool_defect(bound_exceeded))`, exit class 3 (decision Q627). A member of an error set no run can provoke is reported for removal from the type.

**Regression goldens.** `expect name: obs golden "traces/uart_boot.gld";` compares against a locked `Trace@1` carry (locked: pinned by hash in `lithos.lock`, [lithos 10.1](../10_tools/10_1_lithos_cli.md)), aligned on the test's time origin, exactly for a digital observable and within the observable's `.wc` band (or the stated `within tol`) for an analog one; a difference is `fail(witness)` whose witness is the first differing sample. The string names the golden; the carry is keyed per (level, backend) by its `Trace@1` id, compared only at the run index 0 of the test's seed, and its request is the test's `TestResult@2` request slice (design and image hashes and seed included), so a design change lists the golden as stale under `lithos derive --stale` and `lithos test` reports a stale golden apart from a failure (decisions Q280, Q283). The first `lithos test --accept <test.expect>` on a test with no golden captures and locks one after printing the trace; later ones relock after printing the semantic diff, so a `sim` or `twin` golden changes only through `--accept`, and the change shows in the `lithos.lock` diff (decision Q253). A golden captured at bench is a sealed `measured` carry, never locked: `--accept` re-seals it under the accepting operator's key and takes `--by` and `--because` as `seal` does, writing a custody record (decision Q253). `lithos show --goldens` lists every golden with its level, backend, lock or seal line and, for a bench golden, who accepted it (decision Q285). The policy that governs goldens across the toolchain is 11.14.

