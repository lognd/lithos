+++
id = "01MAP51F6Y8TMJ2ZCZX2V3XTH4"
title = "`not built` is said only of a program that the grammar accepts and whose names are known"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:21Z"
updated = "2026-12-25T08:28:21Z"
idempotency_key = "plan-1-0-F-054"
aliases = ["plan F-054"]
labels = ["1.0", "area-f", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/quartzite/quartzite-front/src/check/mod.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP4YX0K198THXH682Q9S8PB"

[[links]]
kind = "blocked-by"
target = "01MAP4Z7A1CEHQCR46RVWH9X8C"

[[links]]
kind = "blocked-by"
target = "01MAP501J7SV8X2B80DQ8BQRPQ"

[[links]]
kind = "blocked-by"
target = "01MAP50RA81FGH29SZVC90N699"

[[links]]
kind = "blocked-by"
target = "01MAP516WS0JS22F1MRNKBM36Z"

[[links]]
kind = "blocked-by"
target = "01MAP5175GXCSH53BK3QR30KY0"

[[links]]
kind = "blocked-by"
target = "01MAP517EC8MTMR8B1YPSG9V6R"

[[links]]
kind = "blocked-by"
target = "01MAP51A9XMXT12X5T4QWZ8HBN"

[[links]]
kind = "blocked-by"
target = "01MAP51AK2V0DB7X334WKS1SCM"

[[links]]
kind = "blocked-by"
target = "01MAP51AWGGMVVQ48VP3851P82"

[[links]]
kind = "blocked-by"
target = "01MAP51B5KFDKWBX8X1DKYZ962"

[[links]]
kind = "blocked-by"
target = "01MAP51C9MPXBGWA5KN2DKGPQV"

[[links]]
kind = "blocked-by"
target = "01MAP51CJRGTJ37NWBDVR7KTE0"

[[acceptance]]
text = "None of the 33 wrong programs of F-051 that end with `not built .. may be valid as written` does so any more: each exits 1 with a code. A program that uses a form of 1.0 without a lowering still exits 3 and names the form."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1 (Outcomes without a code).

Red test: qz::first_mistakes::no_wrong_program_is_called_perhaps_valid.

The order is: grammar, names, then forms without a lowering. `Rd::unsupported..` may be reached only behind the first two.
