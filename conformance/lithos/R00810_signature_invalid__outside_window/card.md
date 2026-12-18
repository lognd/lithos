# `R00810 signature_invalid` -- outside_window

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: the key row has `valid = "2026-01-01..=2026-06-30"`; the carry's ledger entry has `appended_at` 2026-07-01T00:00:00Z.
- Expected: refused `R00810 signature_invalid`, cause `outside_window`, naming the window and the `appended_at`.
- Fix: sign with a key whose window covers the date (accept: an entry appended 2026-06-30T12:00:00Z).
