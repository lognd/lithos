# A101. `G20503 binding_positional`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A101. `G20503 binding_positional``.

- Rule: ports are bound by name; only a crossing primitive's first data argument is positional (6.3, 6.7). Refuse: `inst e = std.quadrature#(shift: 2)(board.enc_a, board.enc_b) on sys;`. Accept: `(a: board.enc_a, b: board.enc_b)`.
