+++
id = "01MAP5WMXN6ZN2JZNR3G5QYRDH"
title = "The register rows of a block file agree with the maker's register file, or the difference has a reason"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:12Z"
updated = "2026-12-25T08:43:12Z"
idempotency_key = "plan-1-0-H-015"
aliases = ["plan H-015"]
labels = ["1.0", "area-h", "creates:tools/facts/compare.py", "creates:tools/facts/test_compare.py", "creates:tools/facts/explained.tsv"]
scope = [".github/workflows/ci.yml", "tools/facts/compare.py", "tools/facts/test_compare.py", "tools/facts/explained.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP5WGKD40DJEMT64H86VZ16"

[[acceptance]]
text = "`python3 -I tools/facts/compare.py <part file> <vendor file>` compares base address, offset, bits, access, reset value and interrupt number of each row with the SVD file of the STM32G474 and of the RP2040; a list in the repository gives the reason for each difference that stays; a bit that is moved by one is found."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1b.

Red test: tools/facts/test_compare.py::a_bit_moved_by_one_is_found.

Rulings: H-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

The part file is typed from the manual and the SVD is the second reading: never make one from the other. SVD files have errors too, then the manual decides. If the file may not lie in the repository, CI keeps its hash and the result.
