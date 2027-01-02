+++
id = "01MAP503GMY11B3Y8PV3KV61D2"
title = "A push-pull output on an open-drain net is refused"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:37Z"
updated = "2027-01-02T05:43:27Z"
idempotency_key = "plan-1-0-U-031"
aliases = ["plan U-031"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/contention.rs", "crates/cuprite/cuprite-board/src/conduct.rs", "conformance/cuprite/C50303*/**", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/net_type.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/net_type.rs"]

[[acceptance]]
text = "`net n: open_drain { a.o, b.o, c.i, r.p2 }` with two push-pull outputs is C50303 at `n`; cup accepts it today with exit 0 and does not list it as unchecked. The four cases of C50303 run, the ones behind a resistor, a resistor array and a level-shifting FET included; the ten examples pass."
bound = true
+++

Part of: Every signal of a board has one driver and a defined level.

Rules: 7.3 net; 7.5 E3.

Red test: conformance/cuprite/C50303_net_type_mismatch.

Codes: C50303.

check_contention skips every net that is not push_pull or analog (contention.rs:159). Trap: quad_fc binds pb7, whose row says push_pull, `as i2c1.sda` on an open_drain net: an I2C function is an open-drain output. Ways through parts: conduct.rs.
