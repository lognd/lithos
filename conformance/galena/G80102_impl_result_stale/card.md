# A83. `G80102 impl_result_stale`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A83. `G80102 impl_result_stale``.

- Bug class: A timing claim read from a place-and-route result of an older source.
- Evidence: (no mined commit; rule from 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { state r: bool = false; r = not a; q = r; }    // edited after impl_result was locked
require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `refuse/carries/impl_result.json` whose request hash names the previous source; `accept/carries/impl_result.json` from a rerun (`gln build`) of this source, which is otherwise unchanged.
- Expected: `G80102 impl_result_stale`, layer galena stage 8 (implementation result), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { state r: bool = false; r = not a; q = r; }
require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(top);
```
- Why better: The result is request-hashed, so a claim about a netlist that no longer exists is refused until the flow reruns, and the gutter falls back to `est`.
