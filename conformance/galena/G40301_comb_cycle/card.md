# A107. `G40301 comb_cycle`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A107. `G40301 comb_cycle``.

- Rule: no combinational cycle (6.3). Refuse: `module t(led: out bool) on sys { let a = not b; let b = a; led = a; }`. Accept: `state b: bool = false; b = not b; led = b;`.
