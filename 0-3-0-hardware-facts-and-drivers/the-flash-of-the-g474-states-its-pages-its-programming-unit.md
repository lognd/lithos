+++
id = "01MAP5WXA9BE6FF091DBT6NZF6"
title = "The flash of the G474 states its pages, its programming unit, its times and its errors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:21Z"
updated = "2026-12-25T08:43:21Z"
idempotency_key = "plan-1-0-H-056"
aliases = ["plan H-056"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WG9NFPGND2G2XJGP4JN2"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[acceptance]]
text = "Bank mode, page size, unit of 8 bytes, key words, erase and program times, wear and each error flag are rows with their places; the rows say which code stands still while a page of the same bank is erased; FLASH_ECCR and the option words are read; `unlock` and `lock` are named sequences."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 24.1; 25; 26.

Red test: quartzite-front::facts::a_page_of_the_other_bank_does_not_stop_the_core.

RM0440 chapter 3 (category 3), DS12288 table of flash times and endurance. A double word may be programmed a second time only with zeros: the store rests on this sentence (H-Q7), quote its place. A wrong key locks FLASH_CR until the next reset.
