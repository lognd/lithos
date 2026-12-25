+++
id = "01MAP55YACRB6RBRPQ3T0Y4V3E"
title = "All 13 reference programs pass the release gate from a clean clone"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:48Z"
updated = "2026-12-25T08:30:48Z"
idempotency_key = "plan-1-0-V-116"
aliases = ["plan V-116"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/release.rs"]
scope = [".github/workflows/ci.yml", "examples/**", "crates/quartzite/qz/tests/release.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP51BEY3CAHPDWXNEV7XG5F"

[[links]]
kind = "blocked-by"
target = "01MAP51DE2GHDC8AH2VDSA9KDC"

[[links]]
kind = "blocked-by"
target = "01MAP51FSDNPG7BJ7T8A0W82QE"

[[links]]
kind = "blocked-by"
target = "01MAP5356FMH91G4GSVWSRBE97"

[[links]]
kind = "blocked-by"
target = "01MAP535G7WXH1S2N1KBRDZVBE"

[[links]]
kind = "blocked-by"
target = "01MAP537ADHKRTXH9XE9D88Z88"

[[links]]
kind = "blocked-by"
target = "01MAP5393Q5JYHFVXWZ00F5XX7"

[[links]]
kind = "blocked-by"
target = "01MAP539DPM9DEKBGTDH78TE25"

[[links]]
kind = "blocked-by"
target = "01MAP53A9TK97A0E73QNAV8EE1"

[[links]]
kind = "blocked-by"
target = "01MAP53C1R606E39R7CJS15GAF"

[[links]]
kind = "blocked-by"
target = "01MAP53E7D1K7K7F1WKNPSAZ2R"

[[links]]
kind = "blocked-by"
target = "01MAP53EGNVBEPJM1PGW6PEWBF"

[[links]]
kind = "blocked-by"
target = "01MAP53ET12VZWZEV1VW1YB8VF"

[[links]]
kind = "blocked-by"
target = "01MAP53XQXSTYBC2570D6Q4Q50"

[[links]]
kind = "blocked-by"
target = "01MAP547VYNMNGDJ4A936N5Y9E"

[[links]]
kind = "blocked-by"
target = "01MAP54B95KYN1JY160Z20G43G"

[[links]]
kind = "blocked-by"
target = "01MAP54C5X55KSRVH9XV33K9W9"

[[links]]
kind = "blocked-by"
target = "01MAP54CG4N0VEX01VTZ9VWTYY"

[[links]]
kind = "blocked-by"
target = "01MAP54E3A4NC78SCZES1CFRY5"

[[links]]
kind = "blocked-by"
target = "01MAP55H66R96N6Y98TZ7V5KSC"

[[links]]
kind = "blocked-by"
target = "01MAP55QD34K78ZV9AYPXSHDGA"

[[acceptance]]
text = "One CI job clones the repository, runs `lithos build --release` on each of the 13 and ends with exit 0: no failed row, no open row, each waiver counted with reason and date. The 13 reports are golden files, so that a row that changes shows in the review (X2)."
bound = false
+++

Part of: A release is complete or refused.

Rules: 27.4; lithos 14.6.

Red test: qz::release::every_reference_program_is_releasable.

Nine programs have no board on the bench and carry one counted waiver `release.bench` each. Every open row that remains here belongs to another area; send it there with the row as its red test.
