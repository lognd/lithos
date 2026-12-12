# A102. `G20504 binding_duplicate`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A102. `G20504 binding_duplicate``.

- Rule: a port is bound once (6.3). Refuse: `inst e = std.quadrature#(shift: 2)(a: board.enc_a, a: board.enc_b, b: board.enc_b) on sys;`. Accept: remove the second `a:`.
