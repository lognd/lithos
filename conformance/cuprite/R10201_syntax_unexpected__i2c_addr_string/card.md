Status: current; stub (a facet file is not a per-case source; the reader tests are `an_addr_string_is_r10201`, `a_strap_list_is_r10201` and `a_fractional_weight_is_r10201` in crates/cuprite/cuprite-board/tests/i2c_target.rs)

Rule: `i2c_target: { addr, strap }` takes an `0x` literal `addr` and a `strap` map of pin to whole-number weight (7.3b, decisions N14-L909, N14-L910). The string form `addr: "0x28 + a0"`, a `strap` list and a fractional weight are `R10201 syntax_unexpected`.

Expected: see the rule.
