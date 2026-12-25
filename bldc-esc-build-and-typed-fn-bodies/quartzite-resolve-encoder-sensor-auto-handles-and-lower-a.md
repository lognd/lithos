+++
id = "01M9XVY6YYXR7TYQ27W9JHY6EC"
title = "quartzite: resolve encoder Sensor<auto> handles and lower a wound angle read (ESC-4b)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T22:07:31Z"
updated = "2026-12-25T06:40:25Z"
scope = ["changelog.d/**", "crates/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/**", "examples/bldc_esc/**"]

[[acceptance]]
text = "given a task whose Sensor<auto> parameter is an encoder count, when the mid lowers it, then the parameter is bound to the timer's counter register and enc.read().wind(k) lowers to one load, one exact multiply and a 16-bit mask"
bound = true

[[acceptance]]
text = "given a count whose angle is not exact or a cover too large, when the mid lowers it, then it is refused by name"
bound = true

[[acceptance]]
text = "given the bldc_esc example, when qz builds it, then the stop moves past enc and is still an honest named refusal"
bound = true
+++
