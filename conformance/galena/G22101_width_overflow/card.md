# A44. `G22101 width_overflow`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A44. `G22101 width_overflow``.

- Bug class: An 8-bit sum assigned to an 8-bit result, dropping the carry silently.
- Evidence: (no mined commit; rule from 6.2, No width inference)
- Naive galena (`refuse/src/main.gln`):
```galena
module add8(a: u8, b: u8, sum: out u8) on sys {
    sum = a + b;                              // u<9> into u8
}
```
- Expected: `G22101 width_overflow`, layer galena stage 2 (widths), emitter `galena`, at `src/main.gln:2:11`.
- Correct galena (`accept/src/main.gln`):
```galena
module add8(a: u8, b: u8, sum: out u8) on sys {
    sum = (a + b).to(u8, .sat);
}
```
- Why better: Operators widen and only a named call narrows, so the overflow behaviour (wrap, saturate, check) is a written choice at the one place it happens.
