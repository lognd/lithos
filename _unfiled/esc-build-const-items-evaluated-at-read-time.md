+++
id = "01M9WY2CRPPS9W8Z99RGMDEY6P"
title = "esc build: const items evaluated at read time"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-15T13:25:31Z"
updated = "2026-12-15T13:54:16Z"
scope = ["docs/spec_review/D11_D15_esc_handles.md", "conformance/quartzite/_toolchain/src/unsupported/item_const.qz", "crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/tests/handles.rs", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "A const whose value is an int, quantity, variant, constructor call, interval, list or bool is evaluated at read time and carried in Items.consts; it is not deferred and the mid does not refuse it"
bound = true

[[acceptance]]
text = "A const whose value form is not evaluated stays deferred and the mid refuses it at its line; qz build of the ESC now stops at the first shared item"
bound = true
+++
