Up: [chapter 10 index](README.md) | Prev: [10.2 magnetite](10_2_magnetite.md) | Next: [10.4 Worst-case and RSS engine](10_4_worst_case_and_rss_engine.md)

# 10.3 The simulator: `lithos-sim`

Status: current

`lithos-sim` is a separate MIT binary over regolith (crates `lithos-sim`, `lithos-sim-renode`, `lithos-sim-verilator`). Quartzite, galena and cuprite emit images, models and obligations; the simulator emits results; no language links it, and it links no compiler (U-D3). It links no producer pack and no external solver (its float cores are the kernel crate `regolith-solve`, below) and no GPL code, never changes a verdict with worker count, and never upgrades `simulated` evidence to proof. It is invoked by `lithos test`, `lithos cosim` and `lithos coverage` ([10.1](10_1_lithos_cli.md)) and returns records; the CLI writes every carry.

| Tier [toolchain] | What ships |
|---|---|
| v0 [0.1] | the event kernel, the shrinker, the `host` backend, the `sim` level |
| v0 [0.2] | the `galena` IR backend: the first-party evaluator, the galena `sim` engine (decision GA-55); the cosim master |
| v0 [0.2] | the `target(<mcu>[, lockstep])` backend: the release image on the real MCU through the debug probe, the plant on the host (PIL, lithos 11.3, CANON K16); the one backend that closes a `retire: twin` quartzite or cuprite term (CANON K12; decision N14-L61) |
| v0.5 [0.2] | the `renode` backend (instruction-level `twin` on Cortex-M and RISC-V) |
| v0.5 [0.3] | galena `twin(impl)` on the `galena` backend with first-party kit cell models (decision GA-55); the `rig(<name>)` backend under `profile test_rig` (CANON K26) |
| test-only [0.1] | the `simavr` backend, a separate GPL-3 workspace for the AVR tier's CI (Licensing, below) |

## What it executes

The test grammar, test levels, fault registry and verdict enum are regolith's scenario core and are catalogued in [lithos 11](../11_testing/README.md): the `test` item, the result levels, `world`, `bind`, `suite` and the fault registry, co-simulation ports. Result levels are `sim | twin | bench` (CANON K12): `proof` is the compiler's own check and never a `TestResult@2` level, and the `field` level is cut (U-D70). The simulator runs the `sim` and `twin` levels and hosts the `rig` backend for `bench`; it defines none of the vocabulary. The `twin` level has two forms: `twin(model)` executes the model actions, and `twin(impl)` executes the implementation (for galena as galena 6.9 gives it). Bare `twin` means `twin(model)` (U-D72); `twin(impl)` is always written out.

- **World first.** Truth is defined as latents and plant states; every sensor reading is truth plus the transducer's declared imperfections, so two sensors on one latent are correlated by construction. Latents are evaluated lazily at the ticks they are read at (on a `cosim` wire, every master tick, 11.5); Gauss-Markov latents use exact discretization, so linear-Gaussian worlds have no world time step.
- **Stepping a plant (decision N14-L363).** A linear plant, like a linear-Gaussian latent, is stepped by an exact discretization computed once per run; the discretization is read as `F64` arithmetic and the result lists `not modelled: F64 reading of the exact discretization of <plant>` (decision N14-L631). A nonlinear `Dynamics@1` is stepped by the `F64` reading of its expression (the flat register program of `regolith-sym`) with the classical fixed-step fourth-order Runge-Kutta method of `regolith-solve`, one step per master tick of the run (11.5); there is no adaptive step, because a step chosen from the data would make the trace depend on it. The reading is pure Rust with a fixed operation order, no fused multiply-add and no platform `libm`, so a trace is bit-identical on every gated host. The integration error is not bounded: the result lists `not modelled: integration error of <plant> (rk4, step <tick>)`, and the run stays `simulated` evidence whatever the step. A finer step is a finer master tick; this edition has no separate substep key.
- **Transducers from profiles.** The default model is generated from the part fact layer (noise, bandwidth, quantization, rate, settle, reset values). Anything the fact layer does not declare is listed in the result as `not modelled: ..`, a visible hole in the model (not in this specification). An unmodelled register access is `incomplete(unmodelled_access)`, never a silent zero.
- **Statistics are honest.** Zero failures in n runs bounds the failure probability below `1 - 0.05^(1/n)` at 95% confidence; a claim `p <= 1e-3 at confidence 95%` needs 2995 clean runs, and fewer is `incomplete(needs_runs(2995))`. Release CI budgets runner time for it. The runs are independent (distinct seeds); the test is exact in rationals: the claim `p <= x at confidence c` holds when `(1 - x)^n <= 1 - c` for `n` clean runs, so `p <= 1e-3 at confidence 95%` needs `n = 2995`; the result states `model: <world hash>`. A world with midpoint variates (a variate replaced by its midpoint) is not a sample of the distribution and may not state `p(..)`: `T50504 p_claim_inexact_variates` (decision N14-L633).
- **Shrinking.** A failing run is shrunk (bisect activation time, delta-debug the fault set and stimulus, bisect magnitude) into a `counterexample` carry that is replayed first in every later suite.

## Backends and determinism

| Backend | Fidelity | Licence | Tier |
|---|---|---|---|
| `host` | the `sim` variant run by the `LIR@1` reference interpreter under a host scheduler, fakes as its script (T7 confirmed by decision N14-L520; quartzite 29.5.6; T8 option (a), provisional: `qz` holds the interpreter and the host scheduler and `lithos-sim` drives them over IC-COSIM, since this binary links no compiler; the licence cell of this row is not settled by it); time at `sim` is the logical tick count of the host scheduler, never a cycle count (quartzite 29.5.6, decision N14-L631); peripheral models generated from part facets, which live in the crate `quartzite-world` on the `qz` side (decision N14-L527) while the fakes of off-chip parts and the plants stay in `lithos-sim`; for galena, the model actions of `twin(model)` (galena 6.9) | MIT, in `lithos-sim` (the `qz` side has its own licence, 14.1) | v0 |
| `target(<mcu>[, lockstep])` | the release image on the part, loaded and read through the toolchain's debug-probe driver (the one `qz flash` uses), with on-target counters and the plant stepped on the host; run by `lithos test --level twin` on a host with the part attached, never in a job without one: where no probe reports the part, `lithos test` leaves each `target(..)` test unrun with the note `target_absent` (exit unaffected; the same when `--backend target(..)` names the backend on the command line: the host lacks a part, not an executable, and no code is raised), and under `--readonly` verifies the committed result by `self_hash` and `request_hash` only, never by recomputation (lithos 10.1, Readonly compare); its `TestResult@2` is committed, its `engine_hash` is the toolchain build hash, recorded and compared with no lock line (an install backend: no `[engines]` line, 10.2) and its posture is `simulated(target(<mcu>), runs)` (lithos 11.3) | MIT, in `lithos-sim` | v0 |
| `verilator` | RTL cycle simulation over the emitted SystemVerilog; a parity oracle of the toolchain's own suite only (11.12; decision GA-55): no user build, test, ledger row or release runs on it | Verilator is LGPL-3.0 or Artistic-2.0; invoked as an external process, never linked | test-only |
| `renode` | release image, instruction-level, Cortex-M and RISC-V | MIT adapter; Renode invoked as a process | v0.5 |
| `galena` | the galena IR executed directly by `lithos-sim` at cycle level | MIT, in `lithos-sim` | v0 (`sim`); v0.5 (`twin(impl)`) |
| `rig(<name>)` | bench hardware behind the same port types, driven by `bench_procedure` | MIT | v0.5 |
| `simavr` | release image, AVR | GPL-3, separate test-only workspace | test-only |
| `host(<producer>)`, `fea(<pack>)`, `cfd(<pack>)`, `moc(<pack>)` | hematite and fluorite producers (the level of each: 11.3), behind the port rules of [lithos 11](../11_testing/README.md) | feldspar packs (10.5) | per pack |

- **Default backend and cross-backend check** (U-D49). With no `--backend`, a run goes to the backend its subject's product binds for the level (11.3, the rung table). Release CI runs every test there and, at level `sim` on a subject that is not galena, also on every other backend the workspace lists in `[sim] backends` (10.2) that has a `sim` image of the subject. A verdict disagreement is `fail(tool_defect(backend_disagreement))`, class 3, except on a quartzite test with a timing expectation (a deadline, a `within d` time bound, an `expect` reading a `latency(..)` probe, a commit wait) and on a fluorite test with one result per pack (11.3), where each result keeps its own verdict. A `requires: tests [sim(x)]` entry is met by a passing result on every backend release CI runs the test on. A result states `cross_check: <backends compared> | none`; `none` at a release build of a subject that has a second backend is `T50409 cross_check_absent` (decision N14-L632).
- **Engine pinning** (CANON K20). Every pinned engine id (10.2, Engines) is pinned in `[engines]` with version and executable hash (a process it starts is not), and every result records the `engine_hash` of each engine it ran; an engine whose executable is absent is `M00122 program_missing` at `test` (class 2), and a lock that lacks its line, for the host at `test` or for a ledger result at release, is `M00120 engine_missing` (class 1). The install backends `host` (no argument) and `target(..)` are not pinned there: their engine hash is the toolchain build hash, recorded and compared with no lock line (U-D65; 10.2, Engines). The `engine_hash` of a `host` run is the hash of the pair (`lithos-sim`, `qz` executable), and `lithos-sim` refuses a `qz` whose IC-COSIM version or build hash differs from its own (`M00122 program_missing`, class 2).
- **Cycle accuracy.** Neither first-party backend claims pipeline- or cache-accurate cycles; each result states its `time_granularity`.
- **Time** is a u64 tick count of `1/lcm` over the kernel `ClockTree` and every cosim port rate; events are keyed `(tick, seq)`; `permute_ties` reruns with shuffled ties and any verdict change is `fail(tool_defect)`. The co-simulation master and the port type rules are owned here. Events of one tick are ordered by `peer_index`, then by emission index within the peer. A tick count past `u64::MAX` is `T50408 tick_overflow` (decision N14-L632).
- **Randomness** is owned by the kernel: Philox4x32-10 keyed `(seed, run, stream_id)`, `stream_id = sha256(stable name)`, seed required, no time seed. Parallelism is across runs only (one process per worker, crash-isolated), with fork-at-injection snapshots for fault sweeps.
- **Bus time** is simulated per byte (I2C including rise time from the netlist, UART at the clock-tree baud), and every observed bound is compared with the compiler's proved bound: observed above proved is `fail(bound_violated)` against the compiler or profile; a bound exceeded that is a profile or facet defect is `fail(tool_defect(bound_exceeded))`, class 3 (decision Q627).

## Galena execution

The galena IR semantic is normative from v0 ([galena 6.9](../../galena/6_9_build_report_and_ledger.md)): the cycle behaviour of a design is what the IR says, and every engine answers to it.

- **v0.** `lithos-sim` executes the galena IR with the first-party evaluator (engine id `galena`: two-state, levelized, cycle-based; part of the toolchain, no `[engines]` line; decision GA-55). Results have posture `simulated(galena, n)`; `fail(tool_defect)` arises only from a verdict that changes on identical inputs.
- **v0.5.** `twin(impl)` runs on the same evaluator with the kit's first-party cell models. Verilator is a product engine in no tier: it is a parity oracle of the toolchain's own suite (11.12).
- **The emitted SV is a view** (decision Q9). Emitted SystemVerilog is a best-effort derived view; only its source map and stable hierarchical names are guaranteed. Nobody edits it, and a test never names an SV signal the source map does not.
- **Equivalence.** `emit_equiv(top)` runs eqy between the IR and the emitted SV (or the emitted SV and a synthesized netlist) as a formal producer (10.5), posture `model_derived`, graded `estimated`; it is not a simulation backend.

## Consumes and emits

| Consumes | Emits (as records; the CLI writes them) |
|---|---|
| sim images and `sim_model` (from compilers and profiles); the galena IR and emitted SV | `TestResult@2` (per test, level and backend; id `<subject>.test.<test>.<level>.<backend>.<n>`, CANON K1; traces by blob ref) |
| `sim_obligations` (error arms, fault classes, assumptions, bounds) | `counterexample` |
| `board_netlist`, `test_access`, `bench_procedure` (rig), `Dynamics@1`, `Plant@1` (at its pinned `#fit`), recorded traces (by hash) | `coverage` (each obligation covered, waived or open; open blocks release), a committed carry (U-D57) |
| `test`, `world`, `bind`, `suite`, `cosim` sources | `Trace@1` per port (id `<subject>.trace.<test>.<level>.<backend>.<cap>`); `bench_result` (rig, measured, signed) |

Host name, wall time and worker count go in excluded `---notes`. Line and branch percentages are printed and gate nothing.

## Co-simulation wire protocol

A backend that runs in another process (the `verilator` adapter, Renode, the GPL `simavr` adapter, a cosim peer) talks to `lithos-sim` over the `lithos-protocol` cosim wire format (U-D28): length-prefixed frames over stdio, each frame a `u32_le` byte length followed by one canonical JSON object with `"v": 1` and an `op`.

| `op` | Request fields | Reply fields |
|---|---|---|
| `step` | `ticks` (u64) | `tick` (u64, the peer's new time), `events` [`{tick, port, value}`] |
| `peek` | `addr`, `len` | `bytes` (hex) |
| `poke` | `addr`, `bytes` (hex) | `ok` |
| `irq` | `line`, `level` | `ok` |
| `snapshot` | -- | `id` |
| `restore` | `id` | `ok` |
| `trace` | `port` | `samples` [`{tick, value}`] |

Encodings (decision N14-L632): a `u64` or `i64` is a decimal string; `bytes` are lower-case hex; a float is its IEEE 754 bit pattern as hex, never a decimal. A frame is at most 16 MiB; a larger frame is `peer_error(frame_too_large)`. `<reason>` is one of `frame_too_large`, `bad_frame`, `unknown_op`, `bad_field`, `step_timeout`, `peer_exited`, `snapshot_unknown`. Each `step` has a per-step wall timeout (`policy { sim.step_wall: <duration> }`); expiry is `peer_error(step_timeout)`. A snapshot holds the peer state only (not `lithos-sim` state) and is valid within the run that took it. A peer error replies `{"v":1,"error":"<reason>"}`; `lithos-sim` turns it into `incomplete(peer_error(<reason>))`. The master owns time: a peer never advances past the `ticks` it was given.

## Licensing

All lithos software (compilers, regolith, the CLI, `lithos-sim`, the feldspar packs, libraries) is MIT (U-D5). A tool under another licence is reached only across a carry, file or process boundary, and GPL code is never linked into MIT code or vendored with it.

- **GPL.** Only the test-only simavr adapter is GPL: the separate Cargo workspace `test-only/lithos-sim-simavr` (GPL-3.0-or-later), excluded from the root workspace, with its own `Cargo.lock`, built only by the `ci-avr` job, talking to `lithos-sim` over the cosim wire format, never a release artifact and never published (U-D28). `cargo deny` on the root workspace refuses any GPL dependency, and a CI check fails if the adapter's crate name appears in the root `Cargo.lock`. No producer is GPL; one that would need GPL code (a CGAL Nef reference) is not shipped (decision Q4).
- **External engines.** Verilator, Yosys, nextpnr, `ecppack`, Renode, SymbiYosys, eqy and the SAT and SMT engines behind them run as separate processes, never linked (decisions Q8, Q10); the engines are pinned in `[engines]` under the ids of 10.2 (Engines; CANON K20), and a solver that `sby` or `eqy` starts has no line. When lithos runs them it gives them the producer environment of 10.5: cleared environment, scratch working directory, no read of the user's lithos config directory (decision Q238).
- **Producer backends.** OCCT (LGPL-2.1) and Manifold (Apache-2.0 only) were the hematite geometry backends of `feldspar-cad` and `feldspar-mech`; neither may be linked into or shipped with a pack (lithos 14.7.1, owner decision N14-L383), so those packs have no geometry kernel in this edition (open).

**Speed is a goal (owner decision N14-L344).** Fast simulation is a goal of every engineering language: `lithos-sim` for quartzite and galena, the cuprite inline solve and its producers, the hematite and fluorite solves. The form of the targets is fixed and the numbers are not (decision N14-L396): a simulator target is simulated seconds per wall second on one named closed-loop example; a device kernel target is a cycle ratio against a hand-written C baseline on the v0 Cortex-M4F and AVR parts of 1.7 (CMSIS-DSP as a test-only oracle on the M4F). The numbers are set after the first `lithos-sim` host run and the first vertical slice; none is stated before a baseline is measured. There is no JIT in v0 or v0.5: a nonlinear plant runs as the register-program interpreter and firmware as the native host image; a JIT would need `unsafe` in a fenced crate and its own decision row.
