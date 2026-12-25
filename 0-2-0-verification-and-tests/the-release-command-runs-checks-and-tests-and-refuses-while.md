+++
id = "01MAP5180PDRGW5V63R8CYHRMX"
title = "The release command runs checks and tests, and refuses while a row is failed or open"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:14Z"
updated = "2026-12-25T08:28:14Z"
idempotency_key = "plan-1-0-V-112"
aliases = ["plan V-112"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/release.rs", "creates:crates/quartzite/qz/tests/release.rs"]
scope = ["crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/src/cli.rs", "docs/using_qz.md", "conformance/lithos/R26343_residual_open_at_release/**", "crates/quartzite/qz/src/release.rs", "crates/quartzite/qz/tests/release.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZSS9KFPN76Q0TS0C602F"

[[links]]
kind = "blocked-by"
target = "01MAP4ZX2KF9G2E001FB3V1BHP"

[[links]]
kind = "blocked-by"
target = "01MAP4ZXBK18G33DEMS5JENSDF"

[[links]]
kind = "blocked-by"
target = "01MAP515724JCTNGFW69XSQX5W"

[[acceptance]]
text = "`qz build --release` on hello_blink ends with exit 0 when every row is answered. With one open row it is R26343, writes no release folder and prints each open row with the line or command that closes it. It takes no result of an earlier run except bench records."
bound = false
+++

Part of: A release is complete or refused.

Rules: 27.2; 27.4.

Red test: qz::release::one_open_row_refuses_the_release.

Codes: R26343.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`--release` is refused with M00113 today. Release and normal build give the same image (V-Q11): the command adds gate and folder and nothing else. Slug and text of R26343 change with the case.
