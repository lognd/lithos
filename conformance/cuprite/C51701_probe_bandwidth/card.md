Status: current

Rule: E17 (v0.5): a testpoint on a timing-checked net declares `bandwidth >= k * 0.35 / t_r_min` (`k` 5 by policy default); `sda1.rise_time.wc.lo` = 0.8473 x 2.178kohm x 15pF = 27.7ns (trace only: a facet gives pin capacitance as a maximum), so `tp_sda` needs at least 63.2MHz.

Refused, `C51701 probe_bandwidth`: `testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 1MHz }` (src/board.cup)

Fix: `testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }` (src/board.cup)
