# report `debounce_latency_band_lower_end`

Status: stub (no `expect_report.txt` yet, 11.11); tier 0. The fixture board carry with the 90 MHz ..= 110 MHz oscillator band is not written yet.

- Rule: The debounce latency band `[t, (n + 1) * dom.period.hi]`, `n = t.cycles_in(dom, .up)`, is an enclosure whose lower end `t` holds at every frequency of the domain band because `.up` takes the band's high frequency (6.3, decisions N14-L673, N14-L701).
- Source: `src/main.gln`.
- Expected: with `sys` at `100MHz +/- 10%` (90 MHz ..= 110 MHz, from the fixture board oscillator), `n = ceil(1us * 110MHz) = 110`; the report prints the latency band `1us ..= 111 / 90MHz` (1.2333.. us); at 90 MHz 110 cycles last 1.2222.. us >= 1us, so the lower end holds.
