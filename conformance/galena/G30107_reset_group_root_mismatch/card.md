# A57. `G30107 reset_group_root_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A57. `G30107 reset_group_root_mismatch``.

- Bug class: A reset group whose members come from two unrelated reset sources.
- Evidence: (no mined commit; rule from 6.2, Reset group row, and 6.7)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: power_on, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }      // roots board.btn_rst and power_on
```
- Expected: `G30107 reset_group_root_mismatch`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:7:1`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
```
- Why better: A reset group promises that its members assert together; that holds only for one root source, and the group is what lets a `handshake` treat both sides as reset at once.
