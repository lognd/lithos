# H52502 characteristics_stale (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H52502 characteristics_stale (hematite)`.

Rule: A part's drawing cites the current characteristic list.

refuse: the `H52501 characteristics_uncited` accept workspace, after `view characteristics(brk)` has stored the accept list in the content store, with `dist(bottom): +12mm +/- 0.1mm` edited to `+/- 0.05mm` and `cites` left unchanged. accept: a reissued fixture `dwg/DWG-0001-B.pdf` whose text layer prints the token `B:<new hash>` (built by the same script, which also checks that `dwg/DWG-0001.pdf` does not contain it), and `drawing: "dwg/DWG-0001-B.pdf" rev "B" cites "<new hash>"` on `brk`. Further case of this card, a stub under the same recipe: (1) refused: the same edit with `cites` on `brk` replaced by the new hash and `dwg/DWG-0001.pdf` unchanged (its text holds the old token only; message `cites not found in dwg/DWG-0001.pdf`, witness `{ part = "brk", document = "dwg/DWG-0001.pdf" }`).
