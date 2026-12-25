+++
id = "01MAP521G7NSA7ZYNSYS8E44CS"
title = "A function takes a pin or a port; one copy is built for each one that it is called with"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:40Z"
updated = "2026-12-25T08:28:40Z"
idempotency_key = "plan-1-0-E-019"
aliases = ["plan E-019"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP520MKXY8B38AEGZMH2NGA"

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[acceptance]]
text = "`fn flash(p: &mut Pin[Output], on: bool) { p.set(on); }` called with two pins gives two units, each with the one store of its pin; the report names both copies, and two builds give them the same names."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 19.1; 19.1a.

Red test: quartzite-mid::graph::a_function_with_a_pin_is_built_once_for_each_pin.

Rulings: E-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

FnBind binds numbers only. Name a copy after the function and the path of the handle. What the header promises is the walk of R8-3 and R8-4. A handle never lies in a register or a variable. The operations and their headers come from ~HTV6ZGQ (E-056).
