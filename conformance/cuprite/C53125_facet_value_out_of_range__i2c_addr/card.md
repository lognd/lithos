Status: current; stub (a facet file is not a per-case source; the reader tests are `an_addr_above_0x7f_is_c53125`, `a_reachable_address_above_0x7f_is_c53125` and `a_weight_below_one_is_c53125` in crates/cuprite/cuprite-board/tests/i2c_target.rs)

Rule: `i2c_target: { addr, strap }` (7.3b, decisions N14-L909, N14-L910). `addr` is a 7-bit address, at most 0x7F; a strap weight is a whole number of at least 1; `addr` plus every weight at most 0x7F. Anything else is `C53125 facet_value_out_of_range`.

Expected: see the rule.
