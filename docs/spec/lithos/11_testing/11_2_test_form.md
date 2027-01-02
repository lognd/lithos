Up: [11. Testing](README.md) | Prev: [11.1 Principles](11_1_principles.md) | Next: [11.3 Test levels](11_3_test_levels.md)

# 11.2 The `test` form and the expectation grammar

Status: current

Since 1.0: [17. Tests and the bring-up of a board](../../quartzite/1.0/17_tests_and_bringup.md) goes before this text.

```
probe name: event;                   // a file item, before the tests that read it: what an expect may observe (quartzite s28, Probes)
test name [for subject] [runs [levels]] [forall x: Domain] [expects slug] [skip assumed(..)] {
    world w;                         // optional: a named world (11.4)
    duration d;                      // for time-domain tests
    seed s;                          // optional; else the suite seed, else --seed (R26612 seed_missing when the test draws from the kernel RNG with none)
    drive  port: stimulus;           // typed stimulus on a declared port
    latent name: Q = process;        // scenario-local latent
    fault  site: value activation;   // fault injection (11.4)
    let x = ...;                     // ordinary bindings, fakes
    var f = fake.i2c(..) { .. };     // quartzite: a mutable binding, such as a fake whose state the test reads (`f.done()`)
    const y = derived ..;            // a producer result the test compares against
    forall x in domain { .. }        // a quantified block of expectations (11.4)
    expect name: expectation;        // one or more
}
```

| Clause | Meaning | Rule |
|---|---|---|
| `for subject` | the design under test when it is not the enclosing file (`for cuprite:sensor_board@b`, `for p` for an instance) | default: the enclosing program, design, board, assembly or system; under `for p` the instance is run alone (its bindings in the enclosing design are not part of the run) and `drive` and `expect` names are relative to it (`drive regs.ctrl.enable: ..`, `expect off: model.running == ..`) |
| `runs [sim, twin(model), twin(impl), bench]` | the result levels the test may run on (11.3; CANON K12: `sim`, `twin`, `bench` and nothing else; `twin(impl)` simulates the design's own implementation, not a twin of a fielded unit); `bench(eol)` is `bench` plus membership of the end-of-line sheet (11.6, End of line test); in a release variant's `requires: tests [bench(..)]` the parentheses list test names, so `requires: tests [bench(eol)]` names the test called `eol`, and end-of-line membership is never a release requirement (decision Q430) | default: `[sim]`; `proof` and `field` are not result levels (`proof` is the compiler, `field` is cut) and are `T50101 level_cannot_run` naming the word; a result level the test cannot run on (a `fault` with no injector in the `test_access` carry, which is `T50101 level_cannot_run` here as the plan-side refusal, while `C52001 injector_missing` is the board-side ERC on a planned bench step (11.6), a test-local `latent`, or a `world` latent the test names, at `bench` with no rig) is `T50101 level_cannot_run` naming the clause; a test is never planned at a test level for a subset of its faults or expectations (11.4, Worlds and binds at bench) |
| `forall x: Domain`, `forall x in d { }` | a property test: the body, or the block, is quantified over the domain (11.4) | `over` as a claim quantifier never appears in a `test` header (on an `expect` it is the case-point selector of 11.2); `forall` never appears on a `require` ([lithos 3.6](../03_syntax/3_6_shared_forms.md)) |
| `expects slug` | a refusal fixture (a negative test, unrelated to a rig's `fixture:` term in 11.4, Rigs, and to the conformance cases of 11.11: a body written to be refused; the test passes when the compiler refuses it with the named slug, and fails when the body compiles; not the fault mutation of `--mutate faults`, 11.8): the body must be refused with the registered slug; the fixture passes when the named slug is among the body's refusals, and the other refusals are reported, never failed (decision Q250) | decided by the compiler, never at a result level: it takes no `runs` clause (one written is `T50101 level_cannot_run`), and its outcome is a record of the `check` stream, never a `TestResult@2` (CANON K12); doc examples (11.3) are the other compiler-decided tests; every ERC and lint rule ships one |
| `skip assumed(slug, because: "..", expires: "..")` | a counted waiver ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)); `skip` alone is `T10101 skip_without_waiver`; `assumed(..)` here is the clause form of a waiver, a suffix on the fact it relaxes, and the `assume(..)` written as its own statement later in this chapter is the statement form; both count the same, and both are defined in [lithos 3.6](../03_syntax/3_6_shared_forms.md) (the Statement waiver and Clause waiver rows) | |
| `drive port: stimulus` | a constant value (`3.7Vdc`: a quantity of the port's dimension and kind, held for the run), `seq(..)`, `step(a -> b[, at: t])`, `ramp(a -> b, over: t)` (one endpoint spelling for both, direction explicit, so a falling ramp is never a reversed interval; decision Q494), `sine(..)`, `trace("file", sha256: "..")`, a `signal` carry, a proto wave of an applied transaction (`Apb3.write(0x400, 1).wave`; a bare wave with argument-bound lanes is `T20103 wave_args_unbound`) | the port, face or field is a declared member of the subject (11.5); the stimulus type must match the port type on the spine |
| `fault [label =] site: value activation` | typed fault from the site's class enum (11.4); the label is required only to tell two faults of the same site and constructor head apart (an unlabelled duplicate is `T20105 fault_unlabelled`); quartzite writes the same clause, one statement per fault ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)) | a value the site's model cannot represent is `T20101 fault_not_possible_here` |
| `expect name: ..` | named expectation; the name is the report row | an unnamed `expect` is `T10102 expect_without_name` with the fix-it (`write expect name: ..`; the `T10102 expect_without_name` row of 11.5, The `T` block) |

**Run length.** A temporal test is one with a temporal expectation (`always`, `never`, `eventually`, `until`, an anchored `eventually (P) within d after ev`, `count(..)`, a galena cycle bound `obs == v within d` or `transfers(face) == seq(..) within d`) or a `drive` that never ends (a constant level, a periodic `sine`). Its run ends at the first of these that applies: the test's `duration d`; else the largest `within` bound of its expectations (a galena cycle bound as [galena 6.9](../../galena/6_9_build_report_and_ledger.md) states; an anchored `within d after ev` bounds the run at the anchor's occurrence plus `d`, and an anchor that is a fault from a counted activation has no time of its own and bounds nothing, so a test whose only bound is such an anchor states a `duration`); else the end of its last finite stimulus (a `seq`, `step`, `ramp .. over`, `impulse`, `trace`, an applied proto wave) or time-bounded fault activation (`at t`, `at t for d`, `during a..=b`, `at <n>cycles`); a reset count (`within n resets`) is a bound of the same chain and ends the run at the n-th reset plus the boot bound the build report prints (decision Q771). A constant `drive` level, a periodic `sine` and a transaction-counted or periodic activation (`on transaction n`, `after n` with or without `for d`, `per transaction p`, 11.4) and an operation-counted one (`at <op>(n)`) bound nothing, because no clock says when the n-th transaction comes. A temporal test none of which applies is `T10103 duration_missing`. A test with no temporal expectation and no endless drive is a body test: a static or one-shot check (a bench reading such as `slot_gap_assembles`, a `forall` over a finite generator, an `expects` fixture, a call bounded by `within` on a `let`, a `wave matches` over the transactions the body performs, `reaches(..) within n resets`, `never reaches(..) within n resets`) runs to the completion of its body and has no run length to state, so `T10103 duration_missing` never applies to it; a `within n resets` run ends at the n-th reset plus the boot bound the build report prints (from the `verify_signature` budget, its period and the slot size, twice that after a swap; [quartzite s25](../../quartzite/04_execution_model/s25_persistent_storage.md)), which is when `reaches(..)` and `never reaches(..)` are decided. A test that holds both kinds, such as `no_brick` (11.2, quartzite), whose `count(..)` is a temporal expectation beside two `within 3 resets` ones, takes its run length from the temporal chain, in which the reset count is the largest bound: the run ends at the third reset plus the printed boot bound (decision Q771). Ending at the end of the stimulus suits only a test whose expectations read during the stimulus: a test that reads the response after a finite stimulus (`lug_first_mode` rings down after its impulse, `cool_board_dp_flow_test` settles after its ramp) states a `duration`. `R26615 expect_unbounded` is the narrower expectation-level rule: a temporal `eventually` or `until` with no `within` and no `duration`; a test can satisfy `T10103 duration_missing` through a finite stimulus and still draw `R26615 expect_unbounded` on such an expectation. An anchored expectation whose anchor never occurs in the run (an `always` or `within d after ev` or a windowed `count(..)` whose `ev` never fires) passes vacuously and prints `pass(noted)` with the note `vacuous: anchor <ev> never fired`; it never grades a claim above what the run showed, and `count(ev) in 1..=n` is the guard that makes the anchor required (decision Q537).

Expectations are typed observables under a band or a temporal operator:

| Form | Meaning | Verdict rule |
|---|---|---|
| `expect name: obs within a..=b;` | the observed value (the reading, itself an interval from resolution and quantization; `observed` names the reading, while `measured(..)` is a posture, chapter 4) lies inside the band | `pass`; `fail(witness)`; `inconclusive(uncertainty)` when the observed interval straddles an end |
| `expect name: obs <= x;`, `>=`, `==` (bits, bools and enums only) | one-sided or exact bound | same |
| `expect name: obs conforms y;` | the observed value lies inside `y.wc` (`y` is a `Band` from the design, else `T20102 conforms_needs_band`; an in-band test, not a claim of conformance to a standard); inside `y.wc` but outside `y.stat(3sigma)` is `pass(noted)` | outside `y.wc` is `fail(model_fault)` and refutes the claim `y` feeds (11.7) |
| `expect name: obs conforms y over <case point>;` | `y` is a design band indexed by a case axis (`over power_mode.run`); `over` selects the band's value at that case point and does not quantify: the test runs once, never once per member | the case point must be established by the run: the subject binds firmware (`for quartzite:sensor_fw`, whose declared mode at the point of the observation is the case point; a subject with no firmware, such as a fluorite loop, establishes it by a named state whose defining element values the test's `drive` holds at the observation, e.g. `over boundary.states.full` after a ramp that ends at full throttle), else `T50103 case_point_unestablished` (a board-only subject cannot reach `power_mode.sleep`); the verdict is that of `conforms` against the selected band. Bench conditions for this form (the supply-conditioned band and the mode witness): 11.6, Rules of the procedure. |
| `expect name: obs conforms y at stat(k sigma);` | the same against the statistical band; graded only | never a model fault; the row prints both bands |
| `expect name: always P;`, `never P;` | over the duration | `fail(witness: t)` |
| `expect name: (P) after d;` | a settling window: `P` holds at every observation from `d` after the run's time origin to the end of the run (`(abs(i_dq.d - refs.id) <= 0.5A) after 3ms`; `P` is parenthesized because `after` is a comparison operator and comparisons do not chain, `R10206 comparison_chained`; [lithos 14.5.4](../14_implementation_plan/14_5_first_vertical_slice.md)); the same as `always P` restricted to `[d, end]`; `d` must be shorter than the run length (11.2, Run length), else `incomplete(duration)`; to anchor the window on an event instead of the origin write `always (P) within d after ev;` (the anchored window of the temporal row below) | `fail(witness: t)`, `incomplete(duration)` |
| `expect name: eventually (P) within d;`, `eventually (P) within d [at <domain>] after ev;`, `P until Q;` | temporal; the operand of `always`, `never` and `eventually` is one postfix expression or a parenthesized one (`never (npsh_margin(p1) < 1.0m)`), because a temporal word applies to the whole implication to its right (3.2 Precedence) and `never (npsh_margin(p1) < 1.0m)` keeps its parentheses for the comparison; the window follows the operand, as in the `count(..)` row | `fail(witness)`, `incomplete(duration)` |
| `expect name: count(ev) in a..=b [within d [after anchor]];` | event count over the run; with `within d after anchor` the count covers only the window `[anchor, anchor + d]` (the anchor is a fault edge such as `i2c1.sda.stuck_low.start` or `.release`, defined in 11.4, or an event of the design), so traffic before the fault is not counted; galena: the run is bounded by `within d` or by the runner's run length ([galena 6.9](../../galena/6_9_build_report_and_ledger.md), Tests) | |
| `expect name: p(P) <= x at confidence c;` | probabilistic, over the suite's runs | `incomplete(needs_runs(n))` when fewer runs than the bound needs; `T50504 p_claim_inexact_variates` when the world uses midpoint variates ([lithos 10.3](../10_tools/10_3_lithos_sim.md)) |
| `expect name: obs == v within d;` | galena: equality within a cycle bound; `d` may be followed by `at <domain>` (`within 4cycles at sys`) when the subject has several domains | `d` carries `cycles`; the domain qualifier is read only after a `cycles` quantity (a bound, a fault width or an activation), so it does not collide with the posture `at stat(k sigma)` of `conforms` |
| `expect name: transfers(face) == seq(..) within d;` | galena: the payloads of the completed transfers on a proto port, in order, equal the sequence | `d` carries `cycles`; `face` is a port of the subject whose proto declares a `transfer`; driving such a port with `seq(v..)` offers each payload in order, holds it until the transfer completes, then offers the next, and an undriven consumer side is always ready ([galena 6.9](../../galena/6_9_build_report_and_ledger.md), Tests) |
| `expect name: face.wave matches P.wave;` | a captured port wave follows a proto transaction ([lithos 3.6](../03_syntax/3_6_shared_forms.md), Protocols) | `fail(witness)` at the first diverging cycle or transaction |
| `expect name: reaches(state) within n resets;` | quartzite: the program reaches a declared state | `fail(witness)` with the cut or fault that prevented it |
| `expect name: never reaches(state) within n resets;` | quartzite: no run reaches the declared state within `n` resets | `fail(witness)` with the cut or fault that reached it |
| `expect name: obs golden "file.gld" [within tol];` | the observable's trace equals a stored `Trace` carry, aligned on the test's time origin; exact for a digital observable, the observable's `.wc` band (or `tol`) for an analog one (Regression goldens, 11.4; golden policy, 11.14) | `fail(witness)` at the first differing sample |

Rules: an observable has a spine type; a band's unit, kind, domain and frame must match (the kernel kind and frame codes `R25301 kind_mismatch` to `R25312 impedance_band_mismatch`, [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)); a bare number is `R25201 dimensionless_literal`. `within` on an expectation takes a time or cycle quantity; `within a..=b` takes an interval of the observable's type. An expectation on an observable the chosen test level cannot observe is `T50102 unobservable_at_level` (for example an internal `static` at `bench` with no `report` channel); in quartzite an `expect` reads only declared probes and test-local values (`Q18212 expect_inside_program`, [quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)); the fault-edge events of 11.4 (`<site>.<value>.start`, `.release`) count as test-local values and are readable. A `require` inside a test body is refused: a test states `expect`, never a proof claim. Verdicts are the one enum of [lithos 4.9](../04_regolith/4_9_kernel_libraries.md): `pass`, `pass(noted)`, `fail(witness)`, `fail(model_fault)`, `fail(tool_defect(<reason>))` (reasons `nondeterministic`, `backend_disagreement`, `bound_exceeded`, `hung`; decisions Q126, Q627), `inconclusive(uncertainty | mode | ambient)`, `incomplete(duration | needs_runs(n) | rate | unmodelled_access)`, `blocked(by(step) | locked(level) | unreachable | uncalibrated | as_found | programmed)`; `blocked` means the step or session did not run, and it closes nothing, so a `requires: tests [..]` entry it would have filled stays open. A test references the design's claims and bands; it never restates a `require` or writes a derived band as a literal. In `obs conforms y` where `obs` and `y` spell the same design quantity (`sda1.rise_time conforms sda1.rise_time`), the left name is the test level's observation (measured at bench, simulated at twin) and the right name is the design `Band` of that quantity; a band literal is legal only for a quantity that has no design band.

## quartzite

The first test, `blink_toggles`, checks Blinky: the `blink` task of [quartzite s01](../../quartzite/01_core_language/s01_a_complete_program/00_intro.md) and its `run` line, under s01's `runtime`, `unused pins` and `let cause` lines, its `policy` line with `startup.identity: unchecked assumed(because: "..", expires: "..")` in place of `check` (the 7.19 board has no `identity:` line, cuprite 7.3; this waiver is the one `waivers: 1` counts), and a `watchdog` line that watches `blink` alone (s01's other tasks read nets the 7.19 board lacks, such as `board.buzzer`). The `sim` level needs no hardware: it runs on the `host` backend of lithos-sim ([lithos 10.3](../10_tools/10_3_lithos_sim.md)); this is the first test to write (11.3). The example workspace has the cuprite 7.19 sensor board as a member, and the `use` line names it; in a workspace whose board member has another name the line names that board (a name with no member is `R20201 name_unresolved`). In `for blinky`, `blinky` names the program under test: a quartzite program's name is its workspace member name in `lithos.toml`, which is also the program segment of its derived paths and test selectors (decision Q380).

```quartzite
use cuprite:sensor_board@b.board_netlist as board;   // the 7.19 board (a member of this workspace)
probe led_rises: board.led.rose();                   // one rising edge per 1s: blink toggles every 500ms

test blink_toggles for blinky runs [sim] {
    duration 2s;
    expect toggles: count(led_rises) in 2..=3;        // 2 or 3 rises: the band holds for either first-run phase of an every-p task (quartzite s20)
}

probe scl_pulses: board.i2c1.scl.rose();              // rising edges of scl1: one pulse is one rising edge
probe imu_latency: latency(board.i2c1.start -> sampler.imu_ready);

test imu_init_retries runs [sim] {
    var i2c = fake.i2c(strict, follows: Bno055.init) {
        fault i2c: nack(transaction: 2);
    };
    let r = imu_init(&mut i2c) within 50ms; // &mut: pass the fake bus to imu_init for this one call; the test keeps it ([quartzite s19](../../quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md))
    expect ready: r.ok();
    expect bus_trace: i2c.wave matches Bno055.init.wave;
    i2c.done();
}

test imu_hang_recovers for sensor_fw runs [sim, twin] {      // not bench: the latency probe has no declared bench report channel (decision Q818)
    world bench_room;
    duration 10s;
    fault i2c1.sda: stuck_low after 2 for 20ms;     // the stuck bus is released after 20ms; one fault drives both expectations
    expect bus_cleared: count(scl_pulses) in 9..=27 within 20ms after i2c1.sda.stuck_low.start;   // the bus-clear pulses inside the hold window only, read on a probe; band and driver assumptions in 11.6, step 14
    expect serviced: eventually (imu_latency <= 5ms) within 2s;        // the IMU interrupt is served again
}

test bus_clear_on_bench for sensor_fw runs [twin, bench] {   // the bench-capable part of imu_hang_recovers: one fault with an injector, one expectation on a probe
    duration 1s;
    fault i2c1.sda: stuck_low after 2 for 20ms;
    expect bus_cleared: count(scl_pulses) in 9..=27 within 20ms after i2c1.sda.stuck_low.start;   // same window and band as imu_hang_recovers
}

test no_brick runs [sim] {
    forall cut in sim.power_cuts([boot, swapping, reverting], inside: [erase, write], depth: 2) {
        expect launched: reaches(launch) within 3 resets;
        expect no_safe_hold: never reaches(safe_hold) within 3 resets;
        expect once: count(revert_reqs) in 0..=1;
    }
}
```

`imu_hang_recovers` is not planned at `bench`: its `serviced` expectation (which, with the released bus, shows that service resumes after the hold) reads `imu_latency`, a firmware-internal event, and a firmware-internal event is observable at `bench` only through a report channel the test declares (`report board.swo`), never through a rig capture alone (decision Q818), so without one it is `T50101 level_cannot_run` and `T50102 unobservable_at_level`, and a bench result never covers a subset of a test, so the bench part is its own test, `bus_clear_on_bench`, which states the one fault and the one expectation the board can inject and read. A strict fake generated `follows:` a proto transaction answers as the part would and fails on any transaction outside it; forgetting `done()` is `Q18204 test_strict_fake_not_done`. A probe the board cannot expose is `Q18210 channel_unexposed`; a release-variant test reading a probe compiled out of release is `Q18211 probe_compiled_out` ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)), which covers only probes with a firmware endpoint: `scl_pulses`, a board-net edge, is observed by the twin or the scope, costs nothing and is never compiled out, while `imu_latency` (endpoint `sampler.imu_ready`) must be listed in the budget's `probes`. `no_brick` is graded `simulated`, never proved: `sim.power_cuts(modes, inside: ops, depth: n)` enumerates power cuts during the flash operations of the listed modes of one image (the bootloader's `boot`, `swapping` and `reverting` here, every bootloader mode that writes flash; the application image's writes are not covered, [quartzite s25](../../quartzite/04_execution_model/s25_persistent_storage.md)). `reaches(launch)` names the exit to the application; `reaches(boot)` would hold vacuously, because `boot` is the entry mode of every reset. Without `inside:` a cut falls before and after every flash erase and write, between operations only; `inside:` takes a list drawn from `erase` and `write` and adds a cut part-way through every operation of the named kinds, so a half-erased sector and a torn page are both reached; on a part whose facet states `flash_ecc: trap` ([cuprite 7.3](../../cuprite/7_3_board_model.md)) a torn page reads as an ECC fault. `depth: n` (default 1) enumerates every ordered n-tuple of cut points, each later cut drawn from the run the earlier cut resumes; with `depth: 2` `no_brick` expects `launch` within three resets (one per cut and one more) and its run ends at the third reset plus the printed boot bound (Run length, above), and `expect once` holds the run to at most one `.revert_req`, counted through the probe `revert_reqs` ([quartzite s25](../../quartzite/04_execution_model/s25_persistent_storage.md)). Bare `twin` on a quartzite test is `twin(model)` (11.3).

## galena

```galena
// q: inst q = std.fifo#(T: u8, depth: 4)(..), with ports w: Stream<u8> and r: out Stream<u8>
test fifo_keeps_order for q runs [sim] {
    drive w: seq(1, 2, 3);
    expect order: transfers(r) == seq(1, 2, 3) within 20cycles;
}

test disable_stops for p runs [sim, twin(model), twin(impl)] {
    drive regs.ctrl.enable: seq(true, true, false);
    expect off: model.running == false within 2cycles;
}

test apb_write for slave runs [sim, twin(impl)] {
    drive bus.req: Apb3.write(0x400, 1).wave;
    expect acks: bus.rsp.wave matches Apb3.write.wave;
}

test cdc_flag_survives_glitch runs [sim, twin(impl)] {
    fault board.btn0: glitch(width: 0.3cycles at sys) at (120cycles at sys);   // input glitch on the async source
    expect no_double: count(flag_b.rose()) in 0..=1 within (200cycles at io);
}
```

`cdc_flag_survives_glitch` states only `no_double`: a glitch narrower than a `sys` cycle is present at zero or one `sys` edges, so `flag_a` is at most a one-cycle pulse, and the level synchronizer `flag_x` into the slower `io` domain may miss it. A test that expects the glitch to be seen at `io` must cross it with a pulse synchronizer or handshake that carries `min_gap` ([galena 6.7](../../galena/6_7_clocks_resets_crossings.md)), or hold a level with `stuck(true)` for several `io` cycles.

`disable_stops` runs `sim` and both twin forms; its `sim` and `twin(impl)` runs carry the refinement monitor, which steps the model's actions beside the implementation (galena 6.9, Tests), and a mapped state outside the relation is galena `G70101 refines_counterexample` with the trace ([galena 6.4](../../galena/6_4_model_and_impl.md)).

## cuprite

```cuprite
test i2c_rise_on_bench for quartzite:sensor_fw runs [twin, bench] {
    world bench_room;
    duration 500ms;                                                                  // the twin's run length; a constant drive bounds nothing (11.2, Run length)
    drive j1.vin: 3.7Vdc;                                                            // overrides the suite bind's vbat source on this port (11.4)
    expect rise_sda: sda1.rise_time conforms sda1.rise_time over power_mode.run;   // .wc proves, bench confirms; sheet step 12
    expect run_cell: j1.i_draw conforms j1.i_draw over power_mode.run;             // the run_draw band conditioned over j1.vin = 3.69V..=3.71V (3.70V +/- the PSU's declared 10mV); sheet step 13
}   // the rail window is sheet step 4 (a bring-up power step); no step measures the sleep draw (11.6)

test contention_trips expects driver_contention {
    board t rev a {
        part a: generic.gpio_out;                         // a test-only generic part with one push-pull output pin o
        part b: generic.gpio_out;
        net n: push_pull { a.o, b.o }                     // two push-pull outputs on one net, no arbitrated_by
    }   // no ambient or power mode: those refusals are reported, and the fixture passes on driver_contention (decision Q250)
}
```

## hematite

```hematite
test lug_first_mode for bracket runs [twin, bench] {
    const fea = derived feldspar.fea.modal(lug, mounted: mate.pcb_mount, modes: 3, mesh: .fine);
    duration 200ms;                                              // ring-down after the 1ms impulse: 50 periods of a 250Hz mode, 5Hz resolution (11.2, Run length)
    drive lug.tip: impulse(2N, 1ms) in frame.base;               // bench: instrumented hammer
    expect f1: modal.f(1) conforms fea.f(1);                    // measured f1 inside the FEA band, else model fault
    expect f1_floor: modal.f(1) >= 250Hz;                        // the requirement itself
}

test slot_gap_assembles for bracket runs [bench] {               // v0.5: a bench reading of an assembled stack goes through an Instrument and an inspect step, both v0.5 (11.6, Inspecting a hematite assembly)
    expect gap: stack.slot_gap conforms slot_gap at stat(3sigma);   // a stat claim: graded, never a model fault; bench serials are samples, not a population verdict (11.3)
}
```

## fluorite

```fluorite
test cool_board_dp_flow_test for chiller_loop runs [twin, bench] {
    duration 45s;                                     // the 30s ramp plus 15s settled at full throttle for t_die (11.2, Run length)
    drive throttle.pos: ramp(0.3 -> 0.8, over: 30s);  // pump at its fixed speed, the valve walks idle to full
    expect dp_full: dp(p1.out -> p1.in) conforms cool_board.dp over boundary.states.full;   // meters and fittings counted
    expect flow: fm conforms flow(supply) over boundary.states.full;                  // the Meter, read by name
    expect t_die: t(die) conforms cool_board.cool over boundary.states.full;
}
```

`npsh_margin(p1)` is bench-observable only when a pressure `Meter` sits between the datum `Tank` and the pump inlet; the loop of [fluorite 8.1](../../fluorite/FLUORITE_SPEC_part2.md) has none, so the NPSH expectation is its own twin-only test (a bench result never covers part of a test, 11.3).

```fluorite
test cool_board_npsh_twin for chiller_loop runs [twin] {
    duration 45s;
    drive throttle.pos: ramp(0.3 -> 0.8, over: 30s);
    expect no_cavitation: never (npsh_margin(p1) < 1.0m);       // the NPSH margin of fluorite 3.2; no suction gauge in fluorite 8.1, so twin only (T50102 unobservable_at_level at bench)
}
```

A `Meter` is an element: its own `dp` is counted in every path through it ([fluorite 2.2](../../fluorite/FLUORITE_SPEC.md)), and it is the observable a bench reads by name.

