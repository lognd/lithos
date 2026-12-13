# lithos docs index
Status: current

Every page under `docs/` is reachable from this index (frob rule `DOC007 orphan-doc-page`).

## Specification
- [docs/spec/README.md](spec/README.md): the normative lithos spec (handoff r51). It changes only
  through a numbered decision row (see the handoff below, section 3).

## Notes
- [notes/CODE_AGENT_HANDOFF.md](notes/CODE_AGENT_HANDOFF.md): rules, gates and known traps for agents.
- [notes/KNOWN_GAPS_r51.md](notes/KNOWN_GAPS_r51.md): stated costs and known-open items of r51.
- [notes/agent_brief.md](notes/agent_brief.md): the brief every wave agent reads first.
- [notes/math_kernels.md](notes/math_kernels.md): design note on the math kernels and solvers (proofs, precompute, device, simulators).
- [notes/toolchain_design.md](notes/toolchain_design.md): design note on the first-party firmware toolchain (backend, linker, `LIR@1`, `Obj@1`); owner questions open.
- [notes/open_questions.md](notes/open_questions.md): open owner questions and the delegated decisions.
- [notes/languages/core.md](notes/languages/core.md): plain account of the shared core (regolith) and lithos toolchain.
- [notes/languages/cuprite.md](notes/languages/cuprite.md): plain account of cuprite.
- [notes/languages/quartzite.md](notes/languages/quartzite.md): plain account of quartzite.
- [notes/languages/galena.md](notes/languages/galena.md): plain account of galena.
- [notes/languages/hematite.md](notes/languages/hematite.md): plain account of hematite.
- [notes/languages/fluorite.md](notes/languages/fluorite.md): plain account of fluorite.

## Spec reviews
Findings and proposed edits of the spec review tickets, one directory per area under
`docs/spec_review/`.
- [spec_review/lithos/REVIEW.md](spec_review/lithos/REVIEW.md): lithos umbrella and regolith kernel.
- [spec_review/cuprite/REVIEW.md](spec_review/cuprite/REVIEW.md): cuprite.
- [spec_review/quartzite/REVIEW.md](spec_review/quartzite/REVIEW.md): quartzite.
- [spec_review/products_02/README.md](spec_review/products_02/README.md): galena, hematite, fluorite; [findings](spec_review/products_02/REVIEW.md).
- [spec_review/CD8T17G/ROWS.md](spec_review/CD8T17G/ROWS.md): galena, hematite, fluorite rows (products_rest, corpus_02, products_02 S2).
- [spec_review/J970NWZ/ROWS.md](spec_review/J970NWZ/ROWS.md): galena, hematite, fluorite rows (r2 vet and newbie products_rest).
- [spec_review/YY6NME3/ROWS.md](spec_review/YY6NME3/ROWS.md): quartzite s16, s20-s23 audit rows (N14-Q149..Q163, CODES moves).
- [spec_review/41Q73AQ/ROWS.md](spec_review/41Q73AQ/ROWS.md): G.1b `regen` retime after N14-M214 (N14-Q164).
- [spec_review/C939SQS/ROWS.md](spec_review/C939SQS/ROWS.md): lithos ch1-3, 13, crate plan 14, tools 10.3-10.5 rows (N14-L200..L228, CODES and out-of-scope edits).
- [spec_review/AP08JPE/ROWS.md](spec_review/AP08JPE/ROWS.md): r2 veteran, newbie and history audits of lithos ch1-3, 10, 11, 13, registry (proposed rows, routed edits, owner questions).
- [spec_review/PHFFRPS/ROWS.md](spec_review/PHFFRPS/ROWS.md): r2 veteran and newbie audits of cuprite (proposed rows N14-C86..C93, owner questions).
- [spec_review/S47N490/ROWS.md](spec_review/S47N490/ROWS.md): r3 wave A safety fixes and confirmed errors, all six products (N14-L365..L369, H52..H56, F58..F62, C104..C107, Q184, Q185, GA-38, GA-39, GA-52). Per package: [A-L](spec_review/S47N490/ROWS-A-L.md), [A-H](spec_review/S47N490/ROWS-A-H.md), [A-F](spec_review/S47N490/ROWS-A-F.md), [A-G](spec_review/S47N490/ROWS-A-G.md), [A-C](spec_review/S47N490/ROWS-A-C.md), [A-Q](spec_review/S47N490/ROWS-A-Q.md).
- [spec_review/DAGZFH1/ROWS.md](spec_review/DAGZFH1/ROWS.md): r3 wave B compaction and admission, all six products (seven package row files, integration seams, gate numbers against main, what Wave C clears). Package rows: [B-L1](spec_review/DAGZFH1/ROWS-B-L1.md), [B-L2](spec_review/DAGZFH1/ROWS-B-L2.md), [B-C](spec_review/DAGZFH1/ROWS-B-C.md), [B-G](spec_review/DAGZFH1/ROWS-B-G.md), [B-Q](spec_review/DAGZFH1/ROWS-B-Q.md), [B-H](spec_review/DAGZFH1/ROWS-B-H.md), [B-F](spec_review/DAGZFH1/ROWS-B-F.md).
- X6J5VT2 (numerics, timing and overnight decisions; integrator seams and the N14-Q212 erratum in N-Q section 6 and Open 1): [N-L](spec_review/X6J5VT2/ROWS-N-L.md), [N-Q](spec_review/X6J5VT2/ROWS-N-Q.md), [N-H](spec_review/X6J5VT2/ROWS-N-H.md).
- [spec_review/PK3D574/ROWS-T.md](spec_review/PK3D574/ROWS-T.md): package T, first-party toolchain (N14-Q221, N14-Q222, N14-L399), Verilator text under GA-55, `ddegF`, listing respells.
- [spec_review/PK3D574/ROWS-C12.md](spec_review/PK3D574/ROWS-C12.md): packages C-1, C-2, registry merge of every pending ROWS file (DECISIONS, CODES, CANON, keywords, facts, GLOSSARY, 3.A, grammar, RENUMBER, decision indexes).
- [spec_review/VTBBTGT/ROWS-L.md](spec_review/VTBBTGT/ROWS-L.md): r4 package P-L, lithos side of the r4 newbie, pessimist and compact audits (own-toolchain and C-object errata, retired words on entry pages, ladder exhaustion, `pow`, licence text).
- [spec_review/ST200V7/ROWS.md](spec_review/ST200V7/ROWS.md): gaps of the slice 1 test writers decided in quartzite 29.5 (N14-Q235..Q239, N14-L409; trap sites, one name space, record offsets, `mc` operand values, stage-9 defect forms, AN7).

## Repository
- [../README.md](../README.md): repository overview, layout, build and CI.
