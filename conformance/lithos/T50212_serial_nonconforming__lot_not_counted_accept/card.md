# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): Entries with a `lot` are in neither `m` nor `e`.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=5 design serials, e=1 (serial 0042, all pass), plus three end-of-line serials whose entries carry a `lot` and a nonconformance.

Expect: `5 * 1 > 5` is false: `report` only, no error (the `lot` serials neither dilute `m` nor raise `e`).

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
