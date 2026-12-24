# report `fsm_uart_div_one_accept`

Status: stub (no `expect_report.txt` yet, 11.11); tier 0. Accept-only. The 6.3 sentence "`div == 1` removes `.start`" (enum and match bullet) does not hold for this module: at `div == 1` `.start` lasts one cycle; reported, not edited here.

- Rule: A counter whose range has one value is zero-width (6.2): it reads its one value, `tick == div - 1` is true every cycle, `+ 1` wraps to the same value, and the report prints `width 0` (6.3, decision N14-L701).
- Source: `src/main.gln`.
- Expected: the build report prints `tick` with `width 0`; the FSM table of `uart_tx.st` is the 6.3 excerpt (4 states, `others: none`, `.start` reachable); in simulation `edge` is high every cycle and one byte leaves in 10 cycles (start, 8 data bits, stop).
