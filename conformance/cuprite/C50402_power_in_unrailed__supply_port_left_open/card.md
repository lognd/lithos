Status: current

Rule: The flat board (7.3): a pin alone behind a role in `nc` goes to `nc` with it, but never a supply pin: the net stays and the row reads it.

Refused, `C50402 power_in_unrailed`: `unused { b.sup.vin }: nc;`, and `rail v from sup.vin { u.vdd }` in the module (src/board.cup)

Fix: the board feeds the port. (accept side, src/board.cup)
