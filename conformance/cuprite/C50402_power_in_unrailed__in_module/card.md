Status: current

Rule: The flat board (7.3): E4 is asked of it. `ch.c.vdd` is a `power_in` pin and sits on the signal net `s`.

Refused, `C50402 power_in_unrailed`: `net d: inherited { din.sig, c.vdd }` in the module (src/board.cup)

Fix: put the pin on a rail that comes in through a `Power` port. (accept side, src/board.cup)
