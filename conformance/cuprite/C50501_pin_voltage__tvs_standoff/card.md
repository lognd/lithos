Status: current

Rule: E5 two-terminal ratings (decision N14-C88): a `tvs` reverse voltage is read against its stand-off `v_r` at every case point outside a supply event; a 5 V stand-off clamp across a 12 V rail conducts in normal operation.

Refused, `C50501 pin_voltage`: `part d1: fx_tvs_sa5;` (src/board.cup)

Fix: `part d1: fx_tvs_sa15;` (src/board.cup)
