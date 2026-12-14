# A50. `G22202 latency_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A50. `G22202 latency_mismatch``.

- Bug class: A pipe whose declared latency differs from the stage its output is written at.
- Evidence: (no mined commit; rule from 6.6)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;                       // output at stage 3
}
```
- Expected: `G22202 latency_mismatch`, layer galena stage 2 (pipes), emitter `galena`, at `src/main.gln:1:87`.
- Correct galena (`accept/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 3 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;
}
```
- Why better: The latency every consumer reads is the derived one; a stale declared number is refused instead of propagating into its consumers.
