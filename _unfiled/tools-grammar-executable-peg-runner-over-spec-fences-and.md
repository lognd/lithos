+++
id = "01M9PDSBD5PX3P7DDJ9QCF4TWP"
title = "tools/grammar: executable PEG runner over spec fences and conformance corpus"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-13T00:45:31Z"
updated = "2026-12-25T06:35:00Z"
labels = ["creates:tools/grammar/**", "creates:docs/spec_review/QCF4TWP/**", "creates:changelog.d/01M9PDSBD5PX3P7DDJ9QCF4TWP.*"]
scope = ["tools/README.md", "tools/grammar/**", "docs/spec_review/QCF4TWP/**", "tools/REPORT.md", "changelog.d/01M9PDSBD5PX3P7DDJ9QCF4TWP.*", "frob.toml"]

[[acceptance]]
text = "tools/grammar: the imported strict PEG gate and the independent engine have passing unit tests (python -I unittest)"
bound = true

[[acceptance]]
text = "the gate runs over docs/spec and conformance and its results are in docs/spec_review/QCF4TWP/"
bound = true
+++
