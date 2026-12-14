# A58. `G30108 pin_as_clock`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A58. `G30108 pin_as_clock``.

- Bug class: A data pin (an SPI slave clock) bound as a clock domain.
- Evidence: (no mined commit; rule from 6.7, Clocks come from the oscillator only)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, sck: { from: board.bus_sck, buffer: .global } },   // data field as a clock
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, sck_rst: { from: board.btn_rst, sync: sck, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Expected: `G30108 pin_as_clock`, layer galena stage 3 (clocks), emitter `galena`, at `src/main.gln:3:84`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },   // bus_sck oversampled in sys (f_sys >= 4 * f_sck)
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: A pin clock has no oscillator band and no derived constraint; oversampling it in a board-clocked domain keeps every edge inside the one timing model galena proves.
