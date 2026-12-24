# `R00810 signature_invalid` -- custody_record

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: an adopted carry whose `---custody` record (written by `lithos adopt --by op_alice`) has `date` 2026-07-01, outside the key window `2026-01-01..=2026-06-30`; the carry has no ledger entry, so the custody `date` is judged (decisions Q177, N14-L322).
- Expected: refused `R00810 signature_invalid`, cause `outside_window`, at the custody record.
- Fix: re-adopt with a key whose window covers the date (accept).
