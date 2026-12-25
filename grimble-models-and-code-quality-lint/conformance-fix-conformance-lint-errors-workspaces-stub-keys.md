+++
id = "01M9PBMCQD3SJQ3JDEDE0KW1SJ"
title = "Conformance: fix conformance_lint errors (workspaces, stub keys, examples dirs, R25415)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T00:07:51Z"
updated = "2026-12-25T06:34:40Z"
labels = ["creates:conformance/lithos/R25415_*/**", "creates:conformance/cuprite/_examples/**", "creates:conformance/fluorite/_examples/**", "creates:conformance/galena/_examples/**", "creates:conformance/hematite/_examples/**", "creates:conformance/quartzite/_examples/**"]
scope = ["conformance/galena/G80103_*/**", "conformance/cuprite/C53730_*/**", "conformance/cuprite/DEFECTS.md", "conformance/lithos/T50405_*/**", "conformance/lithos/T50407_*/**", "conformance/lithos/T50805_*/**", "conformance/lithos/R10211_*/**", "conformance/lithos/DEFECTS.md", "conformance/quartzite/Q18208_*/**", "conformance/quartzite/README.md", "conformance/quartzite/DEFECTS.md", "tools/conformance_lint.py", "tools/tests/test_conformance_lint.py", "conformance/lithos/R25415_*/**", "conformance/galena/G20501_port_unbound/**", "conformance/galena/G20502_elab_arg_missing/**", "conformance/galena/G20503_binding_positional/**", "conformance/galena/G20504_binding_duplicate/**", "conformance/galena/G30203_sync_source_unregistered/**", "conformance/galena/G30204_sync_hold_short/**", "conformance/galena/G30205_gray_not_single_step/**", "conformance/galena/G30206_sync_reconvergence/**", "conformance/cuprite/C53728_chopper_sink_short/**", "conformance/cuprite/C53729_regen_trip_in_supply_band/**", "conformance/lithos/R10107_line_end_or_tab_noncanonical/**", "conformance/lithos/R10202_directive_unknown/**", "conformance/lithos/R10203_directive_target_invalid/**", "conformance/cuprite/examples/**", "conformance/fluorite/examples/**", "conformance/galena/examples/**", "conformance/hematite/examples/**", "conformance/quartzite/examples/**", "conformance/cuprite/_examples/**", "conformance/fluorite/_examples/**", "conformance/galena/_examples/**", "conformance/hematite/_examples/**", "conformance/quartzite/_examples/**"]

[[acceptance]]
text = "conformance_lint reports only the v0 differential cases; lithos-conformance lint passes"
bound = true
+++
