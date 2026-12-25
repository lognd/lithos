+++
id = "01MANCXM9SAWGW3RP1C91CJ8EF"
title = "frob check: small findings (ERR002 obj json, COV001, PATH002, LOG001, DEAD001, DUP001, DRIFT001, LARGE001)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-25T01:26:50Z"
updated = "2026-12-25T06:49:38Z"
labels = ["standalone", "creates:crates/quartzite/quartzite-obj", "creates:docs"]
scope = ["crates/quartzite/quartzite-obj", "docs", "crates/lithos/lithos-io/src/lib.rs", "crates/lithos/lithos-io/tests/io.rs", "crates/quartzite/quartzite-corpus/src/lib.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/mod.rs", "crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-lir/tests/cfg.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/qz/tests/cli.rs", "crates/quartzite/qz/tests/examples.rs", "crates/regolith/regolith-carry/src/carry.rs", "crates/regolith/regolith-syntax/src/check.rs", "crates/regolith/regolith-syntax/src/expr.rs", "crates/regolith/regolith-syntax/src/semantic.rs"]

[[acceptance]]
text = "the listed frob check findings are gone with tests; behaviour fails closed"
bound = true
+++

Standalone: serial lane cleanup of check findings
