+++
id = "01M9Q5NAQTC693JW7BEMMMJC63"
title = "Apply r4 design review: 29.5 holes, LIR/Obj/corpus formats, IC signatures, thin slice-1 test plan"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-13T07:42:45Z"
updated = "2026-12-25T06:36:30Z"
labels = ["creates:docs/spec_review/MMMJC63/**"]
scope = ["design/**", "docs/notes/**", "docs/spec/**", "docs/spec_review/MMMJC63/**"]

[[acceptance]]
text = "Given the r4 design review, when the edits land, then each finding A1 to A6, B1 to B4, C1 is fixed in spec, models or plan, or recorded as an open question"
bound = true

[[acceptance]]
text = "Given the models, when grimble check, layer_lint --model, verify_links and the spec gates run, then no finding is new against main except planned selectors"
bound = true
+++

Design and spec only, no code. Review: scratchpad audits/r4/design_review.md.
