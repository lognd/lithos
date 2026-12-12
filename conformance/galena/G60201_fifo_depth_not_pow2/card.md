# A69. `G60201 fifo_depth_not_pow2`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A69. `G60201 fifo_depth_not_pow2``.

- Bug class: An asynchronous FIFO with a depth that is not a power of 2, breaking the Gray-pointer full and empty logic.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
module rx(src: Stream<u8> at cap, y: out Stream<u8>) on sys {
    src -> q: async_fifo#(depth: 12, stages: 2, dst: sys)(reset: write_side) on_full block -> y;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G60201 fifo_depth_not_pow2`, layer galena stage 6 (FIFOs), emitter `galena`, at `src/main.gln:2:27`.
- Correct galena (`accept/src/main.gln`):
```galena
module rx(src: Stream<u8> at cap, y: out Stream<u8>) on sys {
    src -> q: async_fifo#(depth: 16, stages: 2, dst: sys)(reset: write_side) on_full block -> y;
}
```
- Why better: Gray pointers change one bit per step only over a power-of-2 range; the depth is refused, never rounded, so the buffer size in the source is the size built.
