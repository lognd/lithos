Status: current

Rule: 7.3 bridges, decision N14-L623: a `high[i]` or `low[i]` element may be a list of paralleled FETs on one gate net (no current-share credit in v0); a paralleled FET on another channel's gate net is refused.

Refused, `C52601 bridge_netlist_mismatch`: `net g_al: push_pull { drv.gla, q[1].g, q[6].g }` (src/board.cup)

Fix: `net g_ah: push_pull { drv.gha, q[0].g, q[6].g }` (src/board.cup)
