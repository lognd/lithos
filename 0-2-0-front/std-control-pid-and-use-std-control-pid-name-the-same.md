+++
id = "01MAP50RKBXQME02BF05CYTWE1"
title = "`std.control.pid` and `use std.control.{pid};` name the same function"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:27:58Z"
updated = "2026-12-25T08:27:58Z"
idempotency_key = "plan-1-0-F-112"
aliases = ["plan F-112"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z93FJN4HQFK9VB73TDAH"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9C8X65KQFNK22ZWMHE7"

[[acceptance]]
text = "The motor program builds the same image with `std.control.pid(..)` and with the `use` line and `pid(..)`; `pid(..)` without the line is refused and says which line to write; a function `pid` of the program beside the `use` line is R20202."
bound = false
+++

Part of: A program is split over files and packages without a surprise.

Rules: lithos 3.6 Imports.

Red test: quartzite-front::items::a_std_function_is_named_by_path_or_by_use.

Today the `use` line is accepted and does nothing: `pid(..)` behind it is still not a function of the program. `std_fn` in decl.rs maps both spellings already; rich.rs asks for the first segment `std`.
