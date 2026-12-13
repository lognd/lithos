# A84. `G90101 target_cannot_honor`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A84. `G90101 target_cannot_honor``.

- Bug class: A PLL output frequency no multiplier and divider of the kit can reproduce exactly.
- Evidence: (no mined commit; rule from 6.7, PLL search)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 123.456MHz, buffer: .global } },   // 123.456 / 100 needs a divider beyond the part's range
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Expected: `G90101 target_cannot_honor`, layer galena stage 9 (target kit), emitter `galena`, at `src/main.gln:3:38`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 125MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: `at` is exact or refused, with the nearest achievable frequencies named, so a dead-time or baud count is never derived from a frequency the PLL does not make.
