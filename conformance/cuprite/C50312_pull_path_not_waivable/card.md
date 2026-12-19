Status: current; stub (provisional ruling, decision N14-L799; the diagnostic is not implemented yet)

Rule: E3 (decision N14-L799): a net that names `pull_path` (a port role, connector or cable position as a member, so a far side the board cannot see) carries an `assumed(pull_path, because:, expires:)` declaration. No waiver clears an unchecked far side in v0, so the declaration is refused `C50312 pull_path_not_waivable`.

Expected: exactly one `C50312 pull_path_not_waivable` at the declaration; the net keeps `pull_path` on the `not checked` line. The board body is added when the code lands.
