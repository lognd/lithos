+++
id = "01MAP5X56Q1RPKE4NWX5MGTVVG"
title = "The cases about packages and repeated facts run on both sides"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:29Z"
updated = "2026-12-25T08:43:29Z"
idempotency_key = "plan-1-0-H-019"
aliases = ["plan H-019"]
labels = ["1.0", "area-h"]
scope = ["conformance/quartzite/Q07003*/**", "conformance/quartzite/Q07121*/**", "conformance/quartzite/Q26702*/**", "conformance/quartzite/Q26701*/**", "conformance/quartzite/Q26703*/**", "conformance/quartzite/Q26704*/**", "conformance/quartzite/Q26705*/**", "conformance/quartzite/Q26706*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP525JJDPYNYFBDCG1R7XTN"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "Q07003 refuses a board that states a limit of its processor again, Q07121 a peripheral on a clock that the part file does not have, Q26702 a use of `helper` that its package does not mark `pub`; the accepted side of each builds, and the list of pending cases is three lines shorter."
bound = false
+++

Part of: A fact file has one form for each fact, says where it comes from, and is checked before a driver reads it.

Rules: 16.1.

Red test: conformance/quartzite/Q26702_private_item_used.

Codes: Q07003 Q07121 Q26702.

Q07003 and Q07121 are checked in facts/build.rs and have stubs. Q26702 is the code for ~G1R7XTN (F-114), its number stands in the list of this area. Q26701 and Q26703 to Q26706 leave by F-Q5 and N-Q5: delete their directories.
