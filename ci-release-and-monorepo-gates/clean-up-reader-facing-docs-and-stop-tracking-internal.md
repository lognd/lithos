+++
id = "01M9TMPNQEJRP733V7PMYGYDDN"
title = "Clean up reader-facing docs and stop tracking internal process files"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-14T16:03:21Z"
updated = "2026-12-25T06:38:35Z"
scope = ["README.md", "grimble.toml", "grimble.lock", ".gitignore", "COMMS/**", "docs/README.md", "docs/notes/*.md", "docs/notes/languages/**", "docs/spec/README.md", "docs/spec/lithos/00_README.md", "docs/spec/lithos/01_overview/1_7_starting_a_new_design.md", "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md", "docs/spec/quartzite/00_front/01_first_programs.md", "tools/README.md", "tools/verify_links.py", "tools/arch_to_grmb.py", "tools/grammar/README.md", "design/model.grmb", "design/caps/repo_support.grmb", "docs/spec/cuprite/**", "docs/spec/galena/**", "docs/spec/quartzite/**", "docs/spec/lithos/**", "docs/build.md", "docs/using_qz.md", "docs/spec_review/**", "design/**", "crates/quartzite/**", "crates/lithos/**", "frob.lock", "changelog.d/01M9RB0WFWTPC3NCCPMRKT54G3.fixed.md", "conformance/quartzite/README.md", "conformance/quartzite/_toolchain/README.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "Reader-facing docs match what qz check and qz build do on examples/blinky and every relative link resolves"
bound = true

[[acceptance]]
text = "Internal process files are untracked, stay on disk, and no tracked config refers to them"
bound = true
+++
