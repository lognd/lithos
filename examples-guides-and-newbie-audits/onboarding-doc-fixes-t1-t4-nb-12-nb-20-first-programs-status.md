+++
id = "01MA57JFMZCZCV3TNYY5EZ4BFC"
title = "Onboarding doc fixes T1-T4 (NB-12..NB-20): first_programs status table, README and using_* guides, reading guide, glossary"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-18T18:45:31Z"
updated = "2026-12-25T06:45:09Z"
scope = ["docs/spec/quartzite/00_front/01_first_programs.md", "README.md", "docs/using_qz.md", "docs/using_cup.md", "docs/using_lithos.md", "docs/spec/quartzite/00_front/how_to_read_this_document.md", "docs/spec/GLOSSARY.md"]

[[acceptance]]
text = "first_programs.md carries a Build status table whose every claim matches repo state, and NB-14..NB-17, NB-20 and the NB-12 citation paths are applied without touching the c6e/T6-owned lines"
bound = true

[[acceptance]]
text = "README.md and docs/using_*.md: the examples count and gap wording match examples/, and the grep tip reads grep -rnE with a docs/spec path (NB-12, NB-18)"
bound = true

[[acceptance]]
text = "how_to_read_this_document.md and GLOSSARY.md: handoff/ replaced by docs/spec/, Q and N14-L notation explained, glossary entries pct, Duty, scale, mantissa, profile (qz), bringup disambiguation, commit at (qz) added (NB-12, NB-13, NB-19)"
bound = true

[[acceptance]]
text = "ascii_check, link_check, codes_lint, codes_index, keywords_check, conformance_lint and gates.py are clean on the branch (only the 7 known differential_required_missing may fail)"
bound = true
+++
