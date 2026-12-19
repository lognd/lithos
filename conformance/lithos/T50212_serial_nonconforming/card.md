T50212 serial_nonconforming
11. Testing (release evidence from a serial whose `bench_result` carries a non-empty `nonconformance` is excluded; error at release, reason `failing` or `rate`, when no counted `assume(serial_nonconforming, ..)` names a serial that holds an unsuperseded `fail` entry or, when `5 * e > m`, any excluded serial; otherwise report; decision N14-C193)
fix: review each named serial and record a counted assume(serial_nonconforming, serial: <s>, ..), or withdraw the nonconformance

Fixture (stub until a ledger-fixture runner exists): one design-verification `bench_procedure` P (entries with no `lot`, none `returned(..)`), m=10 serials, serial 0042 excluded by an unsuperseded nonconformance and holding an unsuperseded `fail` entry of P, no assume. Expect one T50212 error, reason `failing` (R1).
