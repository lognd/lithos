+++
id = "01MA6QFFCQ74RMY5RRCV6N406X"
title = "E0: layer_lint test for planned regolith-elem edges"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-19T08:42:44Z"
updated = "2026-12-25T06:47:29Z"
scope = ["tools/tests/test_layer_lint.py"]

[[acceptance]]
text = "tools/tests/test_layer_lint.py proves the fence accepts regolith-elem (num, toml), uncertain->elem and profile->elem, and refuses elem->structured; rows N14-L780..L782 and the 14.2 comment already landed; model record deferred to E1 (MDL005)"
bound = true
+++

E0 remainder. Spec rows and 14.2 comment landed earlier. design/model.grmb record not added: frob refuses it (MDL005) until E1 creates the crate directory.
