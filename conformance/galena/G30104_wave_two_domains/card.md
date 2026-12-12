# A54. `G30104 wave_two_domains`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A54. `G30104 wave_two_domains``.

- Bug class: One wave literal whose lanes name signals of two clock domains.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
module echo(a: bool at cap, q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
test echo_t for echo runs [sim] {
    wave seen = "a _/~~~~ ; q ___/~~";        // a at cap, q at sys
    drive a: seq(false, true);
    expect follows: q.wave matches seen;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30104 wave_two_domains`, layer galena stage 3 (waves), emitter `galena`, at `src/main.gln:5:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module echo(a: bool at cap, q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
test echo_t for echo runs [sim] {
    wave seen = "q ___/~~";
    drive a: seq(false, true);
    expect follows: q.wave matches seen;
}
```
- Why better: One character is one cycle of one clock; a wave across two clocks has no cycle to count, so its comparison would depend on the simulator phase.
