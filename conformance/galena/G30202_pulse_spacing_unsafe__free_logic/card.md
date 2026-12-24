# `G30202 pulse_spacing_unsafe` -- pulse_sync fed by free combinational logic

Status: current; red until the compiler checks it.

- Rule: A source that is combinational logic of port inputs matches no provable spacing shape (6.7, Provable spacing shapes); the call needs an explicit `min_gap:`.
- Refuse (`refuse/src/main.gln`):
```galena
module kick_x(kick: bool at cap, en: bool at cap, kick_s: out bool) on sys {
    let g = kick and en;                      // free logic: no provable spacing shape
    kick_s = pulse_sync#(stages: 2, dst: sys)(g, reset: group);
}
```
- Accept (`accept/src/main.gln`):
```galena
module kick_x(kick: bool at cap, en: bool at cap, kick_s: out bool) on sys {
    let g = kick and en;                      // free logic: no provable spacing shape
    kick_s = pulse_sync#(stages: 2, dst: sys)(g, reset: group, min_gap: 5cycles);
}
```
