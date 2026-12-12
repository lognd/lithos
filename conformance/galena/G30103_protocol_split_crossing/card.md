# A53. `G30103 protocol_split_crossing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A53. `G30103 protocol_split_crossing``.

- Bug class: Synchronizing the valid bit of a stream alone, so data and valid arrive on different cycles.
- Evidence: (no mined commit; rule from 6.5, Crossing as a unit)
- Naive galena (`refuse/src/main.gln`):
```galena
module rx_flag(src: Stream<u8> at cap, v: out bool) on sys {
    v = ff_sync#(stages: 2, dst: sys)(src.fwd.valid, init: false, reset: dst);   // one face field crosses alone
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30103 protocol_split_crossing`, layer galena stage 3 (protocol crossings), emitter `galena`, at `src/main.gln:2:39`.
- Correct galena (`accept/src/main.gln`):
```galena
module rx_flag(src: Stream<u8> at cap, v: out bool) on sys {
    let q = async_fifo#(T: u8, depth: 16, stages: 2, dst: sys)(src, reset: write_side);   // the transfer crosses whole
    v = q.valid;
}
```
- Why better: A proto crosses only through a primitive that carries the whole transfer, so the transaction its rules describe still exists on the other side.
