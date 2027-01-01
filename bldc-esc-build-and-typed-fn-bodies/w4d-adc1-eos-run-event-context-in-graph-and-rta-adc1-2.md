+++
id = "01M9W73K8VVY2RTAKR8GQPSGPN"
title = "W4d: adc1.eos -> run: event context in graph and RTA, ADC1_2 release, emulator release"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01M9VS89NNTMV1SQWRPCZ5VG5N"
reporter = "logandapp"
created = "2026-12-15T06:44:13Z"
updated = "2027-01-01T06:39:48Z"
labels = ["quartzite"]
scope = ["crates/quartzite/quartzite-mid/tests/**"]

[[acceptance]]
text = "Given adc1.eos -> run, when qz builds, then the graph holds an event context with T from the tim1 route and the emulator releases the task once per entry"
bound = true
+++
