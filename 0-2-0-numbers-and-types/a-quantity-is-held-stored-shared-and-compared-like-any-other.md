+++
id = "01MAP50VD04SK04E6MHEH91A6K"
title = "A quantity is held, stored, shared and compared like any other number"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:01Z"
updated = "2026-12-25T08:28:01Z"
idempotency_key = "plan-1-0-N-047"
aliases = ["plan N-047"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/ty.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-front/src/typer/ty.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YTDEV1A0WPWTZVSKJ50K"

[[links]]
kind = "blocked-by"
target = "01MAP4ZJTM03SZJ7BWTX4X67K2"

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[acceptance]]
text = "`static t: ms<u16> = 0ms;`, `let v: mV<u16> = 3300mV;`, `if v > 3.2V`, a shared `mV<u16>` and a static `[V/A]<fixed<i16, frac: 11>>` build; `v > 3.2A` is R25301, and 3.2005V beside `mV<u16>` is R25009."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; 10.2.

Red test: quartzite-mid::body::a_quantity_is_held_and_compared.

Every quantity type of a static or a let is exit 3 today. A literal converts exactly into the step of its partner or is refused; nothing is rounded at run time.
