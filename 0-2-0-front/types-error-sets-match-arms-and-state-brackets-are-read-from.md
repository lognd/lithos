+++
id = "01MAP50R13M239MF5CHRAEVW6M"
title = "Types, error sets, match arms and state brackets are read from the tree"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:27:58Z"
updated = "2026-12-25T08:27:58Z"
idempotency_key = "plan-1-0-F-044"
aliases = ["plan F-044"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/src/outcome/arms.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/items/stateform.rs", "crates/quartzite/quartzite-front/src/items/nonespell.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NNNFC3R0T9RJKBT9SK5"

[[links]]
kind = "blocked-by"
target = "01MAP50PMXZN2JQQ7GN2QF1MVF"

[[acceptance]]
text = "outcome.rs, outcome/arms.rs, items/decl.rs, items/stateform.rs and items/nonespell.rs hold no cursor over text; the cases of Q10208, Q20311 to Q20313, Q20320, Q20321 and Q258xx give the same code at the same place."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: quartzite 19, 23.1.

Red test: quartzite-front::freeze::a_type_is_read_in_one_place.

A type is read three times today, with three sets of accepted forms. Release 8 (19.1a) adds the states of handles: land behind it.
