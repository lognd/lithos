+++
id = "01MAP5XHH6SXGJXT9VK3739HEG"
title = "Keys, operations and outcomes of each driver are frozen in one table that pages and editor print"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5XENDPDNAXQM0GCQNY1RN"
reporter = "logandapp"
created = "2026-12-25T08:43:41Z"
updated = "2026-12-25T08:43:41Z"
idempotency_key = "plan-1-0-H-274"
aliases = ["plan H-274"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/drivers.rs"]
scope = ["crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-front/src/drivers.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54Z9RV7AJ3CQ773M7SPXK"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[acceptance]]
text = "`lithos explain usart` prints keys, operations, outcomes and longest times of the driver from its record; the page on the drivers is made from the same table; a changed word fails the freeze test; readers explained each word of the table before it was frozen."
bound = false
+++

Part of: Each form of this area is frozen, has its cases, and later forms are refused by a code.

Rules: 1.0/00_scope.md X9.

Red test: quartzite-front::freeze::the_words_of_the_drivers_are_frozen.

Words that no reader has seen yet: `rx_ring`, `idle`, `steps`, `fastest`, `per_rev`, `start`. The others were tried on readers (RULINGS.md, words). Page 09 (~ZGMP01K (L-026)) lists them by hand until this table exists.
