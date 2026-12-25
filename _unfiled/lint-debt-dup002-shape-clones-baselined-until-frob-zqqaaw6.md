+++
id = "01M9VZY6YPSV1JJB5YB15RBYGZ"
title = "Lint debt: DUP002 shape clones baselined until frob ~ZQQAAW6 ships"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-15T04:38:57Z"
updated = "2026-12-25T06:39:33Z"
labels = ["debt"]
scope = ["frob-baseline.toml"]
+++

Holds the [rules.DUP002] entries of frob-baseline.toml for the clone groups that ~6698J3F made new: struct fields, enum variants and one-line fact lookups of the same shape, with no shared behaviour to extract. Baselined because frob land reads the baseline of the landing base and gives a branch no other way to carry them. Remove the entries when frob ~ZQQAAW6 ships, then close this.
