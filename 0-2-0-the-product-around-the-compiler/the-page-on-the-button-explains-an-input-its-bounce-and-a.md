+++
id = "01MAP51GB46JJ62AKPZ1GC73Z7"
title = "The page on the button explains an input, its bounce and a value that stays"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:23Z"
updated = "2026-12-25T08:28:23Z"
idempotency_key = "plan-1-0-D-204"
aliases = ["plan D-204"]
labels = ["1.0", "area-d", "creates:docs/tutorial/03_button.md"]
scope = ["docs/tutorial/03_button.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZJ81GRYKHS5N6P9X64CE"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVPATWMVCCW1YW5MB94Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[acceptance]]
text = "From blink to button in three steps, each of which builds: read the pin, see the LED flicker in the test because the contact bounces, write `debounce(20ms)`. One sentence says why `static` keeps its value and `var` does not."
bound = false
+++

Part of: The tutorial leads from the first LED to a motor, and CI types every line of it.

Rules: quartzite 10.2.

Red test: tools/tests/test_run_page.py::test_the_page_on_the_button.

Rulings: D-Q6 (docs/spec/quartzite/1.0/RULINGS.md).
