# A61. `G30201 sync_stages_unsafe`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A61. `G30201 sync_stages_unsafe``.

- Bug class: A one-flop synchronizer.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
module sync1(a: bool at async(btn), q: out bool) on sys {
    q = ff_sync#(stages: 1, dst: sys)(a, init: false, reset: dst);
}
```
- Expected: `G30201 sync_stages_unsafe`, layer galena stage 3 (synchronizers), emitter `galena`, at `src/main.gln:2:18`.
- Correct galena (`accept/src/main.gln`):
```galena
module sync1(a: bool at async(btn), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
```
- Why better: One flop gives a metastable value no settling time; two stages is the floor, written, never defaulted, and not waivable.
