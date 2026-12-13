# A71. `G60302 read_during_write_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A71. `G60302 read_during_write_missing``.

- Bug class: A memory with no stated read-during-write behaviour, left to the target to pick.
- Evidence: (no mined commit; rule from 6.3, Memories)
- Naive galena (`refuse/src/main.gln`):
```galena
module tbl_m(q: out u32) on sys {
    mem tbl: mem<u32, 1024> { kind: .block, read_latency: 1cycles, ports: [rw] };
    // ..
}
```
- Expected: `G60302 read_during_write_missing`, layer galena stage 6 (memories), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module tbl_m(q: out u32) on sys {
    mem tbl: mem<u32, 1024> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old };
    // ..
}
```
- Why better: Old-data versus write-first differs between block RAM families; writing `read_during_write` makes simulation and silicon agree by declaration.
