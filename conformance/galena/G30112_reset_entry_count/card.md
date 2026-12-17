# A52. `G30112 reset_entry_count`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A52. `G30112 reset_entry_count``.

- Bug class: A clock domain with two reset entries, so its registers have no single reset.
- Evidence: (no mined commit; rule from 6.2, Domains are types, Domain binding row)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles },
             aux_rst: { from: board.btn_rst, sync: sys, stretch: 64cycles } },   // second reset for sys
    target: lattice.ecp5@0,
}
```
- Expected: `G30112 reset_entry_count`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:5:14`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: A domain is the pair (clock, reset); one reset entry per clock makes the reset every `state` returns to unambiguous.
