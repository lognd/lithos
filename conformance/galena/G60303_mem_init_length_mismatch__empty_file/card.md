# `G60303 mem_init_length_mismatch` -- empty_file

Status: current; red until the compiler checks it; `G60303 mem_init_length_mismatch` is not yet a CODES.md row (RF registers it).

- Rule: A `mem` `init` holds exactly `n` entries; an `init` of any other length is `G60303 mem_init_length_mismatch`; nothing is padded, truncated or wrapped (6.3 `mem` row, decision N14-L702).
- Refuse (`refuse/src/main.gln`):
```galena
module lut_m(q: out u8) on sys {
    mem lut: mem<u8, 4> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: "data/lut.txt" };
    // ..
}
```
- Accept (`accept/src/main.gln`):
```galena
module lut_m(q: out u8) on sys {
    mem lut: mem<u8, 4> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old, init: "data/lut.txt" };
    // ..
}
```
- Refuse fixture `data/lut.txt` (0 lines, empty file).
- Accept fixture `data/lut.txt` (4 lines).
- Expected: `G60303 mem_init_length_mismatch` at `src/main.gln:2:108`, emitter `galena`, stage 6.
