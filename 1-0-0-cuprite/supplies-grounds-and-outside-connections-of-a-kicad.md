+++
id = "01MAP54WAEJJ38YW11WAAQQYP3"
title = "Supplies, grounds and outside connections of a KiCad schematic follow from the parts on the nets"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:13Z"
updated = "2026-12-25T08:30:13Z"
idempotency_key = "plan-1-0-U-174"
aliases = ["plan U-174"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/nets_in.rs", "creates:crates/cuprite/cuprite-interchange/tests/nets_in.rs"]
scope = ["crates/cuprite/cuprite-interchange/src/nets_in.rs", "crates/cuprite/cuprite-interchange/tests/nets_in.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54R42PZGQRJDAAFM4H3RR"

[[links]]
kind = "blocked-by"
target = "01MAP54SSN3K68T15RZN1VKMEZ"

[[acceptance]]
text = "A net with a ground pin is a ground, a net with a supply pin a supply; its source is the output of a part, or a connector whose field `lithos.supply` says `4.75V..5.25V, 500mA`; a net named +3V3 without a source is an open row that asks for one: a name is never a fact; two grounds joined by nothing stay two."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.12; 7.3 rail, ref.

Red test: cuprite-interchange::nets_in::a_net_name_is_never_a_fact.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

KiCad does not export its power flags (references that start with #). `power_in` pins of a symbol without a file count for grounds only when their name is GND, VSS or AGND: list that as an assumption.
