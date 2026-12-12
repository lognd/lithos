# A81. `C53710 driver_setting_restated`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A81. `C53710 driver_setting_restated``.

- Bug class: A galena design authoring the gate driver dead-time setting instead of reading the driver carry.
- Evidence: (no mined commit; rule from 6.10, imports rows, 6.11.1.3, and CANON K3, K6b)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
carry drv.driver_config: DriverConfig computed_from [] = { t_dead_drv: 50ns..=100ns };   // restates DriverConfig@1
```
- Expected: `C53710 driver_setting_restated`, layer galena stage 7, reader role (cuprite-owned code, CANON K3), emitter `galena`, at `src/main.gln:2:7`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
const t_dead_drv = board.drv.driver_config.t_dead_drv;   // the K6b dead-time proof reads the same carry
```
- Why better: The dead-time proof reads `DriverConfig@1` from the board; a second authored copy would let the proof and the driver disagree about the same register.
