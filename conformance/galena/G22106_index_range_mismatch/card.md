# A47. `G22106 index_range_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A47. `G22106 index_range_mismatch``.

- Bug class: A 3-bit select into a 6-element array, leaving two select values with no defined result.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module pick(sel: u3, lanes: [6]u8, q: out u8) on sys {
    q = lanes[sel];                           // u3 has 8 values, the array 6
}
```
- Expected: `G22106 index_range_mismatch`, layer galena stage 2 (arrays), emitter `galena`, at `src/main.gln:2:15`.
- Correct galena (`accept/src/main.gln`):
```galena
module pick(sel: int<0..=5>, lanes: [6]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Why better: An index type that covers exactly the array length leaves no out-of-range select to define, so no tool picks a silent default.
