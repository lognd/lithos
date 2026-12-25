+++
id = "01M9XBTRBYMAD0FNREJZDBBA96"
title = "spec: galena rulings D30..D36 (GA-59..GA-65), E1..E17, corpus cases"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAGJJYZH1G1E3HJ7D7DYQ"
reporter = "logandapp"
created = "2026-12-15T17:26:01Z"
updated = "2026-12-25T06:40:08Z"
scope = ["docs/spec/**", "conformance/galena/**", "design/galena_requirements.grmb", "crates/lithos/lithos-conformance/tests/corpus.rs", "changelog.d/*ZDBBA96*"]

[[acceptance]]
text = "Given the galena rulings D30..D36, when the conformance tree is linted, then the eleven new cases (six full, five stub) are present and lint."
bound = true

[[acceptance]]
text = "Given the G70301 safe_off_unproved cases, when their stanzas are read, then each carries its cause word as witness field cause and the renamed heartbeat_ports case replaces two_heartbeat_ports."
bound = true

[[acceptance]]
text = "Given card A108, when its stanza is read, then the second site is the port in the header (1:20) per GA-60."
bound = true
+++
