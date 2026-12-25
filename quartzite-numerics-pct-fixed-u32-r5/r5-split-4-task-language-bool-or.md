+++
id = "01MA12KP1W5WABA26M5JK682K0"
title = "R5 split 4: task language bool or"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T04:01:50Z"
updated = "2026-12-25T06:41:53Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/using_qz.md", "examples/*/README.md", "changelog.d/**", "conformance/lithos/R25301_kind_mismatch__or_number_operand/**"]

[[acceptance]]
text = "The bool operator 'or' reads in a task body as a new Expr::Or over two bool operands, lowers to LIR, a non-bool operand is refused R25301, a and b or c stays R10205; Expr::Or is frozen by a freeze test"
bound = true

[[acceptance]]
text = "enum, bool hyst, within..orelse, scalar const writes and u32 stay refused by name (exit 3) and are listed in the decision row"
bound = true
+++
