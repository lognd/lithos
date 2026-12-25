+++
id = "01MAP55D45F6BTXF4B29D2ZWWV"
title = "`qz check --format json` gives the type, the range and the bound of each name with its place"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:30Z"
updated = "2026-12-25T08:30:30Z"
idempotency_key = "plan-1-0-N-092"
aliases = ["plan N-092"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/tests/names_json.rs"]
scope = ["crates/quartzite/quartzite-front/src/typer/**", "crates/quartzite/qz/src/check.rs", "crates/quartzite/quartzite-front/tests/names_json.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50HSMVKT38Q9Q848R6AEY"

[[links]]
kind = "blocked-by"
target = "01MAP5573VZMB63KHXPWCEC3M5"

[[acceptance]]
text = "For each `let`, `static`, `shared`, parameter and constant of the six first programs the JSON has file, line and column, the type as one writes it, the range that the check found at that place and the bound of a reading; a test compares the output for hello and adc_batt with a stored file."
bound = false
+++

Part of: The rules of numbers are frozen, tested by machines and written once.

Rules: page 03; page 22.

Red test: quartzite-front::names_json::a_reading_shows_its_bound.

For the text that an editor shows under the cursor (D-066). It reads what the typer knows already and computes nothing.
