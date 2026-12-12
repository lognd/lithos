Status: current

Rule: Release (7.20): a board with no `layout:` line releases as `unchecked`, which `check --release` refuses unless the board carries the counted waiver.

Refused, `C53602 layout_unchecked`: `board t rev a {` (src/board.cup)

Fix: `layout: none source "case fixture";` (src/board.cup)
