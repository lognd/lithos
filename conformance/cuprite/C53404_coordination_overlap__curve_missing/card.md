Status: current; red until the facility pack lands (stub: the corpus-first body is below; the fixture is a device facet with neither `trip` nor a selectivity row)

Rule: Protection check (7.9, v0.5, `std.facility`), decision N14-C190: a device with no time-current curve and no manufacturer selectivity row cannot be compared; the coordination row is `unproved: missing_fact trip_curve` and blocks release, never skipped.

Expected: `lithos check` prints the row as `unproved` naming `missing_fact trip_curve`; `--release` refuses; a curve or a selectivity row makes the row decidable again (`C53404_coordination_overlap`).
