# A14. `G90107 freq_band_unknown`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A14. `G90107 freq_band_unknown``.

- Bug class: Reading `d.freq` of a domain whose frequency band cannot be derived.
- Evidence: (no mined commit; rule from 6.7, Oscillator facts and Domain frequency and events).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric { clocks: { sys: { from: board.osc, buffer: .global } }, reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } }, target: lattice.ecp5@0 }
module div() on sys { let n = (1 / 115200Hz).cycles_in(sys, .down); }
```
- Fixtures: `refuse/carries/cuprite_esc_f_r1_board_netlist.json` whose clock-role net `osc` has no frequency band; `accept/carries/` holds the same carry with `osc` at `100MHz +/- 50ppm` (the source is unchanged: the band is the board fact, never authored in galena).
- Expected: `G90107 freq_band_unknown`, layer galena stage 9 (target kit, domain frequency), emitter `galena`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric { clocks: { sys: { from: board.osc, buffer: .global } }, reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } }, target: lattice.ecp5@0 }
module div() on sys { let n = (1 / 115200Hz).cycles_in(sys, .down); }   // the accept board_netlist gives osc the band 100MHz +/- 50ppm
```
- Why better: Dividers and dead-time cycle counts derive from a frequency band; with no band there is no conservative rounding to do, so the build stops.
