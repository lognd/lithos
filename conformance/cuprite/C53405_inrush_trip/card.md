Status: current

Rule: Protection check (7.9): a device does not trip inside the inrush band of its load; fixture `fx_fuse_5a_ff` clears 29A in 0.3ms..=1ms, inside the 2ms inrush window of `vin`; `fx_fuse_5a_t` needs 50ms or more.

Refused, `C53405 inrush_trip`: `part f1: fx_fuse_5a_ff;` (src/board.cup)

Fix: `part f1: fx_fuse_5a_t;` (src/board.cup)
