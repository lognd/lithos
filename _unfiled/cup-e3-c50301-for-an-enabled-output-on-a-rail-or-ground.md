+++
id = "01MA1C21Z8A0YD16BJSHPYJPQ1"
title = "cup: E3 C50301 for an enabled output on a rail or ground"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-17T06:46:58Z"
updated = "2026-12-25T06:42:02Z"
scope = ["crates/cuprite/**", "changelog.d/**", "conformance/cuprite/**", "docs/spec/CODES.md", "docs/spec/cuprite/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "rail_output_contention: a rail member placed as gpio.out is refused as C50301 driver_contention naming the pin and the rail"
bound = true

[[acceptance]]
text = "ground_output_contention: a ground reference member placed as gpio.out is refused as C50301 driver_contention naming the pin and the ground"
bound = true

[[acceptance]]
text = "rail_output_accepts: a rail or ground member with no enabled output, and an input function, is accepted and a rail output the reader cannot see (fpga_if direction) stays unchecked by name"
bound = true
+++
