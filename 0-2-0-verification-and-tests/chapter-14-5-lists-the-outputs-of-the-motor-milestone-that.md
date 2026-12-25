+++
id = "01MAP51TY0V8GTWNVK2GN6461C"
title = "Chapter 14.5 lists the outputs of the motor milestone that the tools of 1.0 print"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:34Z"
updated = "2026-12-25T08:28:34Z"
idempotency_key = "plan-1-0-V-135"
aliases = ["plan V-135"]
labels = ["1.0", "area-v", "creates:tools/tests/test_pages_of_1_0.py"]
scope = ["docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md", "tools/tests/test_pages_of_1_0.py"]

[[acceptance]]
text = "For bldc_esc 14.5 names check without an error, the image, the four passed tests, the release refused with its open rows, and equal bytes of a second build, each with its command. The outputs about forged proof files, loops of carries and identification are gone."
bound = false
+++

Part of: The text says what 1.0 does and nothing else.

Rules: lithos 14.5.

Red test: tools/tests/test_pages_of_1_0.py::test_each_output_of_14_5_names_its_command.

Rulings: V-Q14 (docs/spec/quartzite/1.0/RULINGS.md).

M2 is done when these outputs are printed on the gated host: a script runs the commands and compares. The image of bldc_esc has 19164 bytes on main, its README says 18628.
