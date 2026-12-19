Status: current

Rule: 7.5 E26 clause 4: a driver facet with no `phase_sh` role skips the switch-node check and names `bridge_phase_pin:<bridge>` on the `not checked` line; clauses 1 to 3 still run.

Refused, `C52601 bridge_netlist_mismatch`: `net g_bh: push_pull { drv.glb, q[2].g }` (src/board.cup); `net g_bl: push_pull { drv.ghb, q[3].g }` (src/board.cup)

Fix: `net g_bh: push_pull { drv.ghb, q[2].g }` (src/board.cup); `net g_bl: push_pull { drv.glb, q[3].g }` (src/board.cup); the accept side compiles and `lithos check` prints `bridge_phase_pin:br`
