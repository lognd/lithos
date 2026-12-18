# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): R2: when `5 * e > m` (exact integer test) every excluded serial of P must be so named.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=10, e=2: serials 0041 and 0042 excluded, all entries pass, no assume.

Expect: `5 * 2 > 10` is false (exact boundary): two T50212 `report` rows, no error.

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
