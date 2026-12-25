+++
id = "01MA55VPR9CYRJRKGG3N1QXEP1"
title = "const integer out of range for its declared type is refused (Q25102 const_not_fit_destination)"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T18:15:36Z"
updated = "2026-12-25T06:45:07Z"
labels = ["creates:crates/quartzite/quartzite-front/tests/const_range.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/tests/const_range.rs"]

[[acceptance]]
text = "const n: u8 = 300; refuses with Q25102 const_not_fit_destination; 255 ok, 256 refused; i8 -128 and 127 ok, 128 and -129 refused"
bound = true
+++
