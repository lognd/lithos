# tools/ gate findings summary
Status: current

Run of `python -I tools/gates.py docs/spec --conformance conformance` on 2026-12-12 (~V9SX60Y).
Counts are a snapshot of these rebuilt tools, not of the handoff's original gates (found later in
the research tree; the grammar gate is imported under [grammar/](grammar/README.md)).

| Gate | Result |
|---|---|
| codes_lint | pass; 76 cites of retired or dropped codes outside CODES, DECISIONS and registry/ are reported, not failed |
| codes_index | pass; 1442 rows (1335 active, 107 retired), 0 parse problems |
| link_check | pass; 9377 of 9377 links resolve |
| ascii_check | pass; 0 findings in 350 files |
| keywords_check | pass; 1343 tsv rows, 1 warning (tsv_class, line 113) |
| conformance_lint | fail: missing 744, accept_missing 17, refuse_missing 16, differential_required_missing 7, bad_case_name 5, stub_named_by_card 2, role_path_missing 1 |

Strict PEG grammar gate (imported, ~QCF4TWP): `python -I tools/grammar/check_grammar.py docs/spec
--corpus conformance` fails: 923/1062 spec blocks and 1427/1593 corpus files pass (new_fail 305,
seed 192/192); see [docs/spec_review/QCF4TWP/](../docs/spec_review/QCF4TWP/).
