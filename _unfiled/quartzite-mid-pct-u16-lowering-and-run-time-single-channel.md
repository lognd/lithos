+++
id = "01MA2H5ES13HSG9X42WCH6XBXB"
title = "quartzite-mid: pct<u16> lowering and run-time single-channel duty (N14-L492 queued part)"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-17T17:35:26Z"
updated = "2026-12-17T19:59:41Z"
scope = ["crates/quartzite/quartzite-mid/**", "conformance/quartzite/**"]

[[acceptance]]
text = "FieldBind.dec; every frac-only site of quartzite-mid audited so dec != 0 is never silently accepted; run-time pct<u16> accepted by a single-channel duty with compare (m*counts+5000)/10000 and the port clamp 0..=floor(max*10^4); constant duty outside 0..=100% refused at compile time with a registered code; lower.rs decimal_scale_refused removed; one conformance case per refusal"
bound = false
+++
