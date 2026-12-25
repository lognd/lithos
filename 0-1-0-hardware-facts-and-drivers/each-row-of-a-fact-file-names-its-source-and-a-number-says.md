+++
id = "01MAP5WEPQAK2Y1TJKKMB3SA7V"
title = "Each row of a fact file names its source, and a number says what kind of number it is"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:06Z"
updated = "2026-12-25T08:43:06Z"
idempotency_key = "plan-1-0-H-011"
aliases = ["plan H-011"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/facts/syntax.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/mod.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "examples/*/pkgs/lib.st/**", "examples/*/pkgs/lib.arm/**", "conformance/quartzite/_fixtures/g4/**"]

[[acceptance]]
text = '`lsi: 29.5kHz..=34kHz limit source "DS12288 Rev 6, Table 45"` gives value, kind and source to whoever reads it; an address, a bit or a code without a kind is `exact`, any other number without one is `written`; one `source` line above a block of rows holds for all of them; no comment `// verified` is left in the G474 files.'
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1b; V-Q3.

Red test: quartzite-front::facts::a_row_gives_its_kind_and_its_source.

Rulings: H-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The kinds are those of V-Q3: exact, limit, typical, written, measured. `.cupp` files use the same words: agree with ~ZZ9V4CY (U-012). Start at the row reader in facts/syntax.rs. A script rewrites the ten copies. ~DZV0075 (V-072) and ~W0H5S7V (V-073) read this.
