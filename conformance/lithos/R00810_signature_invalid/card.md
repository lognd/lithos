# `R00810 signature_invalid`

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: one `measured` carry `carries/bench_i_a.lart` with `signed_by: op_alice`, the key row present in `operators` with a window covering `appended_at`, and the `---custody` `signature` with one byte flipped.
- Expected: refused `R00810 signature_invalid`, cause `signature_bad`, at the carry's `signature` record; the carry loses `measured`.
- Fix: re-sign the carry by re-running the bench with the operator key (accept: the correct signature).
