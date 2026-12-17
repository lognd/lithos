# G90112 `pll_ref_set_unsupported`, note `pll_ref_set`

Status: current

Case of `G90112 pll_ref_set_unsupported` (formerly a cause or note of `G90101 target_cannot_honor`; split by decision GA-66), decisions GA-41, GA-62 and GA-63. Rule (6.7, Clock sources): a `pll:` on a kit source with `pll_ref: false` is refused with note `pll_ref_set`. The iCE40UP kit declares `hfosc: { pll_ref: false }` (6.15). Primary span: the `pll:` key (`src/main.gln:3:47`). The accepting source drops the `pll:` and takes the domain straight from the source (6.7, Domains straight from the source).

Judgement call: the template names two forms, a `pll:` on a program-set board clock whose band is a set of bands and a `pll:` on a `pll_ref: false` kit source. This case is the second form because both boards it needs are first-party kit packages (`cuprite:kit.lattice.ice40up_brk@1`); the first form needs a cuprite board with a clock generator whose frequency is a `setting` with a `register(..)` value source, which no fixture holds (open: a case `__pll_ref_set_board` when one exists). Nothing was run: no galena compiler exists yet.
