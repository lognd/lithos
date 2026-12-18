# `R00810 signature_invalid` -- window_end_inclusive_accept

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: accept: an entry appended 2026-06-30T23:59:59Z under `valid = "2026-01-01..=2026-06-30"` verifies (`..=<to>` runs through the end of that day); refuse: the same entry appended 2026-07-01T00:00:00Z.
- Expected: the accept run emits no `R00810 signature_invalid`; the refuse run emits it with cause `outside_window`.
- Fix: none: the boundary case pins the inclusive end of the window.
