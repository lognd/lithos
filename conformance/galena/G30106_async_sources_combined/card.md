# A56. `G30106 async_sources_combined`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A56. `G30106 async_sources_combined``.

- Bug class: Two asynchronous pins combined before synchronization, so the glitch of the OR is sampled.
- Evidence: (no mined commit; rule from 6.2, Domains are types, Async sources row)
- Naive galena (`refuse/src/main.gln`):
```galena
module enc_any(a: bool at async(enc_a), b: bool at async(enc_b), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a or b, init: false, reset: dst);   // combined, then synchronized
}
```
- Expected: `G30106 async_sources_combined`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:2:39`.
- Correct galena (`accept/src/main.gln`):
```galena
module enc_any(a: bool at async(enc_a), b: bool at async(enc_b), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst) or ff_sync#(stages: 2, dst: sys)(b, init: false, reset: dst);
}
```
- Why better: Each pin is its own asynchronous source; synchronizing each before combining keeps the combinational glitch out of the synchronizer input.
