Up: [4. regolith](README.md) | Prev: [4.3 Units, dimensions and the kind lattice](4_3_units_dimensions_and_kinds.md) | Next: [4.5 The type spine](4_5_type_spine.md)

# 4.4 The affine engine and the two bounds

Status: current

The `uncertain` module (crate `regolith-uncertain`, interface contract IC-BAND, 4.10) is the engine behind every `+/-`, every `.tol(..)`, every `+/- auto`, every float error bound, every cycle-count range and every measurement uncertainty. They are one mechanism. Every product calls it; no product implements its own affine arithmetic.

## Representation

In plain words: a value with a tolerance is stored as its nominal plus one term per named source of error, so the same source read twice can cancel. A `Band<Q>` is `x0 + sum_k a_k * e_k + r * e_fresh` in the unit of `Q`, plus a kink list (a kink is a point inside a source's range where `min`, `max`, `abs`, saturation or rounding changes branch, so the band is not affine there; table below). `x0` and every `a_k` are exact. Each `e_k` is a named source variable. An enclosure interval (a measured reading, an `enclosure` record) is a band with one fresh source; an authored interval `lo..=hi` is a band with one box source that has an identity (decision N14-L288).

| Source form | Domain | Produced by | Class |
|---|---|---|---|
| box | `e_k` in `-1..=1` | `x +/- d`, `x.tol(-a, +b)` (asymmetric bounds shift `x0` and scale `a_k`), `+/- H7`, the band of an `unmodelled` term; a plain interval `lo..=hi` written in a source file or a facet row (an authored interval: `x0 = (lo + hi) / 2`, `a_k = (hi - lo) / 2`, with the identity of its declaring site like any box source, so two reads of one authored interval are one source and cancel) | design |
| disc | `(u, v)` with `u^2 + v^2 <= 1` | positional tolerance, a radial runout | design |
| fresh | one new variable, no identity | a nonlinear remainder, a kink hull, a float rounding step, a dyadic outward rounding (4.2), a coefficient rounding (4.7), an `enclosure` record read from a carry, a measured reading interval | enclosure |

The class says what a point of the domain is. Every point of a **design** source's domain is a case the claim must hold at, so one such point that violates refutes the claim. An **enclosure** source bounds one unknown value or over-approximates a set; its points are not known to occur, so they contribute to `.wc` and never to a witness.

A source has an identity, a bound `t_k`, and optionally a distribution. The identity is the pair (instance path of the object that carries the value, declaring site): one part instance, one lot field of one instance, or one `tolerance` declaration is one source wherever it is read; two instances of one facet are two sources. That is how a shared reference voltage cancels in a ratiometric reading without a correlation statement. An `unmodelled` term of the obligation spine (4.6, CANON K9, K34) is a source of the same kind, so the sensitivity pass gives the partial `d_k` of a claim's slack with respect to it, and for an affine slack `2 * abs(a_k)` is the swing that `hil_debt` sums (CANON K35).

## Propagation

| Operation | wc (affine) | Sensitivity pass |
|---|---|---|
| `+`, `-`, scale by exact | coefficients add exactly; shared sources cancel | derivative slots add |
| `*`, `/`, `sqrt`, `exp`, smooth functions | the profile's affine form for the operation (4.7, Affine forms): first-order terms plus a remainder in a fresh variable, marked conservative; a function with no profile form is not inline | dual-number pass at nominal (one evaluation that carries each value's rate of change beside it), one derivative slot per source |
| any partial operation (`/`, `sqrt`, `log`) whose operand band leaves the operation's domain | `R25414 operand_outside_domain` (never a finite enclosure) | the same refusal |
| `min`, `max`, `abs`, saturation, rounding (kinks) | if the kink lies inside the operand's range: interval hull of every branch the operand's range reaches, as a fresh variable, marked conservative; otherwise the active branch exactly | the larger one-sided partial; the kink is recorded with its site and the sources that reach it |
| `correlated { a, b }` | no effect: `a` and `b` stay independent in `.wc` (lot correlation is a statistical statement); a worst-case cancellation needs one physical source (a matched-network facet with a `ratio_tol` field, or one part read twice) | one fully correlated term: the group's partials add before squaring |
| conversion to a representation | the rounding word's error enters as a fresh source | none (no distribution) |

Containment is the engine's one correctness property and a kernel test: for every expression of the engine's conformance corpus, every vertex of its box sources (a disc source taken at the four rim points `(+-1, 0)`, `(0, +-1)`), and every point of a pinned 4096-point Philox sample of the interior (seed in the case file), the expression's value at that point is enclosed by `band.wc()`: the engine re-evaluates the expression at the exact point (`V(p)` of the comparison below, every design source fixed), and `V(p)` must lie inside `band.wc()`; where the expression is exact at the point this is the exact value, otherwise its profile enclosure. A sample point draws one `e = 2 * u - 1` per box source from the case's stream (4.9, in `SourceId` order), and per disc source three draws `u1, u2, u3`: `t = 2 * u1 - 1`, `rho = u2`, `(u, v) = rho * ((1 - t^2) / (1 + t^2), 2 * t / (1 + t^2))`, with `u` negated when `u3 < 1/2` (a rational point strictly inside the disc; decision N14-L289).

## Accessors

| Accessor | Computation |
|---|---|
| `.nominal` | `x0` evaluated with every source at nominal, the asymmetric shift included: the exact midpoint of the stated limits for a source written as limits (`.tol(lo, hi)`, an ISO class, an interval); `10mm +/- H7` is 10.0075mm, `10mm +/- h7` is 9.9925mm and `8mm.tol(-0.1mm, +0.0mm)` is 7.95mm; for a symmetric `+/-` (a percent tolerance such as `10mm +/- 5%` included) it is the written size; a point `Band` (an exact quantity constant) is its own nominal; a plain constant has no tolerance source, and its `.nominal` is `R25420 nominal_on_exact_value`. The written size is not an accessor; hematite binds datums at it ([N14-L750](../../DECISIONS.md#n14-l750)). A report prints `nominal 10.0075mm (written 10mm, H7 +0.000mm..=+0.015mm)` |
| `.wc` | `x0 +/- (sum_k \|a_k\| + sum_disc sqrt(a_u^2 + a_v^2) + \|r\|)` as `lo..=hi`; marked conservative when any remainder or kink hull was taken; the disc square root is the `hi` of the profile's `sqrt` enclosure (4.7) |
| `.sens` | `s_k = (dy/dx_k) * t_k` for every source, ordered by `\|s_k\|`, kinks listed |
| `.stat(k sigma)` (k standard deviations) | a `Stat`: the interval `x0 +/- h` with the half-width `h = k * sqrt(sum_g (sum_{j in g} (dy/dx_j) * sigma_j)^2)` over correlated groups `g` (singletons for independent sources; a disc source counts its `u` and `v` partials as two members of its group), summed by interval addition with the enclosure of the bound-only terms (below), every end rounded outward; this interval is what `at rss(k sigma)` compares, so `x.stat(3sigma).within(l..=h) at rss(3sigma)` is the claim form (decision N14-L290). `sigma_j = t_j / k_j` for `norm(k_j sigma)` and `lognorm(k_j sigma)`, `t_j / sqrt(3)` for `uniform` (the `sqrt(3)` enclosure of 4.7, so `h` is an enclosure), and the `sigma_j` of the inner distribution for `trunc` (first order: the truncation is ignored, which over-states `sigma`); admitted only when every source is symmetric (`R25411 ksigma_on_asymmetric`, fix-it a quantile, for example `.q(99.87%)`) |
| `.q(p)` | the `p` quantile of the value; inline only where the profile holds the quantile (profile v1: every source `uniform`, 4.7); for `norm` and `lognorm` sources it reads a `feldspar-stats` value carry and with none it is refused. The quantile is of the first-order model with truncation ignored, clamped to `.wc` |

The fresh remainder of a nonlinear step has no distribution. `.stat` is the first-order model by definition and excludes it, and the report prints the remainder magnitude beside the statistical band as `linearization_error`. A bare `.nominal` in a proof position is `R25413 nominal_in_proof` (decision Q78: refused, not graded), and the refusal follows data flow, not enumeration: a value derived from `.nominal` through a `let`, a `const`, a `fn` argument or result or arithmetic carries a nominal mark, and a mark reaching a claim, `require`, `assert`, `match` guard or run-time condition is `R25413 nominal_in_proof` (decision N14-L765). `.nominal` of a value with no tolerance sources (a typed fixed of any kind, a `pct`, an integer) is `R25420 nominal_on_exact_value`; an exact quantity constant is a point `Band` and its nominal is itself.

**Distributions.** The distribution set is closed and is a numeric profile member (4.7); adding a distribution is a profile bump.

| Spelling | Meaning | Symmetric |
|---|---|---|
| `~ norm(k sigma)` | gaussian with `sigma = t / k`, truncated at the written bound | yes |
| `~ lognorm(k sigma)` | lognormal in the log of the value, truncated at the written bound | no |
| `~ uniform` | uniform over the written bound | yes |
| `~ trunc(norm(..), lo..=hi)` | a distribution truncated to a narrower interval inside the bound | when the interval is centered |

Every distribution is truncated at the written bound, so declaring one never changes `.wc`. `gauss(..)` is a retired spelling (`R10318 retired_distribution_word`, fix-it `norm(..)`). Fitting a distribution to data, Monte Carlo (many runs with random inputs), Sobol indices (the share of the output spread each input causes) and FORM (the first-order reliability method, a fast estimate of the chance of failure) are `feldspar-stats` producers: each emits a value carry, lockable with `lithos lock`, and its result is graded, never proved. Parameter fits for `lithos identify` ship in v0; Monte Carlo, Sobol and FORM ship in v0.5.

## The two bounds

The two bounds are a `Band`'s worst-case interval `.wc` and its statistical band `.stat` (`.q` is the quantile form of the second). Which bound a claim compares sets the claim's posture on the evidence lattice ([2.4.3](../02_boundaries/2_4_interface_catalogue.md)); a bound is not a posture.

| | `at wc` (default) | `at rss(k sigma)` | `at q(p)` |
|---|---|---|---|
| Compares | `.wc` interval against the limit | `.stat(k sigma)` band, shifted by the bound-only terms, against the limit | `.q(p)` against the limit |
| Outcome and grade | `proved`, `refuted(witness)`, or `unproved` with the straddling interval, by the comparison table below (4.2) | grade `estimated` (posture `statistical(k sigma)`), never `proved` | grade `estimated` (posture `statistical(q(p))`), never `proved` |
| Requires | nothing beyond bounds | a distribution on every tolerance source (`R25409 stat_without_distribution`); every source symmetric (`R25411 ksigma_on_asymmetric`) | a distribution on every source (`R25409 stat_without_distribution`) |
| Refused when | never | a kink is not waived with `assumed(rss_kink, because:, expires:)` (`R25408 rss_kink`); the claim is `hard_limit` or a `Stat` reaches a bound position (`R25407 rss_on_hard_limit`); `k sigma` is missing (`R25412 rss_confidence_missing`) | the claim is `hard_limit` (`R25407 rss_on_hard_limit`); the sources mix distribution families and no `feldspar-stats` carry is used (`R25409 stat_without_distribution`) |
| Witness | the one witness point of the comparison table below, with the value `V` the expression takes there; a row no witness point refutes is `unproved`, never `refuted` | the top sensitivities and the worst-case value printed beside | the top sensitivities and the worst-case value printed beside |

**Comparison at `at wc`.** `x` is the claim's band, `lo..=hi` its `.wc`, `c` an exact limit, `a_k` the coefficients of `x`'s affine form. The *upper witness point* `p+` sets each design box source (an authored interval included) to `e_k = sign(a_k)` (`0` when `a_k = 0`) and each design disc source to `(u, v) = (a_u, a_v) / (abs(a_u) + abs(a_v))` (`(0, 0)` when both are zero; an exact point of the disc, on its rim when one coefficient is zero); the *lower witness point* `p-` negates every coordinate. `V(p)` is the `.wc` of the claim expression re-evaluated by the engine with every design source replaced by its exact value at `p`; enclosure sources keep their full range, so `V(p)` is one exact number when the expression has none and is exact at `p`. No other point is searched.

| Form | `proved` when | Witness point | `refuted` when | Witness value |
|---|---|---|---|---|
| `x <= c` | `hi <= c` | `p+` | `V(p+).lo > c` | `V(p+).lo` |
| `x < c` | `hi < c` | `p+` | `V(p+).lo >= c` | `V(p+).lo` |
| `x >= c` | `lo >= c` | `p-` | `V(p-).hi < c` | `V(p-).hi` |
| `x > c` | `lo > c` | `p-` | `V(p-).hi <= c` | `V(p-).hi` |
| `x.within(l..=h)` | `x >= l` and `x <= h` both proved | `p+` against `h` first, then `p-` against `l` | either side is refuted | that of the first refuted side |

Any other case is `unproved` with `lo..=hi` printed. `refuted` is sound because `p` is a point of the design box and the true value there lies in `V(p)`; `unproved` is reachable only through an enclosure source, a conservative step or a disc source whose two coefficients are both non-zero. The outcome is the `Proof@1.outcome` of the row (CANON K8); the printed witness names each design source and its value at `p`.

**Band against band** (S1-5). `a OP b` with both sides bands is the comparison of the band `a - b` against exact `0` by the table above, shared sources cancelling; `a.within(l..=h)` with band ends is `a - l >= 0` and `h - a >= 0`.

**Bound-only terms.** A noise symbol is a tolerance source when it is a toleranced dimension written `~ dist`. A material-row interval (`alpha`) and an operating-point set (`over boundary.temp_op`) are bounds, not distributions: they are not tolerance sources, never raise `R25409 stat_without_distribution`, and enter `at rss` as an interval shift. The `at rss` band is `x0 +/- .stat(k sigma)` summed (interval addition) with the enclosure of the bound-only terms, so a shift `lo_s..=hi_s` gives `x0 + lo_s - stat .. x0 + hi_s + stat`; `.wc` already contains them. `R25409 stat_without_distribution` applies to tolerance sources only ([hematite 4.3](../../hematite/HEMATITE_SPEC.md) works one case).

A statistical grade enters the one admit rule of [4.6](4_6_obligation_spine.md) as `estimated`: the row is admitted when its minimum (its `at` clause, or `[policy] min_grade` for an inline claim) is at or below `estimated` and the claim reads no `hard_limit` field (`R25407 rss_on_hard_limit`). There is no second gate (decision N14-L320).

- **Hard limits.** A schema marks a field `hard_limit`. The flagged fields of v0 are a closed list: in a cuprite part facet, every `abs_max` row of `ratings` (pin and part-level; cuprite 7.3); in a hematite `Material@1` record, the strength fields `yield_strength`, `ultimate_strength`, `bearing_yield`, `bearing_ultimate`, `shear_yield` and `shear_ultimate` (hematite 12.1); fluorite, galena and quartzite flag none in v0 (fluorite CUT-FL-5). A claim whose expression reads one is a hard-limit row (2.4.3): the kernel refuses `at rss` on it, and the release refuses a simulated, attested or unproved closing of it. `hard_limit` is a schema flag on a facet or record field, never a carry (CANON K10 reads it for `unsafe_to_excite`).
- **No mixing.** `a.wc + b.stat(3sigma)` is `R25410 stat_mixed_with_wc`. The bound is chosen at the accessor or the claim and nowhere else. There is no program-wide switch.
- **Yield form.** `yield(expr) >= p at rss(k sigma)` evaluates the first-order gaussian model and grades `estimated` (posture `statistical(k sigma)`); `at q(p)` is the form for an asymmetric source. The printed tail rounds toward the refuting side.
- **Storage.** Carries store sources as `affine` records (identity, bound, distribution) and enclosures as `enclosure lo..=hi`. A `Stat` is a report value and is never stored.

```cuprite
part u1: ldo { vout: 3.3V +/- 1.5% ~ norm(3sigma) source "datasheet table 7.5", }
const r_top = 100kohm +/- 1% ~ norm(3sigma);
const r_bot = 47kohm +/- 1% ~ norm(3sigma);
correlated { r_top, r_bot }                           // one reel, one lot
const v_adc = u1.vout * r_bot / (r_top + r_bot);      // Band<V>
require adc_range: v_adc.wc.within(0V..=1.2V);        // proved or refuted
require adc_typ: v_adc.stat(3sigma).within(1.0V..=1.1V) at rss(3sigma);   // statistical(3sigma)
require clamp: max(v_adc, 0V) <= u2.ain_abs_max;      // hard_limit: wc only
```

Expected diagnostics: none (the three claims resolve; `adc_typ` grades `estimated`). Writing `at rss(3sigma)` on `clamp` would be `R25407 rss_on_hard_limit` (`ain_abs_max` is a `hard_limit` field); dropping `~ norm(3sigma)` from `r_bot` would make `adc_typ` `R25409 stat_without_distribution`.

## Narrowing (CANON K5 E1)

A fit narrows an `estimated` or `model_derived` band inside the old band widened by instrument resolution and the serial hull (CANON K5 E1); it never widens one, never moves one outside that enclosure, and never narrows a `measured` interval or a `valid` box (the one `identify` rule, [lithos 10.1](../10_tools/10_1_lithos_cli.md), Identification) and never rewrites the past. The rule is CANON K5 E1 (monotone narrowing) with K17 (serials): a `#fit=n+1` band for term `k` must lie inside the old band widened by the instrument resolution and the serial hull, pointwise over the fit's `covered_box`; outside `covered_box` a reader sees the pre-fit band; a short fit narrows nothing. The kernel implements it as one predicate, `regolith_uncertain::narrows_ok` (IC-BAND, 4.10), called by `lithos identify` before a `Fit@1` is written and by the ledger join when it reads one. A breach is `R26330 narrow_not_enclosed` and the verdict `fail(model_fault)` lands on the plant envelope, never on a controller claim; a fit outside the plant's `valid` box is `R26326 fit_escapes_envelope`; a fit with `serials < min_serials` is written with `R26331 fit_serials_short` and narrows nothing (CANON K17). A structure change inside a `#fit` chain is `R26329 structure_change_in_fit_chain`: a new structure is a new subject related to the old by `encloses` (4.6, Relations).

**Correction (authored generation).** When a bench result refutes a term's band (`R26330 narrow_not_enclosed`, or `fail(model_fault)` on the plant envelope), the author corrects the row in source and publishes it as the next generation with `corrects`: `l_phase: param on drive_a.l = band(31uH..=34uH) source("bench serials 0001-0003") retire: identify(rl_step) corrects #fit=2 because "datasheet band refuted";` (the CANON K34 term with its `corrects` suffix). The kernel writes `#fit=n+1` with `origin: authored`, `corrects: n` and the hashes of the refuting `bench_result` entries in `computed_from`; a correction with no refuting entry on the ledger is `R26346 correction_without_refutation`. E1 is not applied to a correcting generation. Every read site re-pins (`R26332 fit_unpinned`), every claim that read generation n is re-proved, and the corrected term is a leaf of class `authored` until a later `identify` generation with `serials >= min_serials` narrows it.

**Fits and hardware.** A `Fit@1` records the `H_phys` (cuprite 7.12) of the board its captures were taken on. At a read site whose board has another `H_phys` the fit is `stale(hardware)` (`R26005 carry_stale`) and readers see the authored band; `lithos rebind <fit> --because ".."` (lithos 10.1) keeps it by hand (origin `rebound`, leaf class `authored`).
