# A65. `G50101 comb_depth_exceeded`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A65. `G50101 comb_depth_exceeded``.

- Bug class: A pipe stage with more logic levels than its declared depth budget.
- Evidence: (no mined commit; rule from 6.6, Depth row)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u32>, b: Stream<u32>, c: Stream<u64>, y: out Stream<u65>) on sys latency 2 ii 1 depth <= 6levels {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    y.data @ 2 = p @ 1 + c1 @ 1;              // 64-bit carry chain in one stage
}
```
- Expected: `G50101 comb_depth_exceeded`, layer galena stage 5 (structural timing), emitter `galena`, at `src/main.gln:1:102`.
- Correct galena (`accept/src/main.gln`):
```galena
#[galena.retime]                             // retiming spreads the carry chain over the added stage
module mac(a: Stream<u32>, b: Stream<u32>, c: Stream<u64>, y: out Stream<u65>) on sys latency 3 ii 1 depth <= 6levels {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;
}
```
- Why better: Levels are counted exactly on the IR before mapping, so a depth budget is checked at the source line instead of read off a place-and-route report.
