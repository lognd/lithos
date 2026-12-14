+++
id = "01M9TNK9XWHP5KK8T5S9M5KN5P"
title = "Base CI red since e26bf87db: fix or revert the land range after (no green run)"
type = "bug"
category = "in-progress"
priority = "high"
reporter = "logandapp"
created = "2026-12-14T16:18:57Z"
updated = "2026-12-14T16:20:39Z"
idempotency_key = "culprit-e26bf87db516d370448ded316a1ab2b72dc4cbf4"
labels = ["blocks-lands", "creates:.config/nextest.toml"]
scope = [".github/**", ".config/nextest.toml"]

[[acceptance]]
text = "workflows pass actionlint and zizmor, and every blocking gate added passes on the committed tree"
bound = false
+++

Base CI is red. Land commits between the last green run and the first red run:
