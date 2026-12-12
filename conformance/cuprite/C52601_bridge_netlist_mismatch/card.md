Status: current

Rule: A `bridge` declaration must match the netlist through the gate-driver and FET pin roles (ERC row E26).

Refused, `C52601 bridge_netlist_mismatch`: `net g_bl: analog { drv.gate_hi_out[1], q[3].gate }` (src/board.cup)

Fix: `net g_bl: analog { drv.gate_lo_out[1], q[3].gate }` (src/board.cup)
