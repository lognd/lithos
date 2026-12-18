# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): R1: an excluded serial holding an unsuperseded `fail` entry must be named by a counted `assume(serial_nonconforming, serial: <s>, ..)`, whatever `e`. The rate bound never loosens R1.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=10, e=1: serial 0042 the only excluded serial, holding an unsuperseded `fail` entry, no assume (`5 * 1 > 10` is false).

Expect: one T50212 at error, reason `failing` (not `rate`).

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
