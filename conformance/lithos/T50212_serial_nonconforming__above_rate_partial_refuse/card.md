# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): R2: when `5 * e > m` (exact integer test) every excluded serial of P must be so named.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=10, e=3 all passing; counted assumes name 0041 and 0042, none names 0043.

Expect: one T50212 error for 0043, reason `rate`; 0041 and 0042 print as `report` rows with their assumes.

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
