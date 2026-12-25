+++
id = "01MA41BADVQ7N2R1Q9615MD0D7"
title = "T0 hello print: red conformance cases (stubs) for the hello path"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-18T07:37:30Z"
updated = "2026-12-25T06:44:05Z"
labels = ["creates:conformance/quartzite/_toolchain/e2e/hello_print/**", "creates:conformance/quartzite/Q43005_linear_value_used_twice__uart_used_after_split/**", "creates:conformance/quartzite/Q34001_effect_waits_in_interrupt__print_in_handler/**", "creates:conformance/quartzite/Q43101_handle_op_wrong_typestate__print_on_rx/**", "creates:conformance/quartzite/_pending/HELLO_T0_not_built.md", "creates:docs/notes/HELLO_T0_GAPS.md", "creates:changelog.d/**"]
scope = ["conformance/quartzite/_toolchain/e2e/hello_print/**", "conformance/quartzite/Q43005_linear_value_used_twice__uart_used_after_split/**", "conformance/quartzite/Q34001_effect_waits_in_interrupt__print_in_handler/**", "conformance/quartzite/Q43101_handle_op_wrong_typestate__print_on_rx/**", "conformance/quartzite/_pending/HELLO_T0_not_built.md", "docs/notes/HELLO_T0_GAPS.md", "changelog.d/**"]

[[acceptance]]
text = "conformance_lint is clean; every new hello-path case is a stub or an expected-red from-source case, none silently green; no Rust or spec edit"
bound = true
+++
