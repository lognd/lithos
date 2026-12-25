+++
id = "01MA6F7SEE9SGM94Z005PQWXV9"
title = "quartzite: pct store of the other width is Q25505 (N14-L770)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-19T06:18:43Z"
updated = "2026-12-25T06:47:22Z"
scope = ["crates/quartzite/quartzite-front/**"]

[[acceptance]]
text = "A store of pct<u16> into pct<u8> (let, result, state) reports Q25505 fixed_scales_mixed, never R25009; pct<u8> into pct<u16> is Q25505; nextest in quartzite-front passes"
bound = true
+++
