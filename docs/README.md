# lithos documentation

Status: current

New here: the quickstart is in the [repository README](../README.md#quickstart); the runnable
workspaces are in [examples/](../examples).

## Guides

- [Building lithos](build.md): prerequisites, build, tests, contributing.
- [Using qz](using_qz.md): commands, outputs, diagnostics and limits of the compiler today.
- [Using cup](using_cup.md): the board checker today: verb, flags, outputs, limits.
- [Using lithos](using_lithos.md): the `lithos` command is a stub today; what to run instead.

## Specification

- [Specification](spec/README.md): the normative lithos specification. It describes much more
  than is built, and changes only through a numbered decision row in
  [the decision log](spec/DECISIONS.md).

Some records cite working notes by name (plans, open questions). Those notes are not part of
this repository.

## Repository

- [Repository overview](../README.md)
- [Repository scripts](../tools/README.md)
- [Conformance suite](../conformance/README.md)

## Spec reviews

Dated records, not normative: findings and proposed edits of reviews of the specification. Each
directory under `spec_review/` is named for an area or a ticket.

### By area

- [lithos review](spec_review/lithos/REVIEW.md): lithos umbrella and regolith kernel.
- [cuprite review](spec_review/cuprite/REVIEW.md): cuprite.
- [quartzite review](spec_review/quartzite/REVIEW.md): quartzite.
- [galena, hematite and fluorite review](spec_review/products_02/README.md); [findings](spec_review/products_02/REVIEW.md).

### By ticket

#### F8NM0X9

- [galena audit and proposed decision rows](spec_review/F8NM0X9/galena_audit.md)

#### CD8T17G

galena, hematite, fluorite rows (products_rest, corpus_02, products_02 S2).

- [Rows](spec_review/CD8T17G/ROWS.md)

#### J970NWZ

galena, hematite, fluorite rows (r2 vet and newbie products_rest).

- [Rows](spec_review/J970NWZ/ROWS.md)

#### YY6NME3

quartzite s16, s20-s23 audit rows (N14-Q149..Q163, CODES moves).

- [Rows](spec_review/YY6NME3/ROWS.md)

#### 41Q73AQ

G.1b `regen` retime after N14-M214 (N14-Q164).

- [Rows](spec_review/41Q73AQ/ROWS.md)

#### C939SQS

lithos ch1-3, 13, crate plan 14, tools 10.3-10.5 rows (N14-L200..L228, CODES and out-of-scope edits).

- [Rows](spec_review/C939SQS/ROWS.md)

#### AP08JPE

r2 veteran, newbie and history audits of lithos ch1-3, 10, 11, 13, registry (proposed rows, routed edits, owner questions).

- [Rows](spec_review/AP08JPE/ROWS.md)

#### PHFFRPS

r2 veteran and newbie audits of cuprite (proposed rows N14-C86..C93, owner questions).

- [Rows](spec_review/PHFFRPS/ROWS.md)

#### S47N490

r3 wave A safety fixes and confirmed errors, all six products (N14-L365..L369, H52..H56, F58..F62, C104..C107, Q184, Q185, GA-38, GA-39, GA-52).

- [Rows](spec_review/S47N490/ROWS.md)
- [A-L](spec_review/S47N490/ROWS-A-L.md)
- [A-H](spec_review/S47N490/ROWS-A-H.md)
- [A-F](spec_review/S47N490/ROWS-A-F.md)
- [A-G](spec_review/S47N490/ROWS-A-G.md)
- [A-C](spec_review/S47N490/ROWS-A-C.md)
- [A-Q](spec_review/S47N490/ROWS-A-Q.md)

#### DAGZFH1

r3 wave B compaction and admission, all six products (seven package row files, integration seams, gate numbers against main, what Wave C clears).

- [Rows](spec_review/DAGZFH1/ROWS.md)
- [B-L1](spec_review/DAGZFH1/ROWS-B-L1.md)
- [B-L2](spec_review/DAGZFH1/ROWS-B-L2.md)
- [B-C](spec_review/DAGZFH1/ROWS-B-C.md)
- [B-G](spec_review/DAGZFH1/ROWS-B-G.md)
- [B-Q](spec_review/DAGZFH1/ROWS-B-Q.md)
- [B-H](spec_review/DAGZFH1/ROWS-B-H.md)
- [B-F](spec_review/DAGZFH1/ROWS-B-F.md)

#### X6J5VT2

Numerics, timing and overnight decisions; integrator seams and the N14-Q212 erratum in N-Q section 6 and Open 1.

- [N-L](spec_review/X6J5VT2/ROWS-N-L.md)
- [N-Q](spec_review/X6J5VT2/ROWS-N-Q.md)
- [N-H](spec_review/X6J5VT2/ROWS-N-H.md)

#### PK3D574

Package T, first-party toolchain (N14-Q221, N14-Q222, N14-L399), Verilator text under GA-55, `ddegF`, listing respells.

Packages C-1, C-2, registry merge of every pending ROWS file (DECISIONS, CODES, CANON, keywords, facts, GLOSSARY, 3.A, grammar, RENUMBER, decision indexes).

- [Package T](spec_review/PK3D574/ROWS-T.md)
- [Packages C-1 and C-2](spec_review/PK3D574/ROWS-C12.md)

#### VTBBTGT

r4 package P-L, lithos side of the r4 newbie, pessimist and compact audits (own-toolchain and C-object errata, retired words on entry pages, ladder exhaustion, `pow`, license text).

- [Rows](spec_review/VTBBTGT/ROWS-L.md)

#### ST200V7

Gaps of the slice 1 test writers decided in quartzite 29.5 (N14-Q235..Q239, N14-L409; trap sites, one name space, record offsets, `mc` operand values, stage-9 defect forms, AN7).

- [Rows](spec_review/ST200V7/ROWS.md)

### Other records

- 04Y1TJR: [findings](spec_review/04Y1TJR/findings.md)
- 1F6TDBN: [ROWS](spec_review/1F6TDBN/ROWS.md)
- 2GJAT8A: [ROWS](spec_review/2GJAT8A/ROWS.md)
- 4WFE9R6: [ROWS](spec_review/4WFE9R6/ROWS.md)
- 5E5KJS4: [ROWS](spec_review/5E5KJS4/ROWS.md)
- 89FYZG0: [ROWS](spec_review/89FYZG0/ROWS.md)
- AE2096H: [ROWS](spec_review/AE2096H/ROWS.md)
- B6AV8A5: [ROWS](spec_review/B6AV8A5/ROWS.md)
- D2JEP74: [ROWS](spec_review/D2JEP74/ROWS.md)
- D5YA5NX: [AFFECTED](spec_review/D5YA5NX/AFFECTED.md)
- DY3C2XS: [ROWS](spec_review/DY3C2XS/ROWS.md)
- HPVA0FK: [ROWS](spec_review/HPVA0FK/ROWS.md)
- HTW1NZ4: [ROWS](spec_review/HTW1NZ4/ROWS.md)
- MMMJC63: [FINDINGS](spec_review/MMMJC63/FINDINGS.md), [ROWS](spec_review/MMMJC63/ROWS.md)
- NV9PZ5T: [ROWS](spec_review/NV9PZ5T/ROWS.md)
- PK3D574: [ROWS-C3](spec_review/PK3D574/ROWS-C3.md)
- QCF4TWP: [indep_results](spec_review/QCF4TWP/indep_results.md), [rs_compare](spec_review/QCF4TWP/rs_compare.md)
- V2PMYQM: [ROWS](spec_review/V2PMYQM/ROWS.md)
- VTBBTGT: [ROWS-H](spec_review/VTBBTGT/ROWS-H.md), [ROWS-I](spec_review/VTBBTGT/ROWS-I.md), [ROWS-Q](spec_review/VTBBTGT/ROWS-Q.md)
- XH6SC52: [ROWS](spec_review/XH6SC52/ROWS.md)
- lithos: [REVIEW](spec_review/lithos/REVIEW.md)
- galena follow-ups: [GALENA_FOLLOWUP_GAPS](spec_review/GALENA_FOLLOWUP_GAPS.md)
- W8 front: [W8_claims_front](spec_review/W8_claims_front.md)
