# A20. `C53724 settle_window_unproved`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A20. `C53724 settle_window_unproved``.

- Bug class: A window row on an RTL-PWM board with no galena proof (no `std.sampler`).
- Evidence: (no mined commit; rule from 6.11.1.2 and CANON K2).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module foc() on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(.., start: pwm.valley);   // no sampler: no settle_window proof
}
```
- Fixtures: cuprite row `require duty_max i_a: <= board.i_a.duty_max_allowed proved_by galena:foc_current`.
- Expected: `C53724 settle_window_unproved`, layer kernel ledger join on the CANON K2 row, emitter `kernel(ledger_join)`, at `src/main.gln:5:66`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module foc() on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst loop = std.sampler#(carrier: pwm, lead: 0s)(done: false);
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(.., start: loop.sample);
}
```
- Why better: The window is a proof obligation with a named prover; a missing proof is a refusal at the join, never an implicit pass.
