+++
id = "01MA5M6N7K1Q57AP8N95PY1WVP"
title = "Corpus: quartzite pct cases: Duty3 interval, mixed Duty3 scales, negative .trunc, clamp kept"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-18T22:26:15Z"
updated = "2026-12-25T06:46:22Z"
idempotency_key = "qz-pct-corpus-2026-12-18"
labels = ["creates:conformance/quartzite/Q25505_fixed_scales_mixed__duty3_*/**", "creates:conformance/quartzite/Q25517_pct_form_not_built__trunc_*/**", "creates:changelog.d/*.md"]
scope = ["conformance/quartzite/Q25513_duty_out_of_range__duty3_*/**", "conformance/quartzite/Q25513_duty_out_of_range__binary_proven_accept/**", "conformance/quartzite/Q25505_fixed_scales_mixed__duty3_*/**", "conformance/quartzite/Q25517_pct_form_not_built__trunc_*/**", "changelog.d/*.md"]

[[acceptance]]
text = "Q25513 duty3_* and binary_proven_accept stubs become full cases (refuse/accept differ by one fix) per N14-L580..L582; Q25505 Duty3 mixed binary scales and Q25517 negative-source .trunc exist as full cases per N14-L642/L643"
bound = true

[[acceptance]]
text = "pre-land checks run and recorded: codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint, gates, grammar gate"
bound = true
+++
