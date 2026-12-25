# A76. `G70105 todo_at_release`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A76. `G70105 todo_at_release``.

- Bug class: A placeholder body shipped in a release build.
- Evidence: (no mined commit; rule from 6.4, Unwritten bodies)
- Naive galena (`refuse/src/main.gln`):
```galena
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    impl todo;
}
```
- Fixtures: the case runs `lithos check --release --format json` (the code fires only in a release build).
- Expected: `G70105 todo_at_release`, layer galena stage 7 (release), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    impl { y = x; }
}
```
- Why better: A `todo` body compiles with a stub so the rest of the design can be checked, and the release gate refuses it, so a stub never ships.
