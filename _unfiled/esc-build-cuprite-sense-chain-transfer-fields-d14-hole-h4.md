+++
id = "01M9X0DTFMZMYSBFM0MXFQ7A9V"
title = "esc build: cuprite sense-chain transfer fields (D14, hole H4 cuprite half)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-15T14:06:43Z"
updated = "2026-12-25T06:39:52Z"
scope = ["crates/cuprite/**", "examples/bldc_esc/pkgs/**", "examples/blinky/pkgs/lib.st/**", "conformance/quartzite/_fixtures/g4/**", "conformance/cuprite/_fixtures/pkgs/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/**", "docs/spec_review/**", "changelog.d/**", "conformance/quartzite/_fixtures/**", "examples/blinky/pkgs/lib.ti/**"]

[[acceptance]]
text = "Each ADC-read chain publishes bits, unit, rails and a gain-keyed map (scale, zero, lsb, offset, range, gain_err, noise_floor) in the BoardNetlist sense_chain values (cuprite-board chain tests)"
bound = true

[[acceptance]]
text = "A chain whose facet row is absent publishes no transfer field; the transfer fields move no physical hash (cuprite-board chain tests)"
bound = true

[[acceptance]]
text = "Netlist and sealed fixtures follow the fixture facet rows (qz examples, regolith-carry seal_fixtures)"
bound = true
+++
