# A85. `G90102 clock_region`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A85. `G90102 clock_region``.

- Bug class: A regional clock reaching loads outside its clock region.
- Evidence: (no mined commit; rule from 6.7, typed clock buffers)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, io: { from: board.osc, pll: 25MHz, buffer: .regional(near: board.osc) } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, io_rst: { from: board.btn_rst, sync: io, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, io_rst }
module blink(led: out bool) on io { state t: u24 = 0; t +%= 1; led = t[23:23] == 0b1; }
inst b = blink(led: board.led) on io;
```
- Fixtures: `pin_map` places `led` in a bank outside the clock region nearest `osc`.
- Expected: `G90102 clock_region`, layer galena stage 9 (clock regions), emitter `galena`, at `src/main.gln:3:115`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, io: { from: board.osc, pll: 25MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, io_rst: { from: board.btn_rst, sync: io, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, io_rst }
module blink(led: out bool) on io { state t: u24 = 0; t +%= 1; led = t[23:23] == 0b1; }
inst b = blink(led: board.led) on io;
```
- Why better: Placement belongs to cuprite, so the refusal names the pin assignments that put the load out of region (or offers `buffer: .global`) instead of failing in place-and-route.
