+++
id = "01MA10BAHBX61NGE24VWK8604G"
title = "R5 split 3: task language bool and"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-17T03:22:18Z"
updated = "2026-12-25T06:41:52Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "docs/using_qz.md", "examples/*/README.md", "changelog.d/**", "conformance/lithos/R25301_kind_mismatch__and_number_operand/**"]

[[acceptance]]
text = "The bool operator 'and' reads in a task body (if conditions, let and state initialisers) as a new Expr::And over two bool operands, lowers to LIR, and a non-bool operand is refused R25301; Expr::And is frozen by a freeze test"
bound = true

[[acceptance]]
text = "enum, bool hyst, within..orelse, scalar const writes, u32 and 'or' stay refused by name (exit 3) and are listed in the decision row"
bound = true
+++
