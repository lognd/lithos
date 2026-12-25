+++
id = "01MAP00PK9J37QWZ0HSZB95QRV"
title = "spec: commit release packages RELEASE_3/5/7 text, proof, references, vectors under docs/spec_review/releases/RELEASE_n/ (with first ticket of each release)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MANYAG6HAXKF195FKSFJVNBW"
reporter = "logandapp"
created = "2026-12-25T07:00:33Z"
updated = "2026-12-25T07:00:33Z"
labels = ["spec", "creates:docs/spec_review/releases/**"]
scope = ["docs/spec_review/releases/**"]

[[acceptance]]
text = "docs/spec_review/releases/RELEASE_3, RELEASE_5 and RELEASE_7 each hold text, proof, references and vectors copied from final_spec/D_decisions_and_releases/RELEASE_n, and a grep of them finds no tool or vendor names"
bound = false
+++

Source: final_spec/D_decisions_and_releases/RELEASE_n/ in C:/Users/logan/Downloads/lithos-work. Constraints: files must carry no tool or vendor names and cite no untracked notes. Vectors and refs used by tests should sit beside the tests; the package links there. Land each release's package with the first ticket of that release.
