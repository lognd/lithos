# `R00810 signature_invalid` -- key_absent

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: the carry's `signed_by: op_bob` names a key that is in no `operators` row of the manifest.
- Expected: refused `R00810 signature_invalid`, cause `key_absent`, naming `op_bob`.
- Fix: add the key row (accept: `op_bob` in `operators` with a window and `signs` that cover the carry).
