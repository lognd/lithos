Up: [11. Testing](README.md) | Prev: [11.12 Parity suites](11_12_parity_suites.md) | Next: [11.14 Golden-file policy](11_14_goldens.md)

# 11.13 Simulator harness and licence isolation

Status: current

Every shipped crate is MIT. GPL code is allowed only in a separate test-only artifact that never links into, builds with or ships beside MIT code (decision U-D5, U-D28). This section fixes the mechanics.

**What `lithos-sim` owns (MIT).** The event kernel, the co-simulation master (11.5), the shrinker, the counter-based RNG keying `(seed, run, stream)`, the `host` backend, the `renode` adapter, the `target(<mcu>)` PIL adapter, the `verilator` process adapter, and (v0.5) the `rig` backend. External engines (Renode, Verilator, Yosys, nextpnr, ecppack, SymbiYosys, eqy) are child processes, never libraries; each is a pinned engine id of lithos 10.2 (Engines), pinned in the `[engines]` section of `lithos.lock` by version and sha256, and every result records its `engine_hash` (CANON K20; the `host` and `target(..)` backends have no line, their engine hash is the toolchain build hash, U-D65). An engine absent at `lithos test` is exit class 2; an engine a ledger result names and the lock lacks is `M00120 engine_missing` at release.

**The simavr harness (GPL-3.0-or-later).** The AVR instruction-level backend is the separate Cargo workspace `test-only/lithos-sim-simavr/` (simavr v1.8, pinned in its own `Cargo.lock`; the harness binary is the pinned engine id `simavr` of lithos 10.2, whose `[engines]` line the `ci-avr` job writes with `lithos update engine:simavr --release` in each scratch workspace after the build, never in a committed lock):

- it is excluded from the root `Cargo.toml` `[workspace]` and has its own `Cargo.toml` and `Cargo.lock`;
- it is built only by the `ci-avr` job (11.15, gate 11), never published to crates.io, never part of a release artifact, and never named in any MIT crate's dependencies;
- it talks to `lithos-sim` over a process boundary using the `lithos-protocol` cosim wire format: length-prefixed JSON frames over stdio, one request per frame: `step(ticks)`, `peek(addr)`, `poke(addr, bytes)`, `irq(line)`, `snapshot`, `restore`, `trace(port)`, each answered by one frame with `"v": 1`;
- `cargo deny` on the root workspace refuses any dependency licensed other than MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0 or MPL-2.0 (MPL only unmodified), and a CI check greps the root `Cargo.lock` for the harness crate name and fails if it appears (11.15, gate 1).

A simavr result is an ordinary `twin` result (`simulated(simavr, runs)`); it closes what an emulator result closes and nothing more (CANON K12). It serves the quartzite AVR subset of v0 ([quartzite s28](../../quartzite/05_build_policy_and_semantics/s28_testing_and_the_bring_up_plan/00_28_testing_and_the_bring_up_plan.md)).

**Parity oracles.** The same rule binds the oracles of 11.12: a GPL or copyleft oracle (KiCad, Icarus Verilog, CalculiX, OpenModelica, ngspice where built with GPL options) runs as a separate process from the test-only parity harness; its output is data the harness reads. Oracle scripts are Python run as `python3 -I` from `tools/`, outside the corpus, and are never a shipped verb.

**Why.** A process boundary is the licence boundary and also the determinism boundary: the master owns time and the RNG, a backend owns one model, and the wire format is the whole contract, so a backend can be replaced or run on another host without touching an MIT crate.
