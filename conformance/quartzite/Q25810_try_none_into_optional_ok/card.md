### Q25810 try_none_into_optional_ok
Status: current

Rule: none variant produced by try widening into an optional ok (15.3, 15.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: no source shows a `try` widening (not a written type, `Q25808 outcome_optional_ok_with_none`, nor a missing leading `?`, `Q25806 try_none_not_in_set`) that yields `?(?U)`; only a generic instantiation path is implied (D1). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
