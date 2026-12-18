R26345 erasure_violated -- differential case qz_g1_rename
the quartzite G.1 workspace (the BLDC `esc` slice of lithos 14.5, a copy of `examples/bldc_esc`), edit (a) (decisions N14-L339, N14-L73); b/ renames every unit alias a/ declares (`amp`, `volt`); the loadable bytes of `firmware` must not change
join: not run (M1): `lithos check` publishes no carry yet, so the case stays a stub (decision N14-L545); a/ and b/ and golden.txt exist and the golden is the hash of a real `qz build` of a/
note: `qz` does not build a `unit` declaration yet (not built, exit 3), so the aliases sit in `firmware/tests/current_step.qz`, which a build does not read; the rename is vacuous until the front builds `unit` (docs/notes/LC1_GAPS.md G3); `kind` and typestate are kernel notions, not `.qz` tokens
fix: a defect of the tool: report it with the case; the design needs no change
