# A51. `G30101 domain_crossing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A51. `G30101 domain_crossing``.

- Bug class: A control signal from one clock domain used directly as a path condition in another.
- Evidence: (no mined commit; rule from 6.2, Domains are types, and 6.7)
- Naive galena (`refuse/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on sys {
    state r: u8 = 0;
    if go { r = 1; }                          // path condition at cap, block on sys
    q = r;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30101 domain_crossing`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:3:8`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on sys {
    state r: u8 = 0;
    let go_s = ff_sync#(stages: 2, dst: sys)(go, init: false, reset: dst);
    if go_s { r = 1; }
    q = r;
}
```
- Why better: Every node carries its domain, path conditions included, so the unsynchronized control path that lints miss one expression shape at a time is one rule.
