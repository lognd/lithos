+++
id = "01MAP5XH7612QG0E3PPNRQRR39"
title = "A release says whether its debug port stays open or is locked"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5XENDPDNAXQM0GCQNY1RN"
reporter = "logandapp"
created = "2026-12-25T08:43:41Z"
updated = "2026-12-25T08:43:41Z"
idempotency_key = "plan-1-0-H-256"
aliases = ["plan H-256"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "conformance/quartzite/Q08102*/**", "crates/quartzite/qz/tests/decisions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP5180PDRGW5V63R8CYHRMX"

[[links]]
kind = "blocked-by"
target = "01MAP5XDRKGYJV2G8NMZTPMCFS"

[[acceptance]]
text = "A release without the policy entry `release.debug_port: open | locked` is Q08102 at the policy; with `locked` the release folder holds the option value for protection level 1 of the G474 or the lock bits of an ATmega and the command that sets them; level 2, which nobody can undo, is refused; on the RP2040 `locked` is Q07009; the case runs."
bound = false
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 26; 27.2.

Red test: conformance/quartzite/Q08102_release_debug_policy_missing.

Codes: Q08102.

Rulings: H-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

RM0440 3.5.1 (levels), data sheets of both ATmega (lock bits). The image never locks itself: the tool does it after the bring-up has passed. At level 1 the part can still be erased, so a unit comes back. The entry joins the list of F-Q7.
