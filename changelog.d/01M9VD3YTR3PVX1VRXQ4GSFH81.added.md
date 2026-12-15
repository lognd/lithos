`cup check [<board>]` forms `BoardNetlist@1` from `.cup` source for boards of facet parts and
publishes it under `.lithos/run/<member>/cuprite/`, where `qz check` and `qz build` read it
(decision N14-Q280). It runs no electrical rule and says so; any construct it does not read is
refused as not built (exit 3).
