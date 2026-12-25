+++
id = "01MAK092NRRNDQS0VSB62Z3Z2C"
title = "R2-08: element type first checked by resolution (Q25715)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-24T03:07:25Z"
updated = "2026-12-25T06:48:45Z"
scope = ["conformance/quartzite/Q25715_element_type_not_first/card.md", "conformance/quartzite/Q25715_element_type_not_first__named_const_first/accept/src/main.qz", "conformance/quartzite/Q25715_element_type_not_first__named_const_first/card.md", "conformance/quartzite/Q25715_element_type_not_first__named_const_first/expect.toml", "conformance/quartzite/Q25715_element_type_not_first__named_const_first/refuse/src/main.qz", "conformance/quartzite/Q25715_element_type_not_first__named_consts_matrix/accept/src/main.qz", "conformance/quartzite/Q25715_element_type_not_first__named_consts_matrix/card.md", "conformance/quartzite/Q25715_element_type_not_first__named_consts_matrix/expect.toml", "conformance/quartzite/Q25715_element_type_not_first__named_consts_matrix/refuse/src/main.qz", "crates/quartzite/quartzite-front/src/items/elemorder.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/tests/diag.rs"]

[[acceptance]]
text = "a generic argument list is checked by resolution: first arg a type, later args integer constants; Q25715 element_type_not_first when a constant precedes a type"
bound = true
+++
