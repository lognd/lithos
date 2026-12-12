# A62. `G40101 match_overlap`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A62. `G40101 match_overlap``.

- Bug class: Two `match` arms that both claim one value, so arm order silently decides.
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
module dec(x: int<0..=3>, q: out u8) on sys {
    q = match x { 0..=2 => 1, 2..=3 => 2 };   // 2 is in both arms
}
```
- Expected: `G40101 match_overlap`, layer galena stage 4 (match), emitter `galena`, at `src/main.gln:2:31`.
- Correct galena (`accept/src/main.gln`):
```galena
module dec(x: int<0..=3>, q: out u8) on sys {
    q = match x { 0..=2 => 1, 3 => 2 };
}
```
- Why better: Arms are disjoint, so the reader never has to know a priority rule; the solver names the overlapping value.
