# `R00810 signature_invalid` -- labs_report_signed_in_window_accept

Status: current; red until regolith-carry emits the cause (stub: the signed carry and key fixtures are not written yet).

- Rule: Every `R00810 signature_invalid` diagnostic names one cause of the closed list `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; the code is an error at every cause and is not waivable (4.8 Validity, decision N14-L696).
- Workspace sketch: accept: an imported report signed by a `labs` key at covered `signed_at` 2026-05-10, the key retired since with `valid = "2026-01-01..=2026-05-31"`, imported on 2026-07-01: the report still verifies; refuse: the same report with `signed_at` 2026-06-02.
- Expected: the accept run emits no `R00810 signature_invalid`; the refuse run emits it with cause `outside_window`.
- Fix: none: the case pins that a `labs` report is judged at its `signed_at`, not at import.
