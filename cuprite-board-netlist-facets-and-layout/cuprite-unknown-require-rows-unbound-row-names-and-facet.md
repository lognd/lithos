+++
id = "01MA0A2N7SB4NNG88GWVTP7Z3V"
title = "cuprite: unknown require rows, unbound row names and facet classes are errors; cup check counts unchecked claims (R11, T2, T4)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-16T20:53:06Z"
updated = "2026-12-25T06:41:40Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/cuprite/**", "changelog.d/*VTP7Z3V*", "changelog.d/01MA0A2N7SB4NNG88GWVTP7Z3V.*", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A two-word require head whose first word is not a registered row kind is refused R10201 syntax_unexpected naming the word; a facet class outside the 7.3b class list is refused R10201 syntax_unexpected naming the class"
bound = true

[[acceptance]]
text = "A require row whose subject (part_temp part, drive_limit port, duty_max chain, dead_time bridge) or whose claim, on or when names a root that is no part, rail, net, port, inst, reference, sense chain, testpoint, axis or mode of the board is refused R20201 name_unresolved at the name; the accepted examples and corpus boards keep their cup check exit code"
bound = true

[[acceptance]]
text = "cup check prints, next to its not checked line, a fixed line counting the require rows and obligations it did not check, and the exit code is unchanged"
bound = true

[[acceptance]]
text = "Spec text states each rule (7.3a, 7.3b, 7.18) and a DECISIONS row records them, the skipped open points, and the open owner question whether unchecked requires should fail cup check"
bound = true
+++
