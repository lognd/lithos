# A39. `G20102 missing_width_kind`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A39. `G20102 missing_width_kind``.

- Bug class: A width-bearing parameter with no width kind, leaving the zero-width case undefined.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module any_set#(w where w in 1..=64)(x: bits<w>, q: out bool) on sys {
    q = x.any(empty: false);
}
```
- Expected: `G20102 missing_width_kind`, layer galena stage 2 (kinds), emitter `galena`, at `src/main.gln:1:17`.
- Correct galena (`accept/src/main.gln`):
```galena
module any_set#(w: pos where w in 1..=64)(x: bits<w>, q: out bool) on sys {
    q = x.any(empty: false);
}
```
- Why better: `pos` or `nat` says whether zero is a legal width; with no default the author decides once whether the empty bus exists, instead of finding out at the instance that hits it.
