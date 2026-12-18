Status: current; red until the facility pack lands (stub: a case needs fixture facets with `icm`, and `fx_mccb_*` carry none yet)

Rule: Protection check (7.9, v0.5, `std.facility`), decision N14-C190: with `icu` at least `i_fault.k3.wc.hi` and `icm` at least `i_fault.ip.wc.hi`, both `q1_breaks` and `q1_makes` are proved and the board compiles with no `C53401 interrupting_rating`.

Expected: accepted; the record prints both rows as proved.
