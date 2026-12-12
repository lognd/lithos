# A67. `G60101 require_failed`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A67. `G60101 require_failed``.

- Bug class: An immediate check in logic that a reachable state breaks (a counter assumed to stop at 9).
- Evidence: (no mined commit; rule from 6.5, Immediate checks in logic, and 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
module bcd(q: out u4) on sys {
    state c: u4 wrap = 0;
    c +%= 1;
    q = c;
    assert c <= 9;                            // c reaches 10
}
```
- Expected: `G60101 require_failed`, layer galena stage 6 (requirements), emitter `galena`, at `src/main.gln:5:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module bcd(q: out int<0..=9>) on sys {
    state c: int<0..=9> wrap = 0;             // wraps 9 -> 0 by its type
    c +%= 1;
    q = c;
    assert c <= 9;
}
```
- Why better: A failed check is refuted with its witness trace, and `require` codes are never waivable; the fix moves the bound into the type, where it holds by construction.
