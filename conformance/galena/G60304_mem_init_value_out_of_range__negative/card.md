# `G60304 mem_init_value_out_of_range` -- negative

Status: current; red until the compiler checks it; `G60304 mem_init_value_out_of_range` is not yet a CODES.md row (RF registers it).

- Rule: Every `init` entry lies inside the range of `T`; an entry outside it or not a literal of `T` is `G60304 mem_init_value_out_of_range`; nothing is wrapped (6.3 `mem` row, decision N14-L702).
- Refuse (`refuse/src/main.gln`):
```galena
module lut_m(q: out u8) on sys {
    mem lut: mem<u8, 4> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: [1, -1, 3, 4] };
    // ..
}
```
- Accept (`accept/src/main.gln`):
```galena
module lut_m(q: out u8) on sys {
    mem lut: mem<u8, 4> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: [1, 0, 3, 4] };
    // ..
}
```
- Expected: `G60304 mem_init_value_out_of_range` at `src/main.gln:2:112`, emitter `galena`, stage 6.
