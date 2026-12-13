# A49. `G22201 stage_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A49. `G22201 stage_mismatch``.

- Bug class: A pipe expression mixing a stage-1 value with a stage-0 input.
- Evidence: (no mined commit; rule from 6.6)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    y.data @ 2 = p @ 1 + c.data @ 0;          // operands at stages 1 and 0
}
```
- Expected: `G22201 stage_mismatch`, layer galena stage 2 (pipes), emitter `galena`, at `src/main.gln:3:26`.
- Correct galena (`accept/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;                  // carried to stage 1 beside p
    y.data @ 2 = p @ 1 + c1 @ 1;
}
```
- Why better: The stage index makes the retiming bug (an operand one register late) a type error at the expression, not a wrong sample on the bench.
