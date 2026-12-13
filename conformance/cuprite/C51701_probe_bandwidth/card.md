Status: current

Rule: E17 (v0.5): a testpoint on a timing-checked net declares `bandwidth >= k * 0.35 / t_r_min` (`k` 5 by policy default), `t_r_min` the fastest edge over both directions; on the `open_drain` net `sda1` that is the driven fall, `t_f.lo` = 12ns of `u2.sda` and `u3.sda` (not the RC rise, 27.7ns; decision N14-C93), so `tp_sda` needs at least 5 x 0.35 / 12ns = 145.8MHz.

Refused, `C51701 probe_bandwidth`: `testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 1MHz }` (src/board.cup)

Fix: `testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 200MHz }` (src/board.cup)
