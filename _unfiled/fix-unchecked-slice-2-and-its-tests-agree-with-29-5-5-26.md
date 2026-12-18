+++
id = "01MA3Y6TM09WCPM202VN533R0Y"
title = "fix: UNCHECKED_SLICE_2 and its tests agree with 29.5.5 (26 names, image_* unbuilt)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 1
reporter = "logandapp"
created = "2026-12-18T06:42:37Z"
updated = "2026-12-18T07:21:34Z"
scope = ["crates/quartzite/quartzite-mid/**", "changelog.d/**"]

[[acceptance]]
text = "the_unchecked_list_is_exactly_this and the freeze list test pass: the code lists the four image_* checks as unchecked, matching 29.5.5"
bound = true
+++
