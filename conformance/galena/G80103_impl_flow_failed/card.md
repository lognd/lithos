# A115. `G80103 impl_flow_failed`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A115. `G80103 impl_flow_failed``.

- Rule: an engine of the flow that exits nonzero ends the build and leaves no `impl_result` (6.7, 6.9). Refuse (the fabric fixture): a top whose one `state` is a shift register from an input pin to an output pin holding twice the flip-flops the fixture part's `utilization` table lists as available, under a `budget` that admits it, so nextpnr stops with a fatal error (exit 125). Accept: the same register at 64 bits.
- Fixtures: the fabric fixture; check verb `gln build` (the case runs the pinned flow of the kit version).
