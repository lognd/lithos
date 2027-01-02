Up: [galena index](README.md) | Prev: [6.3 Module, inst, state, protocols](6_3_module_inst_state_protocols.md) | Next: [6.5 Protocols, waves and properties](6_5_protocols_waves_properties.md)

# 6.4 Model and impl

Status: current

A module may state what it does before how. The `model` is the spec-bearing unit of the shared `refines` form (chapter 3, 3.6, Refinement; CANON K34); the `impl` (implementation) is the hardware; the `map` names how impl state is observed as model state. Only the impl is synthesized; the model is never emitted.

```text
module m#(..)(ports) on d [side controller | plant] {
    model {
        state s: T = v [reset_on ev | reset_on [ev, ..]] [sat(lo, hi)];   // abstract state; may use list<T, n>, int, abstract records
        action a(args) when guard { s = .. }   // atomic step over model state and ports
        invariant name: P;                     // fact over model state and ports
    }
    impl refines model [within(eps_ref)] map { s = impl_expr, .. } [at <event>] {
        // ordinary galena body
    }
}
```

| Rule | Statement |
|---|---|
| Actions | atomic; guards and effects read model state, the module's ports, its regmap field handles and the outputs of its own `inst`s (an `inst` of a module with a model contributes that model; a galena module without one contributes its body, which is then part of the `device_model` carry, so the carry stays executable without the impl) at the clock edge; an action never reads an impl `state`, nor an `inst` output that depends on an input bound to an expression over impl `state` (such an output is impl-only: an action, a model guard or a regmap `commit at` that reads one is `G70109 model_reads_impl`, because the `device_model` carry would not run without the impl); an enabled action must fire (enabled means taken: the model never idles while an action is enabled), at most one per step. When several are enabled, `twin(model)` fires the first in declaration order; the comparison with the impl is existential (see Relation), so the impl taking any other enabled action is not a disagreement |
| Actions are hardware-only | an action is a guarded hardware transition, never a callable. It does not generate a firmware method and has no register-write mapping; the firmware API of a module is its `regmap` ([6.8](6_8_register_map.md)) and nothing else, so a firmware claim reads or writes registers and is graded by the evidence behind those registers |
| Stuttering | a step with no action is allowed only when no action is enabled; an enabled action that the impl does not take is a counterexample, not a stutter |
| Latency | the map has zero latency: the mapped state is read after the same edge as the impl state. A multi-cycle implementation of one action writes `map { .. } at <event>` (the event is an `event<d>` of the module's domain, for example `at loop.step_done`): the model still runs on every cycle and its actions fire on their own guards, but the relation between mapped state and model state is checked only at edges where the event fires (and at reset); between two such edges the mapped impl state is unconstrained, so an impl may take any number of cycles (a sequencer) to do what the model does in one action. Every action must fire at or before the event edge that observes its effect, and an impl that reaches the event with mapped state the model cannot have reached since the previous event is `G70101 refines_counterexample`, reported with both event edges. Without `at`, the relation is checked at every edge, and a multi-cycle implementation then needs one model action per impl cycle |
| Relation | existential, on the mapped observables: at every edge the relation is checked on (Latency) there exists an enabled action whose effect on the previous mapped state equals the new mapped state, or no action is enabled and the mapped state is unchanged; every `invariant` holds. With `within(eps_ref)` equality of mapped observables is replaced by the tolerance of Tolerance refinement below |
| Model state lifecycle | `reset_on ev` (or a list) returns a model `state` to its declared value at each named event as well as at domain reset; `sat(lo, hi)` declares the saturation of an integrator-like state: every value assigned to it is stored as the nearer bound when it lies outside `lo..=hi`; a `reset_on` event wins over an action effect on the same edge; both are part of the `device_model` carry ([6.10](6_10_imports_and_exports.md)) |
| Model types | the model may use `list<T, n>`, unbounded-looking `int` ranges and abstract records; the impl may not (`G20401 model_type_in_impl`) |
| Refutation | `G70101 refines_counterexample` with the trace: the impl step, the ports, and each action with its guard value |
| Ledger | each `refines` writes one `Refines@2` row (CANON K8) with spec, impl, relation, evidence and grade (chapter 4, 4.6); a checker outcome on it is `proved`, `refuted(witness)` or `unproved: <what>`, and is not a grade (CANON K5) |

**How it is checked.** Every simulation run of the implementation (`sim`, `twin(impl)`, 6.9) carries the refinement monitor for free: the mapped state is compared with the model at every edge its relation is checked on (Latency row, above), so a test that never mentions the model still refutes a bad impl. Bounded model checking at a stated depth (v0) checks the relation and the invariants for every trace up to that depth under the port protocol rules; its outcome grades `estimated`. A k-induction producer (a proof by induction over windows of k cycles, which covers traces of any length; v0.5; kernel `Producer` signature, chapter 4, 4.7) checks the relation and the invariants over all traces under the port protocol rules; its result has posture `model_derived` and grades `estimated`, and `proved` only when the kernel rechecks a certificate under the CANON K9 exact rule (`exact` names a closed term, never a grade) (chapter 3, 3.6, Outcomes and grades). A producer must refuse input it does not support: a multiclock design on a single-clock engine is `P00101 producer_input_unsupported` with the reason, never a silent single-clock run.

**Generated coverage.** Coverage is an obligation list, each entry covered, waived or open, not a percentage (chapter 11, 11.1). Each action adds one entry to the module's `sim_obligations` (chapter 11, 11.4): the suite reports `p.model.disable` as `covered(test, level)`, `waived(because)` or `open`. An action is `covered` only by a run in which it fires and the test holds an expectation on model state the action writes, or on model state or a port in the fan-out of what it writes; a firing nothing observes leaves the entry `open` with the note `fired_unobserved`. An action no test fires is `G70102 action_uncovered`, outcome `unproved: missing_evidence`; it is waivable by a counted waiver only. The model is the coverage plan: coverage of intent, not of lines.

**When a model is required.** Std policy requires a model on every module that exports a regmap or a proto port on the design top, or publishes a carry (`device_model`, `regmap`, `bus_proto`), the places where someone outside the design reads its behaviour; internal `Stream` ports (`uart_tx`, `mac`, `std.fifo`) are not exports; a module there without one is `G70103 model_required`. Elsewhere a module may be impl-only: leaf datapaths stay model-free, and an impl-only unit that a policy names grades `unspecified`, which a release refuses (`R26306 unspecified_at_release`). A model that exists but says nothing is visible: the build report Refinement section lists, per module, every exported `rw` or `wo` field and every pin-bound output that no action guard, action effect or invariant reads or writes, as `model_silent_on: <name>` (std policy level `report`; a release policy may raise it).

## Tolerance refinement

The Relation row above is the default: `refines`, exact, existential on mapped observables. Two forms from the closed relation registry (CANON K34) relate a fixed-point implementation to a model it cannot match bit for bit:

```galena
unmodelled q_eps { q_round: add_out on i_d = derived source("fixed<i15, frac: 12> lsb of acc_d") retire: proof }   // no numeric eps (CANON K11)
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..
```

| Rule | Statement |
|---|---|
| R1 compare | `within(eps)` compares mapped observables at every edge the relation is checked on: `abs(obs_impl - obs_model) <= eps` at the worst case (`.wc`) of the band; on a `turn<n>` observable the difference is the wrapping `dturn<n>` of 6.2, so `abs` measures the shorter way round and a pair either side of the wrap is close (a `dturn<n>` observable is compared the same way, its difference taken modulo one turn). The check is one step: the model's action is applied to the previous mapped impl state (Relation row, above), so `eps` bounds the error of one step, not an error accumulated by a free-running model, and the report says so |
| R2 terms | every eps is a set of `unmodelled` terms (kinds `delay`, `add_out`, `gain`, `param`, `dyn`), each with its `source`, `retire:` and status (CANON K34 term grammar). Quantisation is `add_out` with `retire: proof`. An eps with no term is `R26324 eps_unaccounted` |
| R3 grade | `estimated` from simulation; `proved` only when the CANON K9 exact rule closes the eps terms (a `Proof@1` from the interval-propagation producer over the linear step, chapter 4, 4.7, proving the eps terms' `term_hash`); the checker outcome on the `Refines@2` row is `proved`, `refuted(witness)` or `unproved: <what>` and is not a grade (the min-grade rule, CANON K5) |
| R4 resampler | `within(eps)` across a cosimulation resampler ([6.9](6_9_build_report_and_ledger.md)) is refused, `T50406 within_across_resampler` |
| R5 state lifecycle | a controller model in fabric declares `init`, `reset_on <mode entry>` and the saturation of every integrator (Model state lifecycle, above); the reset values appear in `device_model`. Fixed point makes non-finite values impossible by type, so galena has no NaN obligation. galena ships no `std.control` implementation (lithos 4.12): a fabric controller is a written law (6.11.2). A fabric integrator whose output reaches a clamp of the module (a regmap range, the `duty` clamp of `std.pwm`, a `.sat`) is listed in the Fabric section of the build report with its own `sat` bound beside the value of the clamp it reaches; galena does not check that the integrator observes the clamp (no analogue of quartzite `Q26502 saturation_unobserved` in v0; planned v0.5), and the report prints both numbers without a relation between them (decision N14-L613) |
| R6 side | `side controller` or `side plant` is required on every module with a model that participates in a ladder ([6.9](6_9_build_report_and_ledger.md)); a mismatch between the relation and the sides is `R26320 relation_direction`. A controller-side impl `refines` its model; a plant-side solver `encloses` its regolith dynamics (Plant-solver lowering, below) |
| R7 naming | eps sets are named (`within(q_eps)`), never numeric (CANON K11); `within(derived)` is the canonical `eps_ref` for the terms the compiler derives: plant-lowering terms (below) and the narrowing terms of a controller `map` (quantisation per mapped observable) |

Tiers: `within(<eps ident>)` graded `estimated` is v0; a k-induction proof of an eps over switched steps is v0.5 ([6.15](6_15_v0_cut_and_tiers.md)).

## Vendor IP and wrapped SystemVerilog

IP is a model plus impls. A std module ships its model and a galena impl; an instance may select a vendor impl, which is a counted assumption (fact word `vendor_impl`) with the same waiver machinery as a `crossing module` ([6.7](6_7_clocks_resets_crossings.md)). A vendor impl has two spellings (decision Q613): a bare name, `impl <cell>`, selects a cell registered in the target kit's cell list and versioned with the kit; a string, `impl vendor "<sv module>"`, names a SystemVerilog module among the package's own sources. The bare name is resolved only against the target kit, the string only against the package sources; one that resolves to nothing is `R20201 name_unresolved`.

```galena
inst rx_q = std.fifo#(T: u8, depth: 64)(w: uart.link.recv, r: parser.rx_in) impl xpm_fifo_sync   // parser: an inst of the design's frame parser; uart: 6.11
    assumed(vendor_impl, because: "vendor xpm_fifo_sync, UG974", expires: "2027-03-01");
```

`xpm_fifo_sync` is a Xilinx cell ([B] AMD UG974, entry XPM_FIFO_SYNC), so it needs a Xilinx target kit, which v0 does not ship ([6.15](6_15_v0_cut_and_tiers.md)). The v0 ECP5 kit registers no FIFO or CDC vendor cell: a v0 design uses `std.fifo`, `std.async_fifo` and the six crossing primitives with their galena impls.

`impl vendor "<sv module>" [params(<sv parameter>: <const expr>, ..)]` is legal on any module and on an `inst` (6.3); `params` passes elaboration parameters to the wrapped SV module under its own parameter names (each value a compile-time integer, `bits<w>`, `bool` or string, passed as that SV literal, `bits<w>` and `bool` width-prefixed, an integer beyond 32 signed bits as `64'sd<n>` (when negative, a minus sign before it and the magnitude in it; `64'd<n>` from 2^63 to 2^64 - 1); a quantity as `x.value_in(<unit>)` and a band as `x.nominal.value_in(<unit>)` (lithos 4.3, 4.4) when the result is whole, else with a round mode of 6.2, which rounds it to an integer (`x.value_in(<unit>, .round_half_even)`); any other value (among them an integer outside -2^63 ..= 2^64 - 1, a fraction with no round mode, a quantity not written with `value_in`, a band without `.nominal`, `bits<0>`) is `R25301 kind_mismatch`, whose fix-it here names the round mode (a fraction), `value_in(<unit>)` (a bare quantity), `x.nominal` (a band), a coarser unit (out of range) or a width parameter of kind `pos` (6.2, `bits<0>`)) and anywhere else is `R10201 syntax_unexpected` (lithos 3, CST check 7). Port names are not mapped: the galena port list is the SV port list, and a block whose names differ takes a hand-written SV shim. Its rules:

- Port names. The SV module's ports are the galena port names, spelled as the build report lists them (the polarity rule of [6.2](6_2_type_spine.md) derives `cs` or `cs_n`), plus `clk` for the domain clock and `rst` for the domain's synchronous, active-high reset (on a `crossing module`, `clk_<p>` and `rst_<p>` for each domain parameter `p`). There is no port-name map in v0: a legacy module with other names (`i_data`, `rst_n`), or with an asynchronous or active-low reset, is wrapped through a hand-written SV shim that renames its ports and re-synchronizes each reset to its own domain's clock, and the shim is part of the counted `vendor_impl` body. A legacy module with more than one clock is wrapped as a `crossing module` ([6.7](6_7_clocks_resets_crossings.md)) or not at all (decision Q180).
- Clause order. In a module with a body, `assumed(vendor_impl, ..)` comes before `impl vendor "<sv module>" [params(..)]`, which ends the module, as in a `crossing module` declaration ([6.7](6_7_clocks_resets_crossings.md)); an `inst` writes `impl` then `assumed(..)` ([6.3](6_3_module_inst_state_protocols.md)) (decision Q181).
- With a model. The map of a wrapped body is empty: the relation and the invariants are checked on the module's ports. `sim` and `twin(impl)` run it as [6.9](6_9_build_report_and_ledger.md) gives: no product engine executes the wrapped SV (decision GA-55), so the instance is stepped by its model, the run prints `vendor_body_by_model(<inst>)`, and the assumption stands unrefined. The rule that a missing external simulator is `M00122 program_missing` or `M00120 engine_missing` (decision Q237) no longer has a subject in simulation; it still holds for the flow engines (lithos 10.1; lithos 10.2, Engines; CANON K20).
- Without a model. A module with no `model`, or with an empty `model { }` (which means the same), may be wrapped: the wrap is the counted `vendor_impl` assumption with its `expires:`, its outputs are unconstrained inputs in every proof that reads them, the build report prints `wrapped without model: <module>`, and the release policy row `wrap_without_model` (`report` by default, `error` refuses the release) decides whether a release accepts it (decision Q558). A module that std policy requires to have a model (above) still needs one (`G70103 model_required`).
- Sources. The SV file that declares the module `impl vendor` names, and every file it reads at elaboration (`include` files, `$readmemh` images, a package file), are sources the galena package lists: `lithos.lock` hashes them like any source, the build report lists their paths and hashes, and no version pin applies, since they are not std or vendor IP and `G90106 ip_version_unpinned` does not name them (decision Q179). The wrapped SV must be accepted by the pinned Yosys front end; a construct it rejects is reported with the Yosys message under `P00101 producer_input_unsupported`. VHDL is not a source language in v0 or v0.5: a VHDL block is converted once to Verilog outside lithos (for example `ghdl --synth --out=verilog`), the result is the `impl vendor` source, and the conversion command and the converter's version and hash are written in the `because:` of its `assumed(vendor_impl, ..)`; a VHDL wrapper is v1 ([6.15](6_15_v0_cut_and_tiers.md)).
- Timing exceptions. A v0 build cannot take vendor IP that needs its own timing exceptions (a multicycle path or a false path the IP's documentation asks for): constraints come only from crossing primitives, `pin_map`, `fabric` and `require multicycle(..)` ([6.7](6_7_clocks_resets_crossings.md)), and a pasted line is `G90103 raw_constraint`. A target-kit cell row that declares the exceptions its cell requires, which galena then emits, is v1 (decision Q93).
- Generated clocks. A clock generated inside vendor IP (a memory controller's `ui_clk`) has no spelling in v0; the one clock form is a source with an owner through `fabric` ([6.7](6_7_clocks_resets_crossings.md)), so a design that needs one is outside v0. An attested target-kit fact for an IP-generated clock is v1 (decision Q95).
- Vendor-owned top. In v0 galena owns the top and wraps the blocks that do not move; a galena module placed under a vendor-owned top is not a v0 configuration (the emitted SV is plain and builds without lithos, but nothing is promised about it beyond [6.9](6_9_build_report_and_ledger.md), One semantic). From v0.5 one galena design may be exported as a block under a Vivado or Quartus top with a stable port list and a crossings manifest ([6.15](6_15_v0_cut_and_tiers.md), Block export; decision Q183 as amended by GA-12).

A wrapped legacy counter with a model (the worked migration step: the model costs four lines and buys the refinement monitor in every `sim` and `twin(impl)` run):

```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
        invariant count_is_n: count == n;
    }
    assumed(vendor_impl, because: "legacy pulse_count.sv rev 4, board-proven", expires: "2027-06-01")
    impl vendor "pulse_count";
}
```

The same module without its `model { .. }` block also compiles, prints `wrapped without model: pulse_count`, and leaves `count` an unconstrained input to every proof that reads it.

**Versions.** A std module is versioned with the std package and a kit cell with its target kit, and the build report lists both pins. `policy.dep_waivers` is the ceiling on the waivers written inside dependency packages (lithos 4.6) and waives nothing; a vendor impl is waived only through its `assumed(vendor_impl, ..)` clause. A std or vendor-IP module without a pinned version is `G90106 ip_version_unpinned`. Importing a parameterized module from another package (`use pkg.name;` then `name#(..)`) elaborates it inside the importing design, so the build report records the package version and the elaboration arguments together. In v0 a package version is its pin and nothing more: version ranges and compatibility rules across packages are not part of v0 (decision Q54).

**Unwritten bodies.** `impl todo;` compiles with a generated stub that drives every output at the model's initial observable values when a model exists, else at the type's zero (`false`, `0`, empty `?T`); consumers see the module through its declared ports at grade `contract` (chapter 4, 4.6), and a release refuses a `todo` body (`G70105 todo_at_release`).

**No synthesis from a model.** Galena is RTL only: a model is never synthesized, and there is no high-level-synthesis schedule (`impl derived schedule(ii, latency) of model`) at any tier (decision Q11). The one generator that writes an impl is the plant-solver lowering below, and it lowers a regolith discrete plant, not a galena `model`.

## Plant-solver lowering

**Position.** A plant solver is a fabric lowering of a regolith discrete plant, not synthesis from a galena `model`. Regolith owns discretisation and range analysis; galena owns a fixed-point `impl` whose relation to the regolith dynamics is `encloses within(eps)`. Galena authors no plant number. The lowering (`lower plant`, `num: auto`) is v1; the `profile test_rig` that may contain a rig plant is v0.5 with a hand-authored plant (CANON K26; [6.9](6_9_build_report_and_ledger.md), [6.15](6_15_v0_cut_and_tiers.md)).

**Input carry.** `plant: Plant<s>` is authored by the system author (cuprite for drives) and pinned literally with `#fit=<n>`. Galena reads it through regolith as a `discrete_plant` view:

| Field | Source |
|---|---|
| `A_d[m], B_d[m], C, D` per mode `m`, affine entries | regolith `ss` with `.zoh` or `.tustin` |
| mode table: an `enum` over (gate pair; the chopper's gate pair when the plant composes a `chopper`, cuprite 7.13, Plant composer, and the `brake` input of the plant form there; sign of phase current) | the plant author; galena checks exhaustiveness (`G40102 match_not_exhaustive`) |
| state and product ranges | the regolith interval engine |
| step `ts` | requested by galena, accepted by regolith only if `ts` keeps the plant author's `valid` box and stability; a step for which the stability certificate of lithos 4.9 returns `unknown` is refused (fail closed); the certificate concerns the plant's discrete model, whose stability class `ts` must not change (an unstable plant stays unstable; this is not a claim that the plant is stable) |
| `unmodelled { .. }` | the plant carry, copied unchanged; galena adds its own terms (Terms the lowering adds, below) |

**Form.**

```galena
module pmsm_plant(gates: bits<6> at cap_dom, brake: bits<2> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>, theta: out turn<16>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(
        ts: 500ns,                       // must satisfy ts.cycles_in(step_dom, .down) >= schedule latency
        num: fixed<i23, frac: 18>,                    // or `num: auto(max_bits: 24)`: widths from intervals
        schedule: serial(macs: 2),
        modes: table,                    // per-mode matrices in ROM
    )
    encloses within(derived);           // eps derived from the lowering's terms, never typed by hand; a lowered module has no body and ends with `;`
```

| Rule | Statement |
|---|---|
| L1 output | the output is an ordinary galena impl (an `enum` plus `match` mode machine, a `matvec` schedule, ROM); it appears in the build report with its lowering, versioned with galena and the target kit |
| L2 widths | fixed point only, with every state and accumulator range proved from intervals; otherwise `G60401 range_unprovable` names the offending signal (refuse rather than guess) |
| L3 budget | `latency(schedule) <= ts.cycles_in(step_dom, .down)`, else `G50301 solver_step_overrun`; area is checked against `budget` ([6.7](6_7_clocks_resets_crossings.md)) |
| L4 step ratio | if the controller's carrier period divided by `ts` is below 10 the lowering refuses with `G60402 step_too_coarse` (waivable by a counted waiver, which adds a `delay` term); between 10 and 100 it adds a `delay` term ([B] Typhoon HIL documentation, FAQ on the simulation time step: N > 10 acceptable, N > 100 high fidelity) |
| L5 switches | the lowering supports per-mode matrices; the constant-admittance L/C switch model ([B] Ould Bachir et al., IPST 2011) is a registered alternative lowering in v1 |
| L6 relation | the generated solver is `side plant` and its relation is `encloses within(eps)` against the regolith dynamics it discretises |
| L7 profile | a solver lowering is legal only under `profile test_rig` ([6.9](6_9_build_report_and_ledger.md)); it can never reach a release image (`G70201 rig_logic_in_release`) |

**Terms the lowering adds** (every eps is a set of terms, rule R2):

| Term | Kind | retire |
|---|---|---|
| discretisation error of `.zoh` at `ts` | `add_out` (bound from regolith) | `proof` |
| quantisation of states and coefficients | `add_out` per observable | `proof` (interval) |
| gate edge time quantised to capture resolution | `delay` at most one capture period | `proof` |
| one-step solver latency `ts + pipeline` | modelled in the solver as a deterministic delay (CANON K9), not a term | -- |
| mode decided at the step boundary (intra-step switching) | `dyn`, `band(0..=ts * slew.wc)` of the switched observable | `closed(derived)` (CANON K9, K34; a nonzero band, never `exact`); scoped to the rig relation (`pmsm_plant encloses drive_a within(derived)`) only: it bounds `simulated(rig)` results and never enters release `bench_residuals` or release `hil_debt`. A rig result on a claim whose margin is below this width stays unproved. ARTEMIS-style intra-step interpolation, which narrows the band, is v1 |
| parasitics, thermal and saturation effects the plant author omitted | inherited from the plant carry | as authored |

A derived band of width 0 is `exact` (closed, not refused) only when its derivation is a `Proof@1` cited `source(proof(<name> | <id>))` (CANON K34 `proof_ref`; CANON K9 exact rule); `R26328 widening_zero` applies only to an authored or underivable zero width; a term with no retire is not legal (CANON K9, K10). An authored `retire: closed(derived)` is `R26327 widening_unretirable` (CANON K34). A new mode set in a solver's `#fit` chain is a new subject (`R26329 structure_change_in_fit_chain`), and an unpinned `lower plant(..)` read is `R26332 fit_unpinned` (CANON K7).

**Sensor emulation.** Synthesizable `bind` modules (SPI ADC slave, sigma-delta modulator, quadrature or hall generator, encoder) emulate the sensors the controller reads, only under `profile test_rig`. Each declares its part facet from cuprite and adds `unmodelled` terms for anything the facet has that the emulator omits (noise, INL, conversion jitter), default `retire: bench`. The std emulators (`std.emul.*`) are v1 ([6.15](6_15_v0_cut_and_tiers.md)).

**Vector observables and device-model guards (decisions N14-M222, N14-M223).** `within(eps)` on a `vec` or `mat` observable is per component: every component differs by at most `eps`, and `eps` is one value or a value of the same shape. A module that exports `device_model` has pairwise disjoint action guards; two actions enabled in one step are `G70110 device_model_guard_overlap`. `DeviceModel.composition: .single | .product` is reserved, and v0 writes `.single`.

---
Up: [galena index](README.md) | Prev: [6.3 Module, inst, state, protocols](6_3_module_inst_state_protocols.md) | Next: [6.5 Protocols, waves and properties](6_5_protocols_waves_properties.md)
