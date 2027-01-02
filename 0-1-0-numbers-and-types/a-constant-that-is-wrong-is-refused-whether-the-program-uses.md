+++
id = "01MAP4Z89BTB99AF5H3ABEXZNF"
title = "A constant that is wrong is refused, whether the program uses it or not"
type = "bug"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 2
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:09Z"
updated = "2027-01-02T20:18:00Z"
idempotency_key = "plan-1-0-N-003"
aliases = ["plan N-003"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/tests/numerics.rs", "conformance/lithos/R25403_interval_as_number/**", "conformance/lithos/R25705_shape_mismatch/**", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[acceptance]]
text = "`const a: [3]u8 = [1, 2];` and `const a: [2]u8 = [1, 2, 3];` are R25705, `const b: bool = 5;` and `const c: [2]u8 = [1, true];` are R25301, `const d: mV<u16> = 1V..=2V;` is R25403 and `const e: u16 = f(3);` without a function `f` is R20201; today `qz check` takes all six with exit 0."
bound = false
+++

Part of: The first programs can write the numbers of their first page.

Rules: 3.1; 14.0; lithos 4.5.

Red test: quartzite-front::numerics::a_wrong_constant_is_refused_even_unused.

Codes: R25403 R25705.

`check_value` in decl.rs says nothing about a form it does not know. A form is read, refused with a code, or `not built`; silence is never an answer. fade needs the length check for its table.
