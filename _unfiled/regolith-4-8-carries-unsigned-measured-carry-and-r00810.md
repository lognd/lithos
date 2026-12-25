+++
id = "01MA5DKR2XGQ95NW1X22GJGTHZ"
title = "regolith 4.8 carries: unsigned measured carry and R00810 cause list (audit B RB1, N14-L695, N14-L696)"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-18T20:31:04Z"
updated = "2026-12-25T06:45:38Z"
labels = ["creates:conformance/lithos/R00810_signature_invalid__*/**", "creates:conformance/lithos/R00815_measured_unsigned/**", "creates:conformance/lithos/R00815_measured_unsigned__*/**", "creates:changelog.d/01MA5DKR2XGQ95NW1X22GJGTHZ.changed.md"]
scope = ["docs/spec/lithos/04_regolith/4_8_carries.md", "conformance/lithos/R00810_signature_invalid/**", "conformance/lithos/R00810_signature_invalid__*/**", "conformance/lithos/R00815_measured_unsigned/**", "conformance/lithos/R00815_measured_unsigned__*/**", "changelog.d/01MA5DKR2XGQ95NW1X22GJGTHZ.changed.md"]

[[acceptance]]
text = "4.8 states R00815 measured_unsigned (report outside release, error at release) and the closed R00810 cause list, cites R00807 at the header; corpus cases R00810 per cause and R00815 written as stubs; codes_lint, codes_index, link, ascii, keywords, gates and grammar gates pass; conformance_lint fails only on unregistered_code R00815 until RF registers it"
bound = true
+++
