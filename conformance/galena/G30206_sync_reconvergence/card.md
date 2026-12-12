# A106. `G30206 sync_reconvergence`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A106. `G30206 sync_reconvergence``.

- Rule: synchronized bits of one source domain do not meet in one expression (6.7). Refuse (`s0`, `s1` states at `cap`): `let both = ff_sync#(stages: 2, dst: sys)(s0, init: false, reset: dst) and ff_sync#(stages: 2, dst: sys)(s1, init: false, reset: dst);`. Accept: one `handshake` carrying the pair.
