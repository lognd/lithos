Status: current

Rule: A `bridge` declaration must match the netlist through the gate-driver and FET pin roles (ERC row E26).

Refused, `C52601 bridge_netlist_mismatch`: `net g_bh: push_pull { drv.glb, q[2].g }` (src/board.cup); `net g_bl: push_pull { drv.ghb, q[3].g }` (src/board.cup)

Fix: `net g_bh: push_pull { drv.ghb, q[2].g }` (src/board.cup); `net g_bl: push_pull { drv.glb, q[3].g }` (src/board.cup)
