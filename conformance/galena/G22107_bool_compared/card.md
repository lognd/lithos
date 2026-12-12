# A48. `G22107 bool_compared`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A48. `G22107 bool_compared``.

- Bug class: Comparing a `bool` against a literal, the double-negation trap of active-low code.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys {
    q = a == false;
}
```
- Expected: `G22107 bool_compared`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys {
    q = not a;
}
```
- Why better: `true` always means asserted, so `a` or `not a` is the whole vocabulary and a comparison against a literal cannot hide an inverted polarity.
