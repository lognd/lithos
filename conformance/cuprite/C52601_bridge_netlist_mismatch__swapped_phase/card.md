Status: current

Rule: 7.5 E26 clause 4, decision N14-L623: the source net of `high[i]` equals the drain net of `low[i]` and is distinct per channel.

Refused, `C52601 bridge_netlist_mismatch`: `net ph_a: analog { q[0].s, q[3].d, q[3].tab, drv.sha }` (src/board.cup); `net ph_b: analog { q[2].s, q[1].d, q[1].tab, drv.shb }` (src/board.cup); note `power_topology`

Fix: `net ph_a: analog { q[0].s, q[1].d, q[1].tab, drv.sha }` (src/board.cup); `net ph_b: analog { q[2].s, q[3].d, q[3].tab, drv.shb }` (src/board.cup)
