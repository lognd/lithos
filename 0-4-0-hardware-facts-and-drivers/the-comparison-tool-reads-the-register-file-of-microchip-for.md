+++
id = "01MAP5XE2HRJ2FY2Q9MT5V6D06"
title = "The comparison tool reads the register file of Microchip for both ATmega"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:38Z"
updated = "2026-12-25T08:43:38Z"
idempotency_key = "plan-1-0-H-071"
aliases = ["plan H-071"]
labels = ["1.0", "area-h", "creates:tools/facts/compare.py", "creates:tools/facts/test_compare.py", "creates:tools/facts/explained.tsv"]
scope = ["tools/facts/compare.py", "tools/facts/test_compare.py", "tools/facts/explained.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP5WMXN6ZN2JZNR3G5QYRDH"

[[links]]
kind = "blocked-by"
target = "01MAP5X9P9K4F7RCCR3MR5TSC2"

[[acceptance]]
text = "`compare.py` reads the ATDF files of the ATmega328P and the ATmega32U4; each register, bit, vector and fuse of both part files agrees with them or has a reason in the list; a vector number that is off by one is found."
bound = false
+++

Part of: The ATmega328P and the ATmega32U4 are described by fact files that the drivers read.

Rules: 16.1b.

Red test: tools/facts/test_compare.py::an_avr_vector_off_by_one_is_found.

Rulings: H-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

ATDF gives addresses in data space and names bits by a mask. It has no access kinds and few reset values: compare what it has and list what it lacks. Reset values stand in the line `Initial Value` of each register in the data sheet.
