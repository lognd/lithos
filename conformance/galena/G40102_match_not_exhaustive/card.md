# A63. `G40102 match_not_exhaustive`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A63. `G40102 match_not_exhaustive``.

- Bug class: A state decode that forgets one state, leaving its output a latent latch.
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
enum Tx { .idle, .start, .data, .stop }
module tx_line(st: Tx, line: out bool) on sys {
    line = match st { .idle => true, .start => false, .data => false };   // .stop missing
}
```
- Expected: `G40102 match_not_exhaustive`, layer galena stage 4 (match), emitter `galena`, at `src/main.gln:3:12`.
- Correct galena (`accept/src/main.gln`):
```galena
enum Tx { .idle, .start, .data, .stop }
module tx_line(st: Tx, line: out bool) on sys {
    line = match st { .idle => true, .start => false, .data => false, .stop => true };
}
```
- Why better: A missed transition is a non-exhaustive `match`, refused with the missing value, instead of an inferred latch found in synthesis warnings.
