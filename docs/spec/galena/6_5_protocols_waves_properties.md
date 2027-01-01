Up: [galena index](README.md) | Prev: [6.4 Model and impl](6_4_model_and_impl.md) | Next: [6.6 Pipes](6_6_pipes.md)

# 6.5 Protocols, waves and properties

Status: current

The `proto` noun and its layer ownership are lithos chapter 3, 3.6, Protocols; galena owns the `cycle` layer: two directed `faces`, `rules` (single-domain temporal properties), `transactions` (named cycle sequences) and `wave` literals. The chapter 3 `Apb3` declaration is the reference example; galena exports the cycle layer of every exported proto as the `bus_proto` carry (6.10), which quartzite `speaks`.

**Crossing as a unit.** A proto port lives in one domain and crosses only through a primitive that takes the whole proto (`handshake`, `async_fifo`, [6.7](6_7_clocks_resets_crossings.md)). Synchronizing one face field is `G30103 protocol_split_crossing`, because the fields then arrive on different cycles and the transaction the rules describe no longer exists on the other side.

```galena
let v_b = ff_sync#(stages: 2, dst: b)(src.fwd.valid, init: false, reset: none);   // G30103 protocol_split_crossing: src is Stream<u8> at a
let q_b = async_fifo#(T: u8, depth: 16, stages: 2, dst: b)(src, reset: write_side);  // ok: the transfer crosses whole
```

**Waves.** A `wave` is the chapter 3 lexer token class (3.2): lanes separated by `;`, one character per cycle, lanes of equal length (`R10320 wave_lanes_ragged`), signals of one domain (`G30104 wave_two_domains`). A test drives a face from a wave and expects a face to match one: `drive` names the face, while `expect` names the face's captured trace, `<face>.wave matches <wave>`, with the face on the left and the wave literal on the right; `matches` compares only the lanes the wave names (face fields it does not name are not checked) and prints a lane-by-lane diff on failure; a trace shorter than the wave fails, as `G60101 require_failed` with the witness `trace ends at cycle <n>` (decision N14-L681). A data lane written `sig<-arg` takes its value from a transaction argument (chapter 3, 3.6, Waves): `drive` takes an applied wave, `Apb3.write(0x400, 1).wave`, and the bare wave is `T20103 wave_args_unbound`; `expect` takes the bare wave, with those lanes don't-care. The same literal is the protocol's documentation and the waveform quartzite checks its captured traces against.

```galena
// slave: the Apb3 slave under test, an `inst` of the design; its port is `bus: Apb3`,
// so under `for slave` the faces are `bus.req` and `bus.rsp`
test apb_write for slave runs [sim, twin(impl)] {
    drive bus.req: Apb3.write(0x400, 1).wave;
    expect acks: bus.rsp.wave matches Apb3.write.wave;
}
```

`<Proto>.<name>.wave` selects the wave namespace of the proto (`Apb3.write` is the transaction, `Apb3.write.wave` its wave literal, `Apb3.write(0x400, 1).wave` the wave of the applied transaction). A `drive` on a face uses only the lanes of that face; an `expect` matches only the lanes of the other face, so one literal serves both sides of the test. The `runs [..]` list names the run forms of 6.9, Tests (`sim`, `twin(model)`; `twin(impl)` from v0.5); a test listing several forms runs the same stimulus on each, and the refinement monitor of its `sim` and `twin(impl)` runs compares them with the model (6.9, Tests).

**Boundary-only observation.** Values are observed at clock edges only: a test, a monitor, a wave and `why` see the committed value of every signal after each edge, and there are no delta cycles. The simulation-phase bugs (a testbench sampling between two assignments of one cycle, a race between processes) have no spelling.

**Assumptions are named rules.** A property over a proto port is proved under that proto's rules with the shared assumption clause (chapter 3, 3.6, Obligations):

```galena
require apb_ok: always not slave.bus.rsp.pslverr given Apb3.rules;
```

A `require` whose property is refuted, in simulation, BMC (bounded model checking: every behaviour up to a stated depth searched for a counterexample, [6.9](6_9_build_report_and_ledger.md)) or by the solver, is `G60101 require_failed` with the witness trace; an unproved one stays `unproved: <what is missing>`, where `<what is missing>` is a reason of the closed list of lithos 2.4.3 (`missing_fairness` included, below).

**Immediate checks in logic.** An impl body may state `assert cond;` and `cover cond;` as immediate checks over the current cycle's committed values: simulation and formal evaluate them, synthesis strips them, and a failed `assert` is `G60101 require_failed` with the trace. `assume` is legal only in a property block (`rules` or `require .. given`); an `assume` in an impl body is `G20402 assume_in_impl`, because an assumption inside logic would let the design vouch for its own environment.

**Liveness has no fairness.** `eventually p` is checked over finite traces without a fairness assumption, so a property that needs the other side to eventually act (a handshake whose consumer may stall forever) stays `unproved: missing_fairness`. galena has no fairness declaration; the bounded form `eventually (p) within <n>cycles` is the way to state a response, and it is the only form of `eventually` that passes or proves. In simulation a run that ends before `p` holds is `incomplete(duration)` (lithos chapter 4, 4.9), never a pass.

One assumption set serves every engine: in simulation the rules run as monitors on the driving side (a test stimulus that breaks one is a test error, not a pass), BMC and the k-induction producer take the same rules as constraints, so a formal run cannot assume what the simulation never checked. Each rule becomes an obligation on whoever drives the other face, a galena module or a quartzite `speaks` driver, proved there or reported `unproved: <rule>`.

`implies` is a property-layer word operator (chapter 3, 3.2): `a implies b` is `not a or b`; it binds looser than `and`, `or` and `not`, and tighter than the temporal prefixes `always`, `never`, `eventually` and `next`, so `always a implies b` is `always (a implies b)`. It is legal only inside `rules` and `require`, never in logic, and does not chain (`a implies b implies c` needs parentheses).

**Single-domain properties.** A property, rule or `require` names signals of one domain; temporal operators take the property's domain: `always`, `never`, `eventually`, `until` and `within` are the temporal operators of the expectation grammar (lithos chapter 11, 11.2; `until` is infix and `within` a suffix, both unrelated to `implies`, so mixing them needs parentheses), and galena layers the cycle-based `next`, `stable(x)`, `x.rose()`/`x.fell()` and `past(x, k)` on them, counting cycles of that domain (`past(x, k)` is the value of `x` `k` cycles earlier; in the first `k` cycles after reset a `bool` `past(..)` is `false`, so a rule whose antecedent is a `past(..)` holds vacuously there; a `past(..)` of a non-`bool` `x` read in those cycles has no value and is refuted as `G60101 require_failed` with the witness `history shorter than k`; and `stable(x)` is `false` in the first cycle after reset, since there is no history to compare (fail closed, decision N14-L681)); so `a.rose()` with `a` from another clock is not a convention to remember but a type error: `G30105 property_two_domains`. A property about a crossing is written on one side of the primitive, over its synchronized output; a formal check of that side reads the primitive's output under the primitive's transfer rules (`given <inst>.rules`, 6.9, Formal grades; decision Q313).
