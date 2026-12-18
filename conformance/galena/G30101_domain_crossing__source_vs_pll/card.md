# `G30101 domain_crossing` -- source-direct domain against a PLL domain of the same source

Status: current; red until the compiler checks it.

- Rule: A source-direct domain and a PLL output of the same source are unrelated; a crossing primitive is required (6.7, Related clocks).
- Refuse (`refuse/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on raw {
    state r: u8 = 0;
    if go { r = 1; }                          // cap is a PLL output, raw the source: still a crossing
    q = r;
}
```
- Accept (`accept/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on raw {
    state r: u8 = 0;
    let go_s = ff_sync#(stages: 2, dst: raw)(go, init: false, reset: dst);
    if go_s { r = 1; }
    q = r;
}
```
