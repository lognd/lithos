Status: current

Rule: 7.3 Objects: a board declares `boundary`, `derating`, `layout` and at least one `power_mode`.

Refused, `C53110 board_declaration_missing`: `board t rev a {` (src/board.cup)

Fix: `boundary { temp_amb: -20degC..=60degC source "case fixture" }` (src/board.cup)
