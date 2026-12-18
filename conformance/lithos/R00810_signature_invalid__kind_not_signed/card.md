# `R00810 signature_invalid` -- kind_not_signed

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: the key row has `signs = ["TestResult@2"]`; the carry is of a different measured kind.
- Expected: refused `R00810 signature_invalid`, cause `kind_not_signed`, naming the kind and the key.
- Fix: add the kind to the key's `signs` in a reviewed manifest edit (accept), or sign with a key that signs it.
