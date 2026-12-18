# `R00810 signature_invalid` -- signed_at_absent

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: an imported lab report signed by a `labs` key whose covered fields hold no `signed_at`.
- Expected: refused `R00810 signature_invalid`, cause `signed_at_absent`.
- Fix: import the report with its covered `signed_at` (accept).
