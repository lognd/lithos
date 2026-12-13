# A70. `G60301 read_during_write_across_domains`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A70. `G60301 read_during_write_across_domains``.

- Bug class: A dual-clock memory that assumes a read-during-write result across unrelated clocks.
- Evidence: (no mined commit; rule from 6.3, Memories)
- Naive galena (`refuse/src/main.gln`):
```galena
module xbuf_m(q: out u8) on sys {
    mem xbuf: mem<u8, 512> { kind: .block, read_latency: 1cycles, ports: [w at cap, r at sys], read_during_write: .old };
    // ..
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G60301 read_during_write_across_domains`, layer galena stage 6 (memories), emitter `galena`, at `src/main.gln:2:96`.
- Correct galena (`accept/src/main.gln`):
```galena
module xbuf_m(q: out u8) on sys {
    mem xbuf: mem<u8, 512> { kind: .block, read_latency: 1cycles, ports: [w at cap, r at sys], read_during_write: .refused };
    // ..
}
```
- Why better: No target defines old or new data across unrelated clocks; `.refused` turns a same-address collision into a simulation fault with the cycle and address.
