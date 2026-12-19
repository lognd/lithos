Status: current

Rule: 7.5 E26 clause 1: every FET of the element is on the channel's gate net.

Refused, `C52601 bridge_netlist_mismatch`: `part q[7]: fet_40v_2m5;` (src/board.cup); `inst br = std.half_bridges(driver: drv, high: [[q[0], q[6]], q[2], q[4]], low: [q[1], q[3], q[5]]);` (src/board.cup); `net g_bh: push_pull { drv.ghb, q[2].g, q[6].g }` (src/board.cup)

Fix: `net g_ah: push_pull { drv.gha, q[0].g, q[6].g }` (src/board.cup)
