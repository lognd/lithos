# A103. `G30203 sync_source_unregistered`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A103. `G30203 sync_source_unregistered``.

- Rule: the source of `ff_sync` is a register output (6.7). Refuse (in `module m(a: bool, b: bool, y: out bool at cap) on sys`): `let y_c = ff_sync#(stages: 2, dst: cap)(a and b, init: false, reset: dst);`. Accept: `state ab: bool = false; ab = a and b;` and cross `ab`.
