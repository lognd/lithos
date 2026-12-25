+++
id = "01MAP50KK0K3J0B8BSZ7Z0YMNP"
title = "The one typer types conversions, division words and the saturating and wrapping operators"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:53Z"
updated = "2026-12-25T08:27:53Z"
idempotency_key = "plan-1-0-N-013"
aliases = ["plan N-013"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/convert.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/src/typer/convert.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50JBR7G940Z1NRF6DCS66"

[[acceptance]]
text = "`.to(T, .floor | .ceil | .trunc | .round, .sat | .wrap)`, `/_ /^ /~ %`, `+| -| *| +% -%` and their `=` forms are typed for all number types; every full case of R25001, R25009, Q25304, Q25505, Q25515 and Q45301 gives its code at its place."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 8.1.

Red test: quartzite-front::typer::conversions_say_what_happens_at_the_edges.

body.rs `convert`, `conv_num`, `conv_dec`, `kernel`, `quotient` and fnbody.rs hold two copies of these rules that differ; the cases decide, then the text.
