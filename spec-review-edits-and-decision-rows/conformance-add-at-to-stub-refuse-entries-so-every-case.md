+++
id = "01MA65ESBYXH704H9R0J9R6N61"
title = "conformance: add at to stub [[refuse]] entries so every_case_stanza_parses_and_lints passes"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
class = "expedite"
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-19T03:27:47Z"
updated = "2026-12-25T06:46:48Z"
scope = ["conformance/lithos/R25905_waiver_unused__*/**", "conformance/lithos/T50212_serial_nonconforming*/**"]

[[acceptance]]
text = "lithos-conformance corpus every_case_stanza_parses_and_lints passes: the 11 R25905/T50212 stub cases parse (each [[refuse]] entry has at)"
bound = true
+++

CI red on experimental 5a92ff5d4: 11 stub cases (R25905_waiver_unused__serial_not_excluded, __t50212_level_line; T50212_serial_nonconforming and 8 __*_refuse variants) have [[refuse]] entries with no at, which Refuse requires. Add a placeholder at site; real sites are written when the ledger fixture lands. Test not weakened.
