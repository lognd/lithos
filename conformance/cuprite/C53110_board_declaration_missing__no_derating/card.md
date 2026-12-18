Status: current

Rule: 7.3 Objects: a board declares `boundary`, `derating`, `layout` and at least one `power_mode`.

Refused, `C53110 board_declaration_missing`: `board t rev a {` with no `derating` line (src/board.cup)

Fix: `derating: none;` (src/board.cup)
