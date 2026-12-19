# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): Entries whose condition is `returned(..)` are outside `m`.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=4 non-returned serials plus two serials whose entries are `returned(..)`; e=1 (serial 0042, all pass); no assume.

Expect: `5 * 1 > 4`: one T50212 error, reason `rate` (returned serials must not dilute `m` to 6).

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
