# G90111 `clock_source_unknown`, note `clock_source`

Status: current

Case of `G90111 clock_source_unknown` (formerly a cause or note of `G90101 target_cannot_honor`; split by decision GA-66), decisions GA-41, GA-62 and GA-63. Rule: `from: kit.<name>` names no entry of the selected kit's `clock_sources` (6.7, Clock sources); the ECP5 `@0` kit declares `clock_sources: {}` (6.15). Primary span: the `kit.hfosc` source (`src/main.gln:3:28`).

The refusing source selects `lattice.ecp5@0` over the kit board package `cuprite:kit.lattice.ecp5_evn@1` (6.15, Boards; cuprite 7.3b, decision N14-C105). The accepting source is the same fabric on the iCE40UP kit over `cuprite:kit.lattice.ice40up_brk@1`, whose kit declares `hfosc(div: 1 | 2 | 4 | 8)`. No authored cuprite board is needed: both boards are first-party kit fixtures (the earlier sketch asked for an iCE40UP5K board variant). Nothing was run: no galena compiler exists yet.
