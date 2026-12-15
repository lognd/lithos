+++
id = "01M9PM4Q9E79RVGT1NQSJXA2JJ"
title = "Code quality: 57 grimble code findings in tools/ and slice prep (LOG001/COH002/COH001)"
type = "bug"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-13T02:36:35Z"
updated = "2026-12-15T04:35:53Z"
labels = ["no-story"]
scope = ["tools/**", "conformance/lithos/_fixtures/slice_prep/**", "conformance/quartzite/_toolchain/mc/thumb/**", ".gitignore"]

[[acceptance]]
text = "Given the ticket branch, when grimble check runs, then it reports no error finding under conformance/"
bound = false

[[acceptance]]
text = "Given slice steps, when prep.plan runs, then it yields each step's actions followed by its commit and refuses an unknown or empty step list"
bound = false
+++

grimble check (0.533.4) code findings in tools/ and the slice prep fixture classified as code defects by ~QG50J2N. LOG001: route output through tools/_log.py. COH002 rows here perform I/O (open, write, isfile, isdir, listdir, read) in a decision branch; the 15 COH002 whose only effects are pure calls (join, relpath, iter, sum..) are tool false positives and are not listed. Do not waive to lower the count.

- `COH001` conformance/lithos/_fixtures/slice_prep/prep.py:122 `plan` does 2 independent jobs; extract each job into its own unit
- `LOG001` conformance/lithos/_fixtures/slice_prep/prep.py:152 direct output (stream via `logging.basicConfig`): StreamHandler() defaults to stderr; basicConfig(stream=) and
- `COH002` tools/codes_index.py:140 `main` decides on computed data and performs effects in the branch (case_status); return the decision and act 
- `COH002` tools/codes_lint.py:49 `defining_files` decides on computed data and performs effects in the branch (isfile); return the decision and
- `COH002` tools/conformance_lint.py:204 `check_case` decides on computed data and performs effects in the branch (join, isdir); return the decision an
- `COH002` tools/conformance_lint.py:217 `check_case` decides on computed data and performs effects in the branch (join, isdir, join, isdir, join, isdi
- `COH002` tools/conformance_lint.py:246 `check_case` decides on computed data and performs effects in the branch (check_at); return the decision and a
- `COH002` tools/conformance_lint.py:253 `check_case` decides on computed data and performs effects in the branch (count_lines); return the decision an
- `COH002` tools/conformance_lint.py:309 `main` decides on computed data and performs effects in the branch (listdir, join, isdir, check_case); return 
- `COH002` tools/conformance_lint.py:312 `main` decides on computed data and performs effects in the branch (check_case); return the decision and act i
- `COH002` tools/conformance_lint.py:335 `main` decides on computed data and performs effects in the branch (join, isdir); return the decision and act 
- `COH002` tools/grammar/check_grammar.py:84 `corpus_blocks` decides on computed data and performs effects in the branch (relpath, replace, open); return t
- `LOG001` tools/grammar/check_grammar.py:98 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:100 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `COH001` tools/grammar/check_grammar.py:146 `cst` does 2 independent jobs; extract each job into its own unit
- `COH002` tools/grammar/check_grammar.py:227 `main` decides on computed data and performs effects in the branch (open); return the decision and act in the 
- `COH002` tools/grammar/check_grammar.py:234 `main` decides on computed data and performs effects in the branch (open, write, write); return the decision a
- `COH002` tools/grammar/check_grammar.py:240 `main` decides on computed data and performs effects in the branch (open, write, write); return the decision a
- `LOG001` tools/grammar/check_grammar.py:334 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:377 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:378 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:381 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:382 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:383 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:386 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_grammar.py:387 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `COH001` tools/grammar/check_keywords.py:34 `main` does 2 independent jobs; extract each job into its own unit
- `COH002` tools/grammar/check_keywords.py:43 `main` decides on computed data and performs effects in the branch (open); return the decision and act in the 
- `COH002` tools/grammar/check_keywords.py:108 `main` decides on computed data and performs effects in the branch (join, open); return the decision and act i
- `LOG001` tools/grammar/check_keywords.py:178 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/check_keywords.py:182 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `COH001` tools/grammar/cst_checks.py:22 `item_heads` does 2 independent jobs; extract each job into its own unit
- `COH001` tools/grammar/cst_checks.py:97 `check` does 2 independent jobs; extract each job into its own unit
- `LOG001` tools/grammar/gen_keywords.py:76 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/gen_keywords.py:78 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/gen_keywords_tsv.py:82 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/gen_keywords_tsv.py:83 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `LOG001` tools/grammar/gen_keywords_tsv.py:87 direct output (stdout via `builtins.print`): writes to sys.stdout (or file=). Route it through the logging lay
- `COH002` tools/grammar/indep/rs_compare.py:132 `main` decides on computed data and performs effects in the branch (open, write, write); return the decision a
- `COH002` tools/grammar/indep/run_corpus.py:62 `grammar_findings` decides on computed data and performs effects in the branch (read); return the decision and
- `COH001` tools/grammar/indep/run_corpus.py:133 `_run_threaded` does 2 independent jobs; extract each job into its own unit
- `COH002` tools/grammar/indep/run_corpus.py:196 `collect_dir` decides on computed data and performs effects in the branch (relpath, replace, join, read); retu
- `COH002` tools/grammar/indep/run_corpus.py:238 `main` decides on computed data and performs effects in the branch (collect_fences); return the decision and a
- `COH002` tools/grammar/indep/run_corpus.py:240 `main` decides on computed data and performs effects in the branch (collect_dir); return the decision and act 
- `COH002` tools/grammar/indep/run_corpus.py:242 `main` decides on computed data and performs effects in the branch (collect_dir); return the decision and act 
- `COH002` tools/grammar/indep/run_corpus.py:266 `main` decides on computed data and performs effects in the branch (write_md); return the decision and act in 
- `COH002` tools/grammar/indep/run_corpus.py:268 `main` decides on computed data and performs effects in the branch (open); return the decision and act in the 
- `COH001` tools/grammar/step6.py:78 `q10316` does 2 independent jobs; extract each job into its own unit
- `COH002` tools/keywords_check.py:263 `main` decides on computed data and performs effects in the branch (open, write); return the decision and act 
- `COH002` tools/keywords_check.py:266 `main` decides on computed data and performs effects in the branch (open, write); return the decision and act 
- `COH002` tools/keywords_check.py:272 `main` decides on computed data and performs effects in the branch (open, write); return the decision and act 
- `COH002` tools/link_check.py:122 `main` decides on computed data and performs effects in the branch (exists, isfile); return the decision and a
- `COH002` tools/verify_links.py:77 `classify` decides on computed data and performs effects in the branch (basename, join, isfile, open); return 
- `COH002` tools/verify_links.py:79 `classify` decides on computed data and performs effects in the branch (open); return the decision and act in 
- `COH002` tools/verify_links.py:117 `check_ref` decides on computed data and performs effects in the branch (open); return the decision and act in
- `COH002` tools/verify_links.py:169 `scan_file` decides on computed data and performs effects in the branch (classify); return the decision and ac
- `COH002` tools/verify_links.py:193 `scan_file` decides on computed data and performs effects in the branch (check_ref); return the decision and a
