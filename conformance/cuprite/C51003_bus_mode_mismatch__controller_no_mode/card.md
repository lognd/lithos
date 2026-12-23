Status: current

Rule: E10 (7.5, decision N14-L921): the controller (`fx_spi_c`, no `spi` row) states no mode and is not counted; only targets are compared. The accept side has two mode 0 targets and a controller with no mode: no `missing_fact` for the controller and no refusal.

Refused, `C51003 bus_mode_mismatch`: `part u5: fx_spi_m3;` (src/board.cup).

Fix: `part u5: fx_spi_m0;` (src/board.cup).
