Status: current

Rule: Rail load (7.11, decision N14-C90): a regulator's input pin carries the input current of the rail it sources; `v5` carries `u3` (60mA..=80mA) and `u2`'s input (`v3v3` load 60mA..=80mA plus `i_q` up to 60uA), up to 160.06 mA against the 100 mA `i_max` of `fx_reg5_100`.

Refused, `C50601 current_rating`: `part u1: fx_reg5_100;` (src/board.cup)

Fix: `part u1: fx_reg5_200;` (src/board.cup)
