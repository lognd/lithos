+++
id = "01MA2PSYTQ25GYCKFXVAQ7RZCQ"
title = "quartzite: SPI take states sck and the part max; divisor rounds up from the block's divide table, lowers start_spi and spi_cfg (N14-L478, Q3)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-17T19:14:01Z"
updated = "2026-12-25T06:42:56Z"
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "conformance/quartzite/**", "docs/spec/quartzite/**", "changelog.d/**", "docs/using_qz.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "the divisor is the least entry of the block divide table with kernel/d <= sck, exact arithmetic, never nearest"
bound = true

[[acceptance]]
text = "sck above the part max is refused first; no divisor with kernel/d <= sck is Q07009; each has a conformance case"
bound = true

[[acceptance]]
text = "start_spi per bus and spi_cfg per transaction in 16.1b via a numbered row; report prints requested, achieved and reconfigure cost; tests red first"
bound = true
+++
