# A82. `G80101 impl_timing_failed`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A82. `G80101 impl_timing_failed``.

- Bug class: A timing claim refuted by the locked place-and-route result.
- Evidence: (no mined commit; rule from 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `refuse/carries/impl_result.json` (`seed: 1`) with worst setup slack `-0.8ns` on path `acc -> y`; `accept/carries/impl_result.json` from the run of the accept source, in which the product `acc` is registered before `y`, with worst setup slack `+1.1ns` (above the kit's `timing_margin` of 0.5 ns).
- Expected: `G80101 impl_timing_failed`, layer galena stage 8 (implementation result), emitter `galena`, at `src/main.gln:1:9`.
- Correct galena (`accept/src/main.gln`):
```galena
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);   // same claim; the accept design registers `acc` before `y` (src/dp.gln)
```
- Why better: Timing is a claim checked against a hash-pinned result, with the failing path named, not a log line someone read once.
