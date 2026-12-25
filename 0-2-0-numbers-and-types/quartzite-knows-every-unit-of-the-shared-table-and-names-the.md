+++
id = "01MAP50TDQKXJAXDQ5SFVYW8GZ"
title = "Quartzite knows every unit of the shared table and names the nearest for an unknown one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:00Z"
updated = "2026-12-25T08:28:00Z"
idempotency_key = "plan-1-0-N-046"
aliases = ["plan N-046"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/constval.rs", "crates/regolith/regolith-units/src/table.rs", "conformance/lithos/R25313_unit_unknown/**", "conformance/lithos/R20102_kind_ambiguous_type/**"]

[[acceptance]]
text = "`degC`, `rpm`, `Pa`, `lx`, `ppm`, `W`, `ohm` and `[V/(A*s)]` are read in a literal and in a type, `5mv` is R25313 and names `mV` first, bare `Hz` as a type is R20102, and `0.5` is a plain number; both cases are full."
bound = false
+++

Part of: A quantity is a number that knows its unit.

Rules: 7.1; 2.3; lithos 4.3.

Red test: quartzite-front::items::every_unit_of_the_table_is_read.

Codes: R25313 R20102.

`scale_of` in items/mod.rs is a private table of 14 units; regolith-units/data/units.toml has about 90 with kinds, prefixes and exact factors. `units()` gives R25313 for any decimal without a unit.
