+++
id = "01M9WY2CRPPS9W8Z99RGMDEY6P"
title = "esc build: const items evaluated at read time"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-15T13:25:31Z"
updated = "2026-12-15T13:42:24Z"

[[acceptance]]
text = "A const whose value is an int, quantity, variant, constructor call, interval, list or bool is evaluated at read time and carried in Items.consts; it is not deferred and the mid does not refuse it"
bound = false

[[acceptance]]
text = "A const whose value form is not evaluated stays deferred and the mid refuses it at its line; qz build of the ESC now stops at the first shared item"
bound = false
+++
