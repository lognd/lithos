Status: current

Rule: E5 two-terminal ratings (decision N14-C88): the voltage across every two-terminal part with a voltage rating lies inside it at every case point; a 6.3 V capacitor across a 12 V rail is refuted at the steady point, with no supply event needed.

Refused, `C50501 pin_voltage`: `part c1: fx_cap_10u_6v3;` (src/board.cup)

Fix: `part c1: fx_cap_10u_25v;` (src/board.cup)
