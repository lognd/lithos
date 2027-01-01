# 6.14 Evidence and prior art

Status: current

Up: [galena, chapter 6](README.md) | Prev: [6.13 Diagnostics](6_13_diagnostics.md) | Next: [6.15 v0 cut and tiers](6_15_v0_cut_and_tiers.md)

This section lists what galena's rules rest on and what each piece of evidence decided. Tags: `[A] <repo>@<commit>` mined first-hand from a public history; `[B] <document>` a primary document (manual, datasheet, standard, vendor note). Repositories marked low-weight are observations of what happened in one history, not authority on correctness or rates. Nothing in this section is open: every former research target is decided below with its tier.

## Mined control-IP bugs (the update-coherence and I/O rules)

Six of the thirteen tabled control-IP bugs are update coherence, across four public PWM cores (a small sample, not a rate); they are why `commit at`, commit groups and the holding rule (6.8) are v0 and cross-product (CANON K25).

| Evidence | What happened | Rule it backs |
|---|---|---|
| [A] lowRISC/opentitan@b2a422bb | a new duty could land mid-pulse | `T20202 commit_point_missing`; commit at the carrier event |
| [A] lowRISC/opentitan@37602148 | phase-counter parameters re-applied on any write | holding rule: load only when written since the previous event |
| [A] enjoy-digital/litex@8383543 | width and period cross as independent per-bit synchronizers, documented as not atomic | a commit group crosses as one `handshake` payload; `G30303 commit_group_split_domains` |
| [A] lowRISC/opentitan@86db2898 | writes to shared enable registers cleared running channels; outputs glitched | groups per atomic set; `G50401 output_unregistered` |
| [A] enjoy-digital/litex@7b5515c | combinational PWM outputs glitched at reset | `G50401 output_unregistered` |
| [A] stnolting/neorv32@51ad829 | `cnt = top` against a runtime-writable `top` set below the running count never fired; the counter wrapped | `G30302 event_from_uncommitted` |
| [A] stnolting/neorv32@7645363 | a disabled active-low channel drove `0` and so asserted its output | `off_level` from the cuprite net; `G70301 safe_off_unproved` |
| [A] CGainsWorks/fpga-pmsm-foc-controller@c953bc8 (low-weight) | a saturating narrowing crashed the GHDL 5.0.1 yosys plugin for operands wider than 31 bits | the `.sat` lowering is defined for every width and printed (6.13 std form lowerings) |
| [A] CGainsWorks/fpga-pmsm-foc-controller@3dc8ab8 (low-weight) | a pipeline split moved datapath latency from 66 to 92 clocks; a documented latency-derived figure was off by 13x until measured in the testbench | `loop_latency` as a derived fact |
| [A] chmousset/hmmc@51fbd17 | a float-to-fixed range formula was wrong and was corrected with added asserts | widths proved from intervals; `G60401 range_unprovable` |
| [A] WangXuan95/FPGA-FOC@84188c6 | an AD7928 reader shifted MISO on the wrong SCK level | SPI timing from the part facet; `G22303 spi_rate_exceeds_facet` |
| [A] odriverobotics/ODrive@1734f86, @f3a484d | brake-resistor dead-time violation check; polarity bug on the chopper leg | the chopper is a `std.half_bridge`; `C53703 dead_time_short` on its K6b row |

## Primary documents

| Evidence | Fact used | Where |
|---|---|---|
| [B] Typhoon HIL documentation, FAQ on the simulation time step | carrier-to-step ratio N > 10 acceptable, N > 100 high fidelity | `G60402 step_too_coarse` below 10; a `delay` term for 10..=100 (6.4 plant solvers) |
| [B] Ould Bachir et al., IPST 2011 (constant-admittance switch model) | an FPGA real-time switch model with a fixed admittance matrix | the alternative switch lowering, v1 (6.15) |
| [B] Verilator manual, options `--x-assign`, `--x-initial`; timing and `specify` ignored | two-state semantics, randomised initial values, delays ignored | the two-state semantic profile in `LoweringManifest@1` (the first-party evaluator's; Verilator is its test-only oracle, 6.9); at least two `x_initial` seeds for a reset obligation (6.9) |
| [B] IEEE 1666-2011 SystemC, `tlm_global_quantum` | the TLM-2.0 global quantum as a bounded co-simulation delay | cosim quantum recorded as a `delay` term bound (6.9) |
| [B] Lattice FPGA-DS-02012-3.4 (ECP5 family data sheet), FPGA-TN-02039-2.5, FPGA-TN-02204-1.6 | PFU and sysI/O registers enter user mode set or reset per the configuration setting; the GSR strobe during configuration sets or clears every GSR-enabled flop; block RAM power-on contents come from the bitstream | the ECP5 kit's `powerup_init` value (6.15) |
| [A] YosysHQ/nextpnr@1ac57fb, YosysHQ/prjtrellis@a31ff70, YosysHQ/yosys@33177a4 (tool source, read 2026-10-25) | ECP5 pin file is LPF; unknown LPF verbs and lines naming absent ports are ignored without a message; no per-path max-delay, false path or multicycle takes effect; per-flop init is written as each flop's set/reset bit, GSR disabled when the design has no GSR primitive | the generated-LPF check, `constraint_not_emitted` and the kit's GSR choice (6.15) |
| [A] YosysHQ/nextpnr@1ac57fb `common/kernel/report.cc`, `sdf.cc`, `command.cc`, `timing.cc`, `timing_log.cc`, `context.cc`, `nextpnr_types.h`, `ecp5/arch.cc`, `ecp5/arch.h`, `ecp5/pack.cc`, `frontend/frontend_base.h`, `json/jsonwrite.cc` (tool source, read 2026-11-15 and 2026-11-29) | `--report` writes JSON with `utilization`, `fmax`, `critical_paths` (one worst path per clock and per cross-clock pair, as typed segments) and, with `--detailed-timing-report`, `detailed_net_timings` (per timing endpoint and domain pair, the arrival `[min, max]`); no per-endpoint slack or hold field; without `--timing-allow-fail` a failing clock or any hold violation makes nextpnr exit 1; on ECP5 a global clock net has zero route delay (`context.cc`) and an IOLOGIC output register no timed arc; `--sdf` writes `IOPATH`, `SETUPHOLD` and `INTERCONNECT` (clock nets included) from nextpnr's own delay model, a minimum and a maximum per routed connection on ECP5 (the analyser itself uses the maximum for both); hold violations go to the log only; on ECP5 the IO buffer cell has no delay; `--write` keeps one name per net (a top-level port name first, `prefer_netlabel`) and writes no alias; a `syn_useioff` flop that cannot be packed is a fatal error (exit 125, nothing written); the report labels an endpoint row with its capture event only | `kit.path_check`, `hold_reported: unsupported`, `t_co_skew_max` (6.7) |

## Former research targets, decided

| Id | Question | Decision | Tier |
|---|---|---|---|
| R1 | crossing primitive completeness | the six primitives stand; a bus qualified by a valid strobe is a `handshake`; no `mux_sync`, because every mined multi-bit crossing bug above is closed by a `handshake` or a commit group | -- (not planned) |
| R2 | flop metastability data for `mtbf:` | `stages:` is the v0 form on every kit; `mtbf:` needs a kit facet with tau and T0 from a primary vendor source, which the ECP5 documents above do not publish | `mtbf:` v1, per kit with such a source |
| R3 | PLL search totality | the ECP5 kit's PLL search is inline (the multiplier, divider and VCO setting space is finite and the tie-break is stated); other families' searches ship with their kits | v0 (ECP5); later kits v1 |
| R4 | conservative SV emit subset | emitted SystemVerilog is a best-effort view with a guaranteed source map; it must compile clean under Verilator `-Wall` and iverilog `-g2012` in the toolchain's own test suite (both test-only tools; a lint on emitted SV is a lithos defect); building unchanged in Vivado or Quartus is not a commitment in v0; from v0.5 the block-export subset (6.15, Block export) is a commitment, checked in CI by one front end of each named vendor tool | v0; block subset v0.5 |
| R5 | register-map schema minimum | the access words of 6.8 with their SVD export mapping; no SystemRDL, PeakRDL or SVD importer | importers v1 |
| R6 | polarity and reset bug mining | the conformance corpus is the mined table above plus one case per code (6.13) | v0 |
| R7 | source-synchronous constraint derivation | not in galena v0; IO constraints use the lumped `net.tf` model, optimistic before layout | v1, after cuprite `pcb_extract` (v0.5) |
| R8 | synthesis equivalence certificates | `emit_equiv` runs eqy as a producer, posture `model_derived`, graded `estimated`; `proved` requires a kernel-rechecked certificate | `emit_equiv` v0.5; certificate recheck v1 |
| R9 | multiclock formal engines | v0 formal runs on single-domain subjects; an engine that refuses several clocks reports `P00101 producer_input_unsupported`; crossings are closed by tests and coverage entries (6.11.2) | multiclock formal v1 |
| R10 | eqy coverage of the emit subset | measured by the `emit_equiv` corpus when it ships; a construct eqy cannot check reads `unproved` | v0.5 with R8 |
| R11 | depth-versus-slack fit corpus | `lithos identify` fits `slack_estimator_fit` (subject `galena:kit.<family>@<version>.slack_estimator_fit`; no `#` key, CANON K1) from whatever pinned `impl_result` carries the workspace holds; it widens estimates and never tightens a measured bound; the automatic corpus across workspaces is not built | `identify` v0; corpus v1 |
