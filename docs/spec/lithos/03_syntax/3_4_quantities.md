Up: [3. One syntax](README.md) | Prev: [3.3 Shared declaration grammar](3_3_declaration_grammar.md) | Next: [3.5 The type spine](3_5_type_spine.md)

## 3.4 Quantities, units, intervals, tolerances, uncertainty

### Spellings

On a first reading, the rows a beginner needs are exact quantity, quantity type, interval, symmetric tolerance and delta versus absolute; distributions, correlation groups, ISO classes, boxes and case mappings can wait, and so can the uncertainty rules below the accessor table from "No program-wide switch" on. Within the uncertainty part a first reading can narrow further: the first example and its plain-words paragraph, the `y.wc`, `y.stat` and `y.nominal` rows of the accessor table, the first two sentences of "Claims choose a bound, per claim", "Comparing a band" and "No nominal in a proof".

| Concept | Spelling | Meaning and rules |
|---|---|---|
| Exact quantity | `4.7kohm`, `3.3V`, `0.1[rad/s]` | exact rational times unit; stores silently only when exact in the target type, else write `.to(f32, .round)` (`f32`: a 32-bit floating-point number) |
| Quantity type | `mV<u16>`, `degC<f32>`, `[rad/s]<f32>`, `Hz<u32>` | unit head, then representation; a compound unit head in brackets |
| Interval | `a..=b` closed, `a..b` half-open (closed: both ends included; half-open: the upper end excluded) | the one interval spelling, family-wide, in source and in carry records (CANON K15); outward-rounded when an end is inexact; `0pF..=40pF`, never `..40pF`; `.lo .hi .nominal .width .contains .within .overlaps`; no `==`; `a..b` on a non-integer quantity is `R25415 interval_half_open_quantity`, level `report` ("half-open quantity interval; did you mean `..=`", CANON K15); an interval in a number position is `R25403 interval_as_number` and prints the worst case (comparisons: "Comparing a band", below) |
| Integer range | `0..n`, `0..=n` | the same tokens on integers: `for i in 0..n`, `int<0..=1000>`, `u<clog2(n)>` |
| Vector, matrix, list | `[1, 2, 3]`, `[[1, 0], [0, 1]]`, `[vbat, v3v3]`, `diag([10, 1])` | brackets build collections and never an interval: `[0V, 5V]` in an interval position is `R10317 bracket_as_interval` with the fix-it `0V..=5V` (CANON K15) |
| Symmetric tolerance | `x +/- d` | `d` absolute, `%` or `ppm`; `4.7kohm +/- 1%`, `3.3V +/- 50mV`; the hard bound of a new source |
| Asymmetric tolerance | `x.tol(-5%, +10%)` | same semantics, two-sided limits |
| ISO class tolerance | `10mm +/- H7` | a fit class is a named tolerance table entry (the class literal is lexed as a class only after `+/-`); same `+/-`; the letter case is significant: upper case is a hole class, lower case a shaft class (`h7` at 10mm is `9.985mm..=10.000mm`), and a case that disagrees with the datum's material side is `H50401 tolerance_class_case` |
| Compiler-derived bound | `x +/- auto` | the compiler computes and prints the bound (quartzite, galena); in hematite (v0.5) it is a tolerance allocation from the stack and process rows, graded `allocated` until accepted as literal tolerances (`R26307 allocated_at_release` at release) |
| Distribution | `x +/- d ~ norm(3sigma)`, `x +/- d ~ uniform`, `x +/- d ~ lognorm(3sigma)`, `x.tol(-5%, +10%) ~ trunc(norm(3sigma), lo..=hi)` | optional; `~` declares the spread inside the bound; closed set, see below |
| Correlation group | `correlated { r_sda, r_scl }` | the named sources enter `.stat` as one fully correlated term; `.wc` is unchanged (4.4); a statement at the scope of the sources |
| Box | `box(0mm..=60mm, 0mm..=40mm, 0mm..=12mm)` | a product of intervals; `.contains` on a vector |
| Bit slice | `x[7:4]`, `x[3]`, `a ++ b` | hi:lo inclusive, MSB first in the slice, LSB first in a `layout` |
| Delta vs absolute | `degC`/`ddegC`, `Pa`/`dPa`, `Pag` gauge | kinds never convert implicitly; a delta position takes only the delta unit; a compound unit's temperature factor is the delta kind (3.2, Temperature) |
| Angle | `rad`, `deg`, `rev` (`prefix no`); `Hz` has angle exponent 0, `rad/s` has +1 | a mismatch is `R25314 angle_exponent_mismatch` with a fix-it naming `.tangential(r)` (CANON K22) |
| Sample interval | `tf<z, ts: 1ms>`, `every 1ms`, `at 1kHz` | `fs` is the view `1/ts`, never a type parameter; `Sa` is the count base |
| Percent vs modulo | `5%` percent, `5 % 3` modulo, `5%3` error | symmetric-whitespace rule |
| Quantifier (`over`), the case space | `over power_mode`, `over boundary.temp_op`, `over boundary.states` | the one quantifier clause: a claim holds at every point of the named set or interval |
| Case mapping | `load over boundary.states cases { run: full, sleep: idle }` | a record written by the reader, keyed by the writer's case names; it must give every element of the reader's set exactly one writer case (by `cases`, or in fluorite by a state's `<obligation alias>: <power_mode>` key, fluorite 5.1); an element with none, or with two that disagree, is `R26101 case_space_unmapped` |

### Uncertainty: two bounds, one value

A first example, before the full table (illustrative values):

```quartzite
const r = 10kohm +/- 1%;          // a source: nominal 10kohm, hard bound +/- 100ohm
const r_range = r.wc;             // the interval 9.9kohm..=10.1kohm
require r_max: r.wc.hi <= 10.2kohm;   // a proof reads a bound, never r.nominal
```

`r.wc` is `9.9kohm..=10.1kohm`, so `r_max` is proved. With `+/- 5%` the bound is 10.5kohm and `r_max` is refuted, with the computed bound beside the limit. In plain words: `r.wc` is the interval every real part lies in; `r.stat(3sigma)` is the narrower interval most parts lie in, available only when the spread is declared with `~`, and a claim over it is graded, never proved (the table below).

The same example as a ladder, one clause at a time, each rung checkable by hand: (1) `const r = 10kohm;` is a plain constant, an exact quantity with no tolerance, so it carries no hard bound (only a source does: a value written directly with `+/-` or `.tol(..)`, not computed from other values; this tolerance sense of "source" is not the provenance `source ".."` clause of 3.6, and the full rule is below) and there is nothing to prove; a top-level `const` is compile-time, that is, fixed when the program is built, before it runs (3.3, Binding). (2) `const r = 10kohm +/- 1%;` adds the tolerance; now `r.wc` is `9.9kohm..=10.1kohm`. (3) `require r_max: r.wc.hi <= 10.2kohm;` adds the claim on the upper bound, and it holds; `<=` also holds when the computed bound equals the limit exactly; `require r_max: r <= 10.2kohm;` means the same (Comparing a band, below). (4) Change `1%` to `5%`: the bound is 10.5kohm and `r_max` is refuted, with the computed bound beside the limit. The three lines are a complete quartzite source file (`.qz`) of a workspace; `lithos check` (or `qz check`) reads it and prints one claim row (decisions Q446, Q92).

Every source quantity written with `+/-` or `.tol(..)` carries a **hard bound** (always) and a **distribution** (only if `~` is written). Every quantity computed from sources is a `Band<Q>`, the kernel's affine form over the sources (a nominal plus one signed term per source, so a source shared by two quantities cancels instead of counting twice; regolith `uncertain`, [lithos 4](../04_regolith/README.md)), and exposes both bounds:

| Accessor | Type | Meaning |
|---|---|---|
| `y.wc` | `Q..=Q` interval (`Q`: a quantity in `y`'s unit) | worst case: in plain words, the interval lithos proves `y` lies in, with a source shared by two terms counted once; formally, the affine hull of the bounds, shared sources cancel, nonlinear steps fall back to an interval hull marked conservative; this is the only bound that can prove a claim |
| `y.stat(3sigma)` | `Stat<Q>` (an interval with its confidence attached) | first-order (a straight-line approximation around the nominal) root-sum-square (rss, the word of `at rss(3sigma)`) of the sensitivities at nominal (a sensitivity: how far `y` moves when one source goes to its bound, the `y.sens` row), scaled to the stated confidence; same unit as `y`; legal only when every contributing source is symmetric (`norm`, `uniform`), else `R25411 ksigma_on_asymmetric` with the fix-it of a quantile, for example `.q(99.9%)` |
| `y.q(p)` | `Q` | the `p` quantile of `y` (`y.q(99.9%)`); inline when the first-order model is normal (every source `norm`) or log-normal (every source `lognorm` and `y` a product of powers); otherwise read from a `feldspar-stats` value carry |
| `y.sens` | `table<source, Q>` | `s_k = (dy/dx_k) * t_k` per source in `y`'s unit, ordered by magnitude; at a kink (`min`, `max`, `abs`, saturation, rounding) the larger one-sided partial is taken and the kink is recorded |
| `y.nominal` | `Q` | the point value with every source at nominal |
| `m conforms y` | verdict | in a `test` only: a measured interval `m` lies inside `y.wc` (`pass`), inside `.wc` but outside `.stat(3sigma)` (`pass(noted)`: a pass; the note is a model-fit flag, not a nonconformance), or outside `.wc` (`fail(model_fault)`); `conforms y at stat(k sigma)` grades against the statistical band and is never a model fault; `conforms y over <case point>` selects the band at one case point and does not quantify ([lithos 11](../11_testing/README.md)) |

Rules:

- **Distributions.** The set is closed: `norm`, `uniform`, `lognorm`, `trunc`. It is pinned with its quantile functions in the regolith numeric profile ([lithos 4](../04_regolith/README.md)); adding a member is a profile bump. The retired word `gauss` is rewritten by `lithos fmt` (`R10318 retired_distribution_word`).
  - `~ norm(k sigma)`: the written bound `d` is `k` standard deviations, truncated at the bound (`sigma = d / k`, no mass outside `x +/- d`, so `.wc` is unchanged by `~`); symmetric.
  - `~ uniform`: uniform over the bound (`sigma = d / sqrt(3)`); symmetric.
  - `~ lognorm(k sigma)`: `ln x` is normal with its median at the nominal and the bound at `k` standard deviations in the log domain; requires `x > 0` over the bound; propagates in the log domain; asymmetric.
  - `~ trunc(norm(k sigma), lo..=hi)`: a normal truncated to an interval that need not be centered; asymmetric.
  - A source without `~` has no distribution; any `.stat`, `.q` or statistical claim over it is `R25409 stat_without_distribution`; the fix is to give the source a distribution (`~ norm(3sigma)` or `~ uniform`) or to prove at the worst case.
- **Independence is declared, not assumed.** Sources are independent unless grouped by `correlated { }`; a `correlated` group does not change `.wc` (4.4); `.stat` treats the group as one fully correlated term. Two sources from one part instance, one lot field of one instance, or one `tolerance` declaration are the same source by construction and need no group.
- **Claims choose a bound, per claim.** `require name: expr;` is `at wc` (default and the only proof). `require name: expr at rss(3sigma);` compares `expr` with the statistical band and is graded `estimated` (posture `statistical(3sigma)`, [lithos 2.4](../02_boundaries/2_4_interface_catalogue.md)) in the obligation ledger, never `proved`. `require name: yield(expr) >= 99.9% at rss(3sigma);` is the yield form over the same first-order model. `require name: y.q(99.9%) <= c at q(99.9%);` states a confidence quantile and is graded `estimated` (posture `statistical(q(99.9%))`); it is inline where `.q` is inline and otherwise names a `feldspar-stats` carry as evidence. The k-sigma forms are legal only over symmetric sources. A bare `at rss` without `(k sigma)` is `R25412 rss_confidence_missing` with the fix-it `at rss(3sigma)`. There is no `at` on a `budget` entry, a profile limit or a `hyst`/`settle` derivation: those are bounds.
- **Comparing a band.** In a claim position (a `require`, a fluorite `rule`, a hematite check `require`, an `expect`), a comparison whose operand is a `Band` or an interval holds when it holds at every point of the operand's interval: under `at wc` the interval is `.wc`, under `at rss(k sigma)` it is `.stat(k sigma)`. So `x <= c` holds iff `x.wc.hi <= c`, `x >= c` iff `x.wc.lo >= c`, and `x within a..=b` iff `a..=b` contains `x.wc`; `==` and `!=` with an interval operand are `R25403 interval_as_number`. Outside a claim position (a condition, an `if`, a `match` guard, an `assert`, a `let` that stores a number) a `Band` or interval used as a number is `R25403 interval_as_number`, with the fix-it `.wc.lo` or `.wc.hi`; a product's runtime comparison of measured values keeps its own rule (quartzite 10.1, `x.cmp(band)`) (decision Q204).
- **Refusals.** `at rss` is refused when the expression crosses a kink (a point where the slope jumps: `min`, `max`, `abs`, saturation or rounding) and the kink is not waived (`R25408 rss_kink`; waive with `assumed(rss_kink, because: "..", expires: "..")`); with `R25407 rss_on_hard_limit` when the claim is a hard-limit safety claim (an `abs_max`, a rail or pin rating, a clearance, a yield-strength margin, anything a schema marks `hard_limit`); and with `R25407 rss_on_hard_limit` when a `Stat` is used where a bound is required (a condition, `assert`, `match` guard, `.cmp(..)`, `+/-` whose value a proof reads, a `const`). A source with no distribution is `R25409 stat_without_distribution` (above). The message prints the worst-case value beside the statistical one.
- **No mixing.** `.wc` and `.stat` never combine in one expression: `a.wc + b.stat(3sigma)` is `R25410 stat_mixed_with_wc`. A `Band` flows through arithmetic as a `Band`; the bound is chosen at the claim or the accessor, never earlier.
- **No nominal in a proof.** `.nominal` is a report value. A bare `.nominal` in a `require`, a `const` a claim reads, a `+/-` a proof reads, a condition, a `match` guard or an `assert` is `R25413 nominal_in_proof`, with the fix-it `.wc.hi` or `.wc.lo` (a proof) or `at rss(k sigma)` (a graded claim) (decision Q78). It is legal in a print, a view, a test-local `let`, a galena `params` value (galena 6.4), and inside an expression whose result is a `Band` (`(g / g.nominal - 1)`), where the sources still flow.
- **No program-wide switch.** There is no `policy { posture: statistical }` and no `runtime { posture: .. }`; the words `at wc`, `at rss(..)` and `at q(..)` on the claim are the only vocabulary.
- **Report.** Every claim row prints the worst-case band, the statistical band with its confidence, the top sensitivities, and the posture and resolution of [lithos 2.4](../02_boundaries/2_4_interface_catalogue.md). `measured` evidence is compared against both: a measurement outside `.stat` but inside `.wc` is `pass(noted)`, not failed.
- **Producer statistics.** Fitting a distribution to measurements, Monte Carlo, Sobol indices and FORM run in the `feldspar-stats` producer ([lithos 10](../10_tools/README.md)); each result is a `value` carry, lockable with `lithos lock`, and grade `estimated` (posture `statistical(..)`), never `proved`.
- **Carry records** store sources as `affine` records with bound and distribution; `.wc` enclosures as `enclosure lo..=hi`; `Stat` values are never stored as `chosen` or `enclosure`.

```quartzite
const r1 = 30kohm +/- 1% ~ norm(3sigma);
const r2 = 10kohm +/- 1% ~ norm(3sigma);
correlated { r1, r2 }                                  // same lot, same drift: their statistical spread cancels in the ratio (`.stat`); `.wc` is unchanged (4.4)
const ratio = r2 / (r1 + r2);                          // Band<1>: .wc, .stat(k), .sens, .nominal
require div_wc: ratio.wc.width <= 0.6%;                // at wc (default): proved or refuted; absolute width 0.006 of a ratio near 0.25, not 0.6 percent of it
require div_rss: (ratio / ratio.nominal - 1).stat(3sigma) <= 0.3% at rss(3sigma);   // relative spread; grade estimated, posture statistical(3sigma)
require div_hi: ratio.q(99.9%) <= 0.2525 at q(99.9%);  // inline: every source is norm
```

Up: [3. One syntax](README.md) | Prev: [3.3 Shared declaration grammar](3_3_declaration_grammar.md) | Next: [3.5 The type spine](3_5_type_spine.md)
