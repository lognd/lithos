Status: current

Rule: Obligation rows (cuprite 7.3a): the subject of `require <kind> <subject>:` (a part for `part_temp`, a port for `drive_limit`, a chain for `duty_max`, a bridge for `dead_time`) is a name the board declares; any other word is `R20201 name_unresolved` at the word, never a silent accept. The case names part `j9`, the board has `j1`.

Refused, `R20201 name_unresolved`: `require part_temp j9: j9.temp <= 85degC;` (src/board.cup)

Fix: name the declared part `j1` (src/board.cup)
