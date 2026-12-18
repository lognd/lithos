Status: current; red until the facility pack lands (stub: the producer carry is absent only when the source port has no short-circuit producer and no `z_src` chain; the corpus-first body is below)

Rule: Protection check (7.9, v0.5, `std.facility`), decision N14-C190, chapter 2, 2.4.3 (silence is never an outcome): when `i_fault.ip` is not available (producer carry absent) the `q1_makes` row is `unproved: missing_fact i_fault.ip` and blocks release; it is never skipped and never printed as proved.

Expected: `lithos check` prints the row as `unproved` naming `missing_fact i_fault.ip`; `--release` refuses with the unproved row; the breaking row `q1_breaks` is unaffected.
