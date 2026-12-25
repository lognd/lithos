+++
id = "01MA5ZJ5QYT6GR3D2WKWRQVH23"
title = "Spec: fix vet findings of KY9NE5V (pct u7 code, duty3 field code, amendments)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAHZWM1WPVVD9M84ZCQGM"
reporter = "logandapp"
created = "2026-12-19T01:44:46Z"
updated = "2026-12-25T06:46:39Z"
scope = ["docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/lithos/04_regolith/4_11_diagnostic_registry.md", "docs/spec/galena/6_13_diagnostics.md", "docs/spec/quartzite/**", "conformance/quartzite/**"]

[[acceptance]]
text = "Q25517 text no longer lists pct<u7>; pct<u7> is Q25511 and its case moved to Q25511_pct_width_invalid__u7"
bound = true

[[acceptance]]
text = "Q25522 duty3_field_invalid registered (CODES, s32, stub case) and N14-L754 names it; N14-L752 names section duty_writes"
bound = true

[[acceptance]]
text = "N14-L694/L720, L713/L718, L756, L691, L690/L663, L679, L707, L712, L650 amended with the vet fixes"
bound = true

[[acceptance]]
text = "codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint and gates.py pass (only the known 7 differential_required_missing)"
bound = true
+++
