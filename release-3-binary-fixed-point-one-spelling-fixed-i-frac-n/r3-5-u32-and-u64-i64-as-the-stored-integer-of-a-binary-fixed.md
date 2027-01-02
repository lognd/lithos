+++
id = "01MANRGQMB7BRCR30M9BKPM9EC"
title = "R3-5 u32 and u64, i64 as the stored integer of a binary fixed"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2026-12-25T04:49:30Z"
updated = "2027-01-02T17:36:48Z"
idempotency_key = "designer-r3-5"
labels = ["designer-r3", "standalone"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "changelog.d/01MBA0WIDE5TORED1NTEGERS0A1.added.md", "crates/quartzite/qz/tests/examples.rs", "changelog.d/01MBA0W5K3R9T2XB7C4D6E8F1G.added.md"]

[[links]]
kind = "blocked-by"
target = "01MANRGPYV8P72QWSN84QW1NFS"

[[acceptance]]
text = "a form that is not built for 64 bits stops as not built and is never stepped past"
bound = true

[[acceptance]]
text = "fixed<u32, frac: 32>, fixed<i64, frac: 40> and fixed<u64, frac: 64> are read as a parameter and a .to(..) target in a fn with the exact intervals of quartzite 8.1.1, add and convert in a fn; fixed<u32, frac: n> and fixed<i64, frac: n> are read as a task static (compare, add and u64 in a task: ~N51ZEAH)"
bound = true
+++

Answer (d) of message 0019: a gap between text and reader that is older than this release. May wait behind the other releases. Red test: wide_stored_integers.

Standalone: Release 3 of the designer (messages 0018, 0019): binary fixed point has one spelling
