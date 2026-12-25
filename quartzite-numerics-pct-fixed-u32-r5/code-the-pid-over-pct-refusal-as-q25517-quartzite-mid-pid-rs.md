+++
id = "01MA55F12WRWN71DV637E28G1Z"
title = "code the pid-over-pct refusal as Q25517 (quartzite-mid pid.rs)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T18:08:40Z"
updated = "2026-12-25T06:45:06Z"
scope = ["crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/tests/pid.rs", "conformance/quartzite/Q25517_pct_form_not_built__pid*/**"]

[[acceptance]]
text = "a pid whose Q or U is pct is refused as MidFailure::User with Q25517 pct_form_not_built, naming the binary workaround; the uncoded Err(String) path no longer escapes; binary pid behaviour is unchanged"
bound = true
+++
