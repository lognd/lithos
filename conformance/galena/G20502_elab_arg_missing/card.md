# A100. `G20502 elab_arg_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A100. `G20502 elab_arg_missing``.

- Rule: an elaboration parameter with no inference rule needs an argument (6.3). Refuse: `inst u = std.uart(tx: board.tx, rx: board.rx) on sys;` (no `baud:`). Accept: `std.uart#(baud: 115_200)(..)`.
