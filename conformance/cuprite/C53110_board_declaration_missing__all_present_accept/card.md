Status: current

Rule: 7.3 Objects: a board declares `boundary`, `derating`, `layout` and at least one `power_mode`; all four present is accepted, each absent one is its own `C53110 board_declaration_missing`.

Refused, `C53110 board_declaration_missing` four times, one per `what`: `board t rev a {` with none of the four lines (src/board.cup)

Fix: all four lines present (src/board.cup)
