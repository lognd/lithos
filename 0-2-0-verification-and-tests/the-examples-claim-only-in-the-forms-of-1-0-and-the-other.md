+++
id = "01MAP51N8MJNAMX4KMWMGBXSNH"
title = "The examples claim only in the forms of 1.0, and the other claim words are reserved"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:28Z"
updated = "2026-12-25T08:28:28Z"
idempotency_key = "plan-1-0-V-081"
aliases = ["plan V-081"]
labels = ["1.0", "area-v"]
scope = ["examples/bldc_esc/firmware/esc.qz", "examples/apogee_fc/firmware/apogee.qz", "crates/quartzite/quartzite-front/src/items/claims.rs", "crates/quartzite/quartzite-front/tests/claims.rs", "crates/quartzite/qz/src/claims.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5137GNVZY5MQQQ0CREYX6"

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[links]]
kind = "blocked-by"
target = "01MAP519ETCHTAFFWXND1H019T"

[[links]]
kind = "blocked-by"
target = "01MAP51E0X989HA13ZW8ERCQ7Z"

[[links]]
kind = "blocked-by"
target = "01MAP51EADWMTPJYR5JTH8AAMM"

[[acceptance]]
text = "`progress`, `unmodelled`, `variant`, `observe`, `evidence` and `plant` are gone from the four larger programs. Each word is refused with `reserved, not in 1.0` and the form to use, and R26324, R26326, R26327 and R26328 leave the crates."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.2; 27.4; 35.4.

Red test: quartzite-front::claims::a_reserved_claim_word_names_the_form_to_use.

Rulings: V-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

items/claims.rs reads these forms and qz/src/claims.rs prints their count. The conformance cases of the four codes leave with them.
