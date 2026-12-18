# R25905 waiver_unused

Status: stub

Rule (11.6 Unit defects, decision N14-C193): An `assume(serial_nonconforming, ..)` naming a serial that is not excluded, and any policy level line for T50212, is `R25905 waiver_unused`. Note: the CODES and 4.11 rows of R25905 do not yet state the T50212 cases (CA9 handoff, decision N14-C193 row). T50212 admits no policy level line: it lowers nothing.

Fixture: the base T50212 fixture (m=10, 0042 excluded with an unsuperseded `fail` entry, no assume) plus `policy { serial_nonconforming: off assumed(..) }`.

Expect: R25905 at the policy line (its site); the T50212 error for 0042, reason `failing`, is unchanged.

Stub: no ledger-fixture runner exists yet (no `refuse/store/` bench ledger is run by the corpus runner), so the case holds no workspace and is never reported as a pass. The fixture below is what the full case will hold; `at` sites are written when the ledger fixture is.
