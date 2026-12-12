Status: current

Rule: Rail load (7.11, decision N14-C69): a `Power.dc.out` port whose `vin` role is a rail member adds its authored `i` to the rail load in every mode.

Refused, `C50601 current_rating`: `part u1: fx_reg150;` (src/board.cup)

Fix: `port out3v3: Power.dc.out { i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup)
