+++
id = "01MAP553QBYC2MZJK7FF6Z4HQW"
title = "The file of each processor lists the connections without which the part does not run"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:21Z"
updated = "2026-12-25T08:30:21Z"
idempotency_key = "plan-1-0-U-063"
aliases = ["plan U-063"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-front/tests/minimum_connections.rs"]
scope = ["packages/**", "examples/*/pkgs/**", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-front/tests/minimum_connections.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6RQ24ZKJWA6948V18ET"

[[links]]
kind = "blocked-by"
target = "01MAP541D2CKKFM3NVZKJ1T7T9"

[[links]]
kind = "blocked-by"
target = "01MAP544XHREFAW2YJZ8TSCR9X"

[[acceptance]]
text = "For each of the four processors the part file names, with the page of the data sheet, the supply pins with their capacitors, the reset pin, the boot pins with the level for a normal start and the pins of the debug port. `lithos new --mcu` writes a board with exactly these lines, and `cup check` on it is open or refused only where a value has to be chosen."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: cuprite page 02.

Red test: cuprite-front::minimum_connections::each_processor_lists_them.

For D-033, a board of one's own that starts from an empty file. The list is data, no rule: the rules on supplies and resets stay as they are.
