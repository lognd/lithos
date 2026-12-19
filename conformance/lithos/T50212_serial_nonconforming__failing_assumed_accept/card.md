# T50212 serial_nonconforming

Status: stub

Rule (11.6 Unit defects, decision N14-C193): R1: an excluded serial holding an unsuperseded `fail` entry must be named by a counted `assume(serial_nonconforming, serial: <s>, ..)`, whatever `e`.

Fixture: one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=10, serial 0042 excluded with an unsuperseded `fail` entry, plus `assume(serial_nonconforming, serial: "0042", because: "r_sda replaced by hand, reviewed", expires: "2027-06-30")`.

Expect: no T50212 at error; 0042 prints as a `report` row with its naming assume; 0042 stays excluded (the assume never re-admits it); `accept.allow` lists T50212 for that report row only.

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
