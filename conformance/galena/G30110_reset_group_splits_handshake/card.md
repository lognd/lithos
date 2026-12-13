# A60. `G30110 reset_group_splits_handshake`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A60. `G30110 reset_group_splits_handshake``.

- Bug class: A handshake whose two sides are reset by unrelated resets, so an in-flight request is lost on one side and held on the other.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
module xfer(src: Stream<u16> at cap, y: out Stream<u16>) on sys {
    let h = handshake#(stages: 2, dst: sys)(src, reset: group);   // no reset_group holds sys_rst and cap_rst
    h -> y;
}
```
- Expected: `G30110 reset_group_splits_handshake`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:8:13`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
module xfer(src: Stream<u16> at cap, y: out Stream<u16>) on sys {
    let h = handshake#(stages: 2, dst: sys)(src, reset: group);
    h -> y;
}
```
- Why better: Putting both sides under one reset group makes a one-sided reset impossible by declaration, which is the only way a request in flight is neither lost nor duplicated.
