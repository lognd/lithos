Status: current

Rule: Protection check (7.9, v0.5, `std.facility`): a device's interrupting rating `icu` covers the prospective fault current `i_fault.k3.wc.hi` derived from the `z_src` chain; fixture `fx_mccb_10ka` breaks 10kA, `fx_mccb_36ka` 36kA, and the 20mohm grid source drives more than 10kA.

Refused, `C53401 interrupting_rating`: `part q1: fx_mccb_10ka { in: 100A, trip: fx_tmd_100 }` (src/panel.cup)

Fix: `part q1: fx_mccb_36ka { in: 100A, trip: fx_tmd_100 }` (src/panel.cup)
