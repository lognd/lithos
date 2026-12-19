Status: current; red until the facility pack lands (stub: a case needs fixture facets with `icm`, and `fx_mccb_*` carry none yet; the corpus-first body is below)

Rule: Protection check (7.9, v0.5, `std.facility`), decision N14-C190: closing onto a fault must survive the peak of the first half-cycle: `require q1_makes: q1.icm >= q1.i_fault.ip.wc.hi;`. Fixture sketch: a device with `icu` above `i_fault.k3.wc.hi` (the breaking row passes) and `icm` below `i_fault.ip.wc.hi`.

Refused, `C53401 interrupting_rating`: note `making`, the witness is the fault chain to `i_fault.ip`; the breaking row `q1_breaks` is proved in the same run.

Fix: a device whose `icm` is at least `i_fault.ip.wc.hi`, see `C53401_interrupting_rating__making_ok`.
