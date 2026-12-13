Status: current

Rule: E5 pair rows (7.3 `ratings`, decision N14-C87): a P-FET high-side switch on a 24 V rail with its gate tied to ground has `V(g) - V(s)` = -26 V..=-22 V, outside the `vgs` pair row `-20V..=20V` of `fx_pfet_g20`; no per-pin row sees it.

Refused, `C50501 pin_voltage`: `part q1: fx_pfet_g20;` (src/board.cup)

Fix: `part q1: fx_pfet_g30;` (src/board.cup)
