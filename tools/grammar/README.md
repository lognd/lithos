# tools/grammar/ -- the strict PEG grammar gate
Status: current

The programs that grammar.ebnf.md (Specification checks) names. They are the original gate
scripts, imported by ticket ~QCF4TWP from the maintainers' research tree (newest copy; backups
and an older copy were not imported). Python standard library only, run as
`python -I`. Up: [tools/README.md](../README.md). Results: [strict_summary.txt](../../docs/spec_review/QCF4TWP/strict_summary.txt),
[strict_report.tsv](../../docs/spec_review/QCF4TWP/strict_report.tsv), [rs_compare.md](../../docs/spec_review/QCF4TWP/rs_compare.md),
[indep_results.md](../../docs/spec_review/QCF4TWP/indep_results.md).

| File | Job | Import |
|---|---|---|
| `check_grammar.py <spec> [--corpus <conformance>] [--report T] [--baseline T] [--quiet]` | closure, every tagged fence, 192 seed cases, CST checks, step 6, baseline ratchet | patched (below) |
| `peg.py` | grammar loader, closure check, packrat matcher, refusal selection, tree matcher | byte copy |
| `cst_checks.py` | CST checks 1, 3, 5, 6, 9, 10, 13, the galena `params` part of 7, `Q10339` | patched (below) |
| `step6.py` | Refusals step 6 marker predicates (16 rows) | patched (below) |
| `check_keywords.py <spec>` | registry words vs parsed blocks, meanings, homonyms | patched (below) |
| `gen_keywords.py <spec> --check`, `gen_keywords_tsv.py <spec> --check` | keywords.md generated block; tsv bootstrap | byte copy. WITHOUT `--check` `gen_keywords.py` REWRITES docs/spec keywords.md: always pass `--check` |
| `keywords_allow.tsv`, `baseline.tsv` | allow list; empty baseline (header only) | byte copy |

Patches to the copies (diff against the source is exactly these):

1. `threading.stack_size(512 MiB)` -> 200 MiB in `check_grammar.py` and `check_keywords.py`
   (Windows rejects 512 MiB; 256 MiB is rejected too on ARM64 Python 3.12).
2. `check_grammar.py --corpus <dir>` (function `corpus_blocks`): every `.qz .qzp .qzf .gln .cup .hem
   .flu` file under the conformance root is one more block; the file a stage-1 case's first
   `[[refuse]] at` names must give that code on that line (a step-6 code only through its row, as for
   cards), every other file must parse and pass the CST checks. Corpus counts print on a `CORPUS` line.
3. `<FACT>` loader (ticket PK3D574, decision N14-L354): `load_facts` reads `lithos/registry/facts.tsv`
   when present and adds every fact word to `<CLAUSE>` (a `product` column scopes a row; without one a row
   joins every product); a `FACTS rows=` line prints the count. CST check 14 (fact slot) is not implemented.
   The galena regmap seed uses the shared register row order once facts are loaded.
4. `cst_checks.py` check 3: a brace inside a `param` (a galena port attribute record, GA-40) is a record
   (`,` entries), never the module's body. The PEG side (`param` takes `[brace]`; `type_post` tries
   `async(..)` before `NAME`) is a grammar.ebnf.md edit proposed in `docs/spec_review/PK3D574/ROWS-C3.md`.
5. Ticket A3EC7MK: block file names use `/` on every host (the `/cards/` refuse test failed on Windows);
   `NOT_EMITTED` (decision N14-L442) lists the lexical codes held only by `regolith-syntax`, whose corpus
   refuse files must parse here; `cst_checks.py` raises `Q10339 spelling_bang_noreturn` and leaves `220R`,
   `4k7` in a quartzite file to `Q20308`, `Q20315` (N14-Q182).
6. Decision N14-M276: `watchdog` heads an item again, so `step6.py` has no predicate for the retired `Q10347`;
   the seeds that tested a comment in front of it use `Q10311`.
7. Pages of 1.0: `check_grammar.py`, `check_keywords.py` and the programs of `indep/` do not go into folders named `1.0`.
   `tools/reference_grammar.py` reads those pages with the grammar of `quartzite/1.0/02_grammar.md`.

Source sha256 (of the originals):

| File | sha256 |
|---|---|
| check_grammar.py | e2824800828f31c8122ca257d71e887b8121b080d309c619af159f3f84d9d6de |
| peg.py | fd053d40855b48b57b2e917a32258a9ef9f0917298a8c0dbb15bec1f4afb71b8 |
| cst_checks.py | 378b992d229b5a25d4ad3c6040dfcbc029aba53abea039c40718a80f755f54b4 |
| step6.py | 5a1d81c824d9d042123bd26e6a935a2d76168c5b4e833a0911987028c4cbd034 |
| check_keywords.py | e6f8083078ec7dd12677e43f25ab59a015d202b06700ed250c68b59652d8c175 |
| gen_keywords.py | 74fd290b86f727a6237d72ea311a56dfeabff918c1bbc4fe72fccc6edd6f77e8 |
| gen_keywords_tsv.py | 3467eaa275dc25681ddc94f7275bcd5093c32a5dba8290b6823ce50ba3c456ea |
| keywords_allow.tsv | 98a0347326b605c950aea4497f8275377943c9673adee18b7d629528ac52faa3 |
| baseline.tsv | 34584fb24b2bd3109b15bb315c1adba4f13abd0db272d42318e5e84c7f47ff1d |

## indep/ -- a second, independent implementation

Written by ~QCF4TWP (tests first) before the originals were found; kept as a cross-check, since two
engines that read the same `peg` fence and agree make interpretation choices visible.

- `indep/peg.py`: loader, closure (undefined, unreachable, left recursion, nullable repetition, bad
  regex), packrat interpreter with a parse tree, Refusals steps 1 to 5, error tokens. Its
  `INTERPRETATION` list names every choice the Notation leaves open. No CST checks, no step 6.
- `indep/run_corpus.py <repo> [--jobs N] [--md OUT] [--list] [--rs-probe EXE]`: spec fences and every
  conformance source.
- `indep/rs_compare.py <repo> <strict_report.tsv> <probe_exe> [--md OUT] [--list]`: the strict gate's
  `--report` against `regolith-syntax` (probe source: the ~QCF4TWP ticket report).

Tests:

```
python -I -m unittest discover -s tools/grammar/tests -t tools/grammar/tests
python -I -m unittest discover -s tools/grammar/indep/tests -t tools/grammar/indep/tests
```

Run (about 3 minutes single-threaded for spec plus corpus):

```
python -I tools/grammar/check_grammar.py docs/spec --corpus conformance --quiet --report out.tsv
```
