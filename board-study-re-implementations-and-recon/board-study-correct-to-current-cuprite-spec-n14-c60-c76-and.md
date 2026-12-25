+++
id = "01M9P8W95QPZ7GE002TZAPJJDT"
title = "board_study: correct to current cuprite spec (N14-C60..C76) and add fx_fpga fixture rows"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAK2F0X25YBEVK9KQA7AY"
reporter = "logandapp"
created = "2026-12-12T23:19:44Z"
updated = "2026-12-25T06:34:11Z"
labels = ["creates:changelog.d/**"]
scope = ["board_study/**", "conformance/cuprite/_fixtures/**", "changelog.d/**"]

[[acceptance]]
text = "board_study cup files use only current-spec forms (no FET-pin rails without series path, no net_tie rails, closed dielectric enum, EIA or package sizes)"
bound = true

[[acceptance]]
text = "ascii_check passes on board_study; the fx_fpga facet of conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp equals its CARDS listing; conformance_lint adds no finding over main (it fails repo-wide on other tickets' cases)"
bound = true
+++
