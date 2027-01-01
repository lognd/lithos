+++
id = "01MA5E2RPQEPYD0V94R8J4C8D4"
title = "E2a C50201 undriven_input: a signal net with an input member has a driver in every case (cuprite-board undriven.rs)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T20:39:16Z"
updated = "2027-01-01T19:21:04Z"
labels = ["erc", "creates:crates/cuprite/cuprite-board/src/undriven.rs", "creates:crates/cuprite/cuprite-board/tests/undriven.rs"]
scope = ["crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/facet.rs", "conformance/cuprite/C50201_undriven_input*/**", "changelog.d/*", "crates/cuprite/cuprite-board/src/undriven.rs", "crates/cuprite/cuprite-board/tests/undriven.rs", "conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp"]

[[acceptance]]
text = "C50201 is raised, at the net, for a signal net whose non-analog input members have no driver in some case of the case space (mode, switch position), naming net, case and floating_ok; a sole bidirectional pin is not its own driver; a tri_state pin drives only bound as gpio.out; a pull counts; assumed(floating_ok, because, expires) admits the net and a waiver missing a field is refused; every full C50201 signal-net case and every accept side of the checked corpus passes (cuprite-board undriven and corpus tests)"
bound = true
+++
