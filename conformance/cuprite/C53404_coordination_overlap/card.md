Status: current

Rule: Protection check (7.9, v0.5): an upstream and a downstream device's trip curves do not overlap at any current up to the downstream bus's `i_fault.k3.wc.hi`; fixture `fx_cb_1p_slow` overlaps the curve of `fx_cb_1p_main`, `fx_cb_1p_fast` clears below it.

Refused, `C53404 coordination_overlap`: `part q2: fx_cb_1p_slow;` (src/panel.cup)

Fix: `part q2: fx_cb_1p_fast;` (src/panel.cup)
