### Q25809 chain_step_none_into_optional_ok
Status: current

Rule: none variant produced by a chain step into an optional ok (15.3).

Stub: no source reaches it under decision N14-M249: a written nested type is `Q25830 optional_and_error_nested` (or `Q25808 outcome_optional_ok_with_none` for two written none cases), and `orelse` on a `?T!E` chain is `Q25818 absent_and_failed_joined`. The code stays in the register; one refused and one accepted source are owed by the designer. Build nothing for it until then.
