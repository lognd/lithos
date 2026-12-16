Status: current

Rule: Obligation rows (cuprite 7.3a, lithos grammar check 15): in `require <w> <subject>:` the word `<w>` is a row kind of `std.rows@n` (hard_fault, heartbeat, duty_max, progress, phase_limit, drive_limit, part_temp, dead_time, one_shot, stored); any other word is `R10201 syntax_unexpected` at the word. A one-word head `require <name>:` is a named claim and is legal.

Refused, `R10201 syntax_unexpected`: `require thermal j1: j1.temp <= 85degC;` (src/board.cup)

Fix: write the row kind `part_temp` (src/board.cup)
