Status: current

Rule: Safe loads (7.3, decision N14-C74): a driver whose facet states no `reset` state for its pin is taken as driving the other level in `firmware_absent`, so a `safe` net behind it is not at its off level.

Refused, `C50201 undriven_input`: `net heater_en: push_pull { u5.q0, l.i } safe(off: low);` (src/board.cup)

Fix: `part u5: fx_sr_rst;` (src/board.cup)
