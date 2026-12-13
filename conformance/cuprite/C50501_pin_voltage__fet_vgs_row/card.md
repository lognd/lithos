Status: current

Rule: E5 and 7.10 (decision N14-C86): a FET channel is `rds_on` only at a gate drive at or above the `vgs` its row is stated at; the gate tied to ground gives `|v_gs|` 4.75 V..=5.25 V, so `fx_pfet_std` conducts by its 2.5 V row (up to 800 mohm, not the 10 V row), and at 1 A the switched rail drops to 3.95 V, below the 4.5 V `operating` low end of `u2.vdd`.

Refused, `C50501 pin_voltage`: `part q1: fx_pfet_std;` (src/board.cup)

Fix: `part q1: fx_pfet_ll;` (src/board.cup)
