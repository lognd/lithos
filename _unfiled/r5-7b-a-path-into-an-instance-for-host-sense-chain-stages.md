+++
id = "01MB9W0V3N5DW6RNZBY5REQ316"
title = "R5-7b a path into an instance for host(..), sense_chain stages and the on of an axis"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
reporter = "logandapp"
created = "2027-01-02T00:15:32Z"
updated = "2027-01-02T03:30:36Z"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**"]

[[acceptance]]
text = "loaded_by: host(..) on a boot record is read and a path into an instance names the host part"
bound = true

[[acceptance]]
text = "the stages of a sense_chain and the on of an axis take a path into an instance and reach the part of the flat board"
bound = true
+++

Standalone: split from ~2NCXJAX: loaded_by is not read by the front yet; stage and axis on paths are not tested
