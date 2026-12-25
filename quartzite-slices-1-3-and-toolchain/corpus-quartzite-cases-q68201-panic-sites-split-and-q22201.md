+++
id = "01MA5F43KVK1BEG1BZ2SRX1CCC"
title = "Corpus: quartzite cases Q68201 panic_sites split and Q22201 migrate(from: n-1) (lithos core audit B LB-C1 part, N14-L709 N14-L725)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-18T20:57:28Z"
updated = "2026-12-25T06:46:03Z"
labels = ["creates:conformance/quartzite/Q68201_panic_site_over_budget__*/**", "creates:conformance/quartzite/Q22201_storage_layout_migration_missing__*/**"]
scope = ["conformance/quartzite/Q68201_panic_site_over_budget__*/**", "conformance/quartzite/Q22201_storage_layout_migration_missing__*/**"]

[[acceptance]]
text = "Q68201_panic_site_over_budget__fault_site and __premise_not_counted exist as full cases (refuse/accept differ by one fix) quoting the N14-L709 rule of 23.2"
bound = true

[[acceptance]]
text = "Q22201_storage_layout_migration_missing__no_n_minus_1 exists as a full case (version 3 with only migrate(from: 1)) quoting the N14-L725 rule of 25"
bound = true

[[acceptance]]
text = "pre-land checks run and recorded: codes_lint, codes_index check, link_check, ascii_check, keywords_check, conformance_lint, gates, grammar gate"
bound = true
+++
