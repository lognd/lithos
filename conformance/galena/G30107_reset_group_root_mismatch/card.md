# A57. `G30107 reset_group_root_mismatch`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A57. `G30107 reset_group_root_mismatch``.

- Bug class: A reset group whose members come from two unrelated reset sources.
- Evidence: (no mined commit; rule from 6.2, Reset group row, and 6.7)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: board.osc at 100MHz via pll buffer global, cap: board.osc at 200MHz via pll buffer global },
    reset: { sys_rst: board.btn_rst release_sync sys stretch 16cycles, cap_rst: power_on release_sync cap stretch 16cycles },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }      // roots board.btn_rst and power_on
```
- Expected: `G30107 reset_group_root_mismatch`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:7:1`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: board.osc at 100MHz via pll buffer global, cap: board.osc at 200MHz via pll buffer global },
    reset: { sys_rst: board.btn_rst release_sync sys stretch 16cycles, cap_rst: board.btn_rst release_sync cap stretch 16cycles },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
```
- Why better: A reset group promises that its members assert together; that holds only for one root source, and the group is what lets a `handshake` treat both sides as reset at once.
