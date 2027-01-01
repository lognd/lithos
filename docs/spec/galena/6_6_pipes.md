Up: [galena index](README.md) | Prev: [6.5 Protocols, waves and properties](6_5_protocols_waves_properties.md) | Next: [6.7 Clocks, resets and crossings](6_7_clocks_resets_crossings.md)

# 6.6 Pipes

Status: current

A pipe (v0.5; 6.15) is a `module` whose header states `latency n ii m` after `on d` (`latency n`: a result appears n cycles after its input; `ii m`, the initiation interval: a new input may enter every m cycles) and whose body indexes values by stage. It is a module flavour, not a level, so it has no head word of its own: the head `pipe` is retired (decision GA-45; lithos 3.A), and every rule of a module header (6.3) holds. The header clause order is `on d`, `latency n ii m`, `depth <= <n>levels`, `side ..`. The stage index `x @ k` is galena-only and legal only in a body whose header states `latency`; it is not part of the shared spine of lithos chapter 3, because no other language has a cycle index.

```galena
module mac#(w: pos where w in 1..=32)(a: Stream<u<w>>, b: Stream<u<w>>, c: Stream<u<2*w>>,
                                      y: out Stream<u<2*w+1>>)
    on sys latency 2 ii 1 depth <= 6levels {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);    // u<2*w>, registered at the stage boundary
    let c1 @ 1 = c.data @ 0;                // carried to stage 1 beside p
    y.data @ 2 = p @ 1 + c1 @ 1;            // u<2*w> + u<2*w> is u<2*w+1>
}
```

| Rule | Statement |
|---|---|
| Stage index | `x @ k` is `x` at stage `k`; it is a postfix operator that binds tighter than every binary operator (the regmap offset `@` of [6.8](6_8_register_map.md) is a different position, a field declaration); a value defined at stage `k` from operands at stage `k - 1` gets a register at the boundary; operands of one expression share one stage, else `G22201 stage_mismatch`; a stage index outside `0..=latency` (a negative `k`, a `k` past the latency, an output with no stage index) is refused at stage 2 as a stage out of range, a different mode from `G22201 stage_mismatch`, which is a mismatch between operands (decision N14-L680) |
| Stage binding | in a pipe body `p.data` names the payload `p.fwd.data` of the proto port `p` (`Stream<T>`, 6.3) at the stage it transfers; `let name @ k = e;` defines `name` at stage `k` (and `y.data @ k = e;` drives an output at stage `k`); `e` must be at stage `k - 1` (a register sits at the boundary) or at `k` (no register); it declares the stage, it does not index an existing value, and later uses write `name @ k` |
| Latency | the output stage must equal the declared `latency`; `y.data @ 3` under `latency 2` is `G22202 latency_mismatch` |
| Throughput | `ii 1` accepts a transfer every cycle; `ii` is at least 1, and `ii 0` is refused at stage 2 as a pipe `ii` conflict; a resource (a multiplier, a memory port) used by two stages closer than `ii` cycles is refused as the same conflict (decision N14-L680) |
| Backpressure | the whole pipe stalls while the output is not ready; inputs transfer together when all are valid and the pipe is not stalled; per-stage stall models are v1 |
| Depth | `depth <= <n>levels` bounds the logic levels between registers, counted exactly on the IR before mapping; the excess is `G50101 comb_depth_exceeded` with the path and a fix-it (add a stage on the reported path, or `#[galena.retime]`); `levels` is a registered dimensionless unit like `cycles` (chapter 3, 3.2), a fixed token whatever the count (`1levels`, `6levels`); its relation to slack is graded `estimated`; waivable by counted waiver only |
| Retiming | registers are written, never inferred; `#[galena.retime]` is an opt-in tool directive whose moves are printed in the build report (6.9, Timing claims) |

```galena
y.data @ 2 = p @ 1 + c.data @ 0;    // G22201 stage_mismatch: operands at stages 1 and 0; carry c to stage 1
```

```
G50101 comb_depth_exceeded  mac stage 1 -> 2: 8 levels, budget 6 (slack relation estimated)
  path: p @ 1 -> add u<2*w+1> carry chain -> y.data @ 2
  fix: add a stage on the reported path (latency 3), or enable #[galena.retime]
```

A std `matvec` (6.2, `vec` and `mat`) is a pipe whose `schedule: parallel | serial(macs: k)` argument fixes its `latency` and `ii`; the schedule is checked against the step that consumes it (the plant-solver budget rule L3 of [6.4](6_4_model_and_impl.md) is one such check).

## Plant solvers are pipes

A generated plant solver (`lower plant(..) as solver#(.., schedule: serial(macs: k), ..)`, v1) is defined in [6.4](6_4_model_and_impl.md), Plant-solver lowering. Its `matvec` schedule is a pipe in the sense of this section: the schedule fixes its `latency` and `ii`, and rule L3 there checks `latency(schedule) <= ts.cycles_in(step_dom, .down)` (`G50301 solver_step_overrun`). The solver's one-step latency is modelled in the solver as a deterministic delay, not an `unmodelled` term (CANON K9).
