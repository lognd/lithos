# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): R2: when `5 * e > m` (exact integer test) every excluded serial of P must be so named. The bound is computed per procedure.

Fixture: two design-verification procedures over the same serial set rules: P1 with m=10, e=1 (serial 0042, all pass); P2 (`p2`) with m=2, e=1 (serial 0042, all pass); no assume.

Expect: P1: `5 * 1 > 10` false, `report`; P2: `5 * 1 > 2`, one T50212 error for 0042 on P2 only, reason `rate`.

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
