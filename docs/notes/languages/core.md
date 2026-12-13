# The shared core and the lithos toolchain: a plain account

Status: current <!-- frob:waive DOC007 -- ticket scope is this one file; link it from a languages index -->

For the owner. What every lithos language shares (the regolith kernel and the shared syntax) and
what the `lithos` toolchain does, written from the normative spec (docs/spec, edition 0.1), then a
list of what is undefined, contradictory or hard to use. Spec section numbers are cited as
`lithos 4.4` (docs/spec/lithos/04_regolith/4_4_*.md) and so on. Nothing here is normative; where
this note and the spec differ, the spec wins. Up: [agent brief](../agent_brief.md),
[open questions](../open_questions.md).

## 1. The family in one paragraph

Five languages, one per discipline: quartzite (`.qz`, firmware), galena (`.gln`, FPGA), cuprite
(`.cup`, boards), hematite (`.hem`, mechanics), fluorite (`.flu`, fluids and thermal). Each has
its own compiler binary (`qz`, `gln`, `cup`, `hem`, `flu`). All of them link one kernel library,
regolith, which owns meaning: numbers, units, uncertainty, the type checks, claims and grades,
the carry file format, hashes and the diagnostic registry (lithos 4.1). regolith has no `main`,
ships no data, runs no solver. The `lithos` CLI is the one program that sees every product at once:
it runs each compiler, writes every file, and joins every claim into one ledger (lithos 10.1).

## 2. Numbers (lithos 4.2)

- Every literal is exact: `3.3V`, `0.1`, `1e-9` are rationals, never binary floats. Exact values
  are `p/q * pi^k`, so `deg`, `rad`, `rev`, `Hz` and `rad/s` convert with no rounding.
- When an exact answer is impossible (`sin(15deg)`, `1rad + 1deg`) the value becomes a tight
  interval of two dyadic numbers, computed the same on every machine. No `libm`, no floats.
- Producers (external solvers) may use floats, but must write interval ends as exact decimals.
- Firmware `f32`/`f64` are representations; each rounding step enters the uncertainty engine.

## 3. Units, dimensions and kinds (the "subtypes") (lithos 4.3, 3.4, 3.5)

- One unit table for the whole family (`registry/units.tsv`, `regolith-units`). Unknown symbol:
  `R25313 unit_unknown`. Prefixes are case sensitive (`mohm` vs `Mohm`); no `c`, `d`, `da`, `h`.
- Dimension is a vector of rational exponents over SI bases plus angle (`rad` is a real base,
  owner decision N14-L318) plus count bases (`Sa`, `count`, `bit`, ..). So `Hz` and `rad/s`
  differ, and `torque` is energy per radian.
- There is no subtyping in the type-theory sense. The nearest thing is the **kind**: two
  quantities with the same dimension that must not mix. Families: torque vs energy; temperature
  absolute vs delta (`degC` vs `ddegC`); pressure absolute vs delta vs gauge (`Pa`/`dPa`/`Pag`);
  frequency vs angular rate; rms vs peak; voltage kinds `Vdc Vrms Vpk Vln Vll`; ratio vs `dB`.
  Mixing is refused (`R25301 kind_mismatch` and its siblings, `R25302 gauge_absolute_mixed` to `R25314 angle_exponent_mismatch`); conversion is
  always a named call with its method (`.to(Vln, .balanced(3))`, `.tangential(r)`).
- Allowed cross-kind arithmetic is a short fixed list: absolute - absolute = delta,
  absolute + delta = absolute. Absolute temperature multiplies only in `K`.
- Every value has a type on one spine: representation x dimension x kind x domain (time, s,
  z with sample period, frequency) x frame (coordinate frame) x band (tolerance), plus matrix
  shape. No level converts implicitly. A bare `3.3` where a quantity is expected is
  `R25201 dimensionless_literal`.
- Type spelling: unit head then representation, `mV<u16>`, `[rad/s]<f32>`; kind words also
  appear as `V<f32, rms>` or `torque<N*m>`.

## 4. Uncertainty (lithos 4.4, 3.4)

- `x +/- d`, `x.tol(-a, +b)`, an interval `lo..=hi`, or an ISO class `+/- H7` makes a **source**:
  a named error variable. Anything computed from sources is a `Band<Q>`: nominal plus one term per
  source, so a source read twice cancels (a shared reference voltage cancels in a ratio).
- Two bounds, chosen per claim, never program-wide: `.wc` (worst case, the only bound that can
  prove) and `.stat(k sigma)` (first-order root-sum-square, needs `~ norm(..)`, `~ uniform`,
  `~ lognorm(..)` or `~ trunc(..)` on every source; graded `estimated`, never `proved`).
  `.q(p)` is a quantile; `.sens` lists which source matters most; `.nominal` is report-only and
  refused in a proof (`R25413 nominal_in_proof`).
- `correlated { a, b }` changes only `.stat`, never `.wc`; worst-case cancellation needs one
  physical source.
- Nonlinear steps (`*`, `/`, `sqrt`, `min`, `max`, saturation) add a conservative remainder.
  A claim over `.wc` ends `proved`, `refuted(witness)` (the witness is a corner of the tolerance
  box), or `unproved` with the straddling interval printed.
- `hard_limit` fields (cuprite `abs_max` ratings, hematite strengths) are checked at worst case
  only; `at rss` there is `R25407 rss_on_hard_limit`.
- Fits from bench data may only narrow a band, never widen or move it (`R26330 narrow_not_enclosed`).

## 5. Claims, proofs and the ledger (lithos 4.6, 3.6)

- A claim is `require name: expr [over cases] [at wc | at rss(k sigma) | at q(p)] [at <grade>]
  [evidence e] [proved_by product:unit];`. `over` quantifies over a case set (power modes,
  temperatures, states).
- Every row ends in one **outcome** (`proved`, `refuted(witness)`, `unproved: <reason>`) and one
  **grade** on an eight-step chain: `unspecified < sketch < allocated < contract < assumed <
  estimated < measured < proved`. Release refuses the first three outright.
- Admit rule (one rule): at release a row passes when its outcome is `proved` and its grade is at
  or above its minimum (its own `at <grade>`, else `[policy] min_grade`, default `assumed`).
- Cross-product promises: one product writes `proved_by other:unit`, the other writes
  `require .. proves ..` (or a keyworded row such as `temp_assumed`). The proof is a `Proof@1`
  carry made only by `lithos check`; hand-written proofs are refused (`R26204 proof_hand_written`).
- Waivers: `assume(slug, because:, expires:)`, `expr assumed(..)`, `#[allow(..)]`. All dated,
  all counted against `policy { waivers: 0 }` (zero by default), slug = the diagnostic slug.
  `assumed(placeholder, ..)` marks a guess; its readers grade `sketch`.
- Relations (`refines`, `encloses`, `within(eps)`) say one unit stands for another up to named
  `unmodelled` error terms, each with a band, a source and a `retire:` level.

## 6. Carries: what crosses between products (lithos 4.8, 3.6)

A carry is one `.lart` text file: a header, sorted `key: value` sections, exact numbers. Roles:
`value` (a datum), `intent` (a promise someone must prove), `proof`. Imported with
`use cuprite:board@rev.name as x;`, exported with `carry name: Type role value = expr;`.
Four hashes: `hash` (identity), `request_hash` (freshness: inputs changed means stale),
`self_hash` (integrity: hand edits are caught), `body_hash`/`term_hash`/`expr_hash` (semantic).
Value carries must form a DAG; feedback is cut only by an authored intent.

## 7. Diagnostics (lithos 4.11, 13.11, CODES.md)

Code = product letter + stage digit + four digits, always printed with its slug:
`R25303 absolute_in_delta_position`. Letters: `R` kernel, `Q G C H F` products, `T` testing,
`M` CLI and packages, `P` producers, `A` reserved. Levels are `off | report | error`, never
"warning"; lowering a level is itself a counted waiver. Each code has a template, a fix-it and a
conformance case. Text and one-JSON-object-per-line output (`--format json`).

## 8. Project files (lithos 10.1 Formatting and file extensions, 10.2)

```text
<workspace>/
  lithos.toml         manifest: edition, [workspace] members, [toolchain], [dependencies],
                      [<product>] version, [sim], [policy], [adapters.<id>]
  lithos.lock         pins: [locked] carries, [packages], [engines], [store], [refdes], [computed]
  <member>/lithos.toml   [package] name, version, products, files
  <member>/**.qz .gln .cup .hem .flu   sources; .qzf .cupp .hemp part facets; .qzp facts; .scn sims
  <member>/**.view    derived gutter sidecars (never edit)
  derived/<product>/..   committed carries (producer output, locked, measured, authored, tests)
  derived/ledger/     release records (gitignored, travel in CI archive)
  .lithos/            run cache (.lithos/run/), blob store (.lithos/store/); gitignored
```

## 9. The toolchain

**Commands, toolchain 0.1** (lithos 10.1 verb index): `init` (git attrs, ignore lines, smallest
manifest, `--member`), `check` (the workspace join; `--release`, `--readonly`, `--as-of`,
`--ladder`), `derive` (run producers; `--stale`, `--relock`), `lock`/`unlock`, `update`
(re-pin a package or engine; never fetches), `sync`, `fmt`, `show`, `explain`, `why`, `view`,
`diff`, `key new`, `seal`, `adopt`, `rebind`, `test --level sim`, `identify`. Toolchain 0.2 adds
the evidence verbs (`test` at all levels, `cosim`, `coverage`, `bench ..`, `impact`,
`adapter pin`, `view inspect`, `gc`, `reproduce`); 0.3 adds `vary`, `diff --with`, `build`.
Compilers keep their own verbs: `qz build`, `qz flash`, `gln build`, `cup export kicad`.

**What `lithos check` does.** Runs every member compiler as a subprocess that returns JSON records,
in rounds until no carry changes (carries zigzag between products), writes results to the run
cache, then: freshness and integrity, cycle check, obligation join, facet consistency, ledger.
Plain `check` passes with open `unproved` rows; `check --release` refuses them. Exit classes:
0 ok, 1 design refusal, 2 retryable infrastructure, 3 tool defect, 4 readonly would write,
5 integrity.

**Locks** (lithos 10.1 Lock and lifecycle, 4.8). `lithos.lock` is line-oriented, sorted, written
only by the CLI under an advisory lock. `[locked]` pins a derived carry at its hash so dependents
go stale when it changes; `[packages]` and `[engines]` pin hashes; `[computed]` is an advisory
index refreshed by `sync`. A git merge driver is installed by `init`.

**Toolchain pin** (lithos 10.2 Toolchain). `[toolchain] lithos = "0.1.0"` plus a per-platform
hash of the whole install tree; any other binary is `M00113 toolchain_mismatch` (class 5).
Install = extract an archive and put `bin/` on `PATH`. Gated hosts: x86_64-linux, aarch64-macos.

**Packages** (lithos 10.2). A package is a directory with a `lithos.toml` `[package]` table.
v0 resolves a dependency to a directory: a std package inside the install, or a `path`.
No registry, no download, no version ranges; the lock pins a hash of every file. Data (materials,
media, tables, fasteners, part libraries) lives in packages; every row carries `source`, `origin`
and `expires:`.

**Keys** (lithos 10.2 Keys). ed25519 operator and lab keys in the manifest; private halves
outside the workspace (`M00112 key_in_workspace`). Only measured carries and custody records
are signed; no revocation list in v0.

## 10. Releases 0.0.x to 1.0 (lithos 14.6, 1.4)

| Toolchain | What ships | Exit criterion |
|---|---|---|
| 0.0.x | internal gate, ships nothing: syntax, units, obligation spine, carry and hash, the join, one product's stages 0-2 | R corpus and hash, carry, numeric vectors pass on every gated host |
| 0.1 | regolith core, lithos core verbs, `cup` v0, `qz` v0, `lithos-sim` host backend, `feldspar-stats`, `feldspar-net` | the BLDC slice prints its eight outputs on both hosts; CI gates 1-7 |
| 0.2 | `gln`, `hem`, `flu` v0; evidence verbs; Verilator, Renode, `target(..)` backends | slice 2 and the tour release `passed` |
| 0.3 | most-wanted v0.5 items: HIL rig, LSP, `vary`, `build`, importers, root isolation | per item, with cases |
| later | v1 rows, package registry | per row |

Separate version kinds, never conflated: spec edition (`edition = "0.1"`), toolchain semver,
product tier (`[quartzite] version = "0" | "0.5" | "1"`), carry format `lart 1`, lock format
`lithos-lock 1`, numeric profile `regolith-profile 1`, kind schema `Kind@n`, record stream
`"v": 1`. Everything is 0.x. Compatibility promises: carries and locks read one version back;
custody-bearing carries read across all of 0.x; manifest keys only added within an edition.

## 11. Undefined, contradictory, hard to use

Severity: **U** undefined, **C** contradictory, **H** hard to use.

1. **U** There is no 1.0. 14.6.1 says "Everything is 0.x"; no toolchain 1.0 scope, exit
   criterion or compatibility promise exists. Product tier `"1"` is a legal manifest value (10.2),
   but no toolchain release in 14.6.2 carries any product at tier 1, so it can only ever be
   `M00113 toolchain_mismatch`.
2. **U** Edition vs toolchain. Which toolchains accept which editions is not stated. 14.6.6
   says "the corpus of edition n passes on toolchain n+1", mixing two number spaces; 10.2 says a
   toolchain keeps old numeric profiles but says nothing about old editions.
3. **U** Transitive packages. A package's `lithos.toml` holds only `[package]` (10.2), so a
   package cannot declare its own dependencies, yet `dep_waivers` counts "waivers inside a
   dependency package" (4.6). How a part library that needs `std.materials` resolves is unstated.
4. **C** Member manifest. `[package]` requires `name`, `version` and `products` (10.2), but
   `lithos init --member` writes only `name` (10.1, 10.2 Smallest manifest), and
   `M00125 manifest_incomplete` does not list the package keys. Either `init` writes an invalid
   file or the keys are not required.
5. **C** `R20102 kind_ambiguous_type`. regolith 4.3 says `Hz<u32>` is still ambiguous (write
   `[Hz]<u32>`); quartzite s07 7.1 fires it on bare `Hz` with fix-it `Hz<u32>`; lithos 3.4 lists
   `Hz<u32>` as a valid quantity type. A user cannot tell which spelling is legal.
6. **C** Quantiles. 3.4 and 4.4 say `.q(p)` is inline when every source is `norm` (3.4's example
   `div_hi` relies on it); 4.7 says the `norm`/`lognorm` quantiles are not in profile v1, so `.q`
   over them reads a `feldspar-stats` carry until toolchain 0.2.
7. **C** Stat in a bound position. 3.4 and 4.5 still raise `R25407 rss_on_hard_limit` for a
   `Stat` used where a bound is needed; CODES.md and 4.11 split that case out as
   `R25416 stat_in_bound_position` (N14-L316). RENUMBER maps retired `Q25407 stat_result_where_bound_required` and
   `Q25408 stat_compare_in_condition` to `R25407 rss_on_hard_limit`.
8. **C** `const assert`. 4.2 names "a `const assert` equality" as an exact-magnitude position
   for `R25220 pi_powers_inexact`; 3.6 and 3.A say `const assert` does not exist (retired).
9. **C** Where carries live. 4.8 Writer says every file goes under `derived/<product>/`; 3.6 and
   10.1 Publish say product-published carries and proofs live in `.lithos/run/` and that every
   `derived/` path for them in the handoff "means" `.lithos/run/`. The rule is patched by a
   global reinterpretation note, not fixed in place.
10. **C** `[computed]` under release. 4.8 says the `[computed]` section is "checked under
    `--release`"; 10.1 says only the ledger-index line is, and carry-graph and store lines stay
    notes.
11. **C** Severity vocabulary. 13.11 says severity is `off | report | error`; 10.1 (which wins
    by N14-L200) says the JSON `severity` is `error | report | note` and never `off`.
12. **C** `trunc` symmetry. 3.4 calls `~ trunc(norm(..), lo..=hi)` asymmetric (so `.stat`
    refuses it); 4.4 says it is symmetric when centred and gives its `sigma` for `.stat`.
13. **U** The kind lattice is called a partial order (4.3) but no rule ever uses the order: every
    check is "tags equal" or a listed cross-member pair. What "ranking" means, and whether any
    implicit widening exists, is unstated.
14. **U** Missing waiver date outside quartzite. 4.6 maps a waiver with no `expires:` to the
    generic `R10201 syntax_unexpected` in every language but quartzite (which has
    `Q10211 waiver_expires_missing`, `Q10207 waiver_because_missing`), against the "one error mode, one code" rule (K30, 14.6.4).
15. **H** No Windows host. Gated hosts are x86_64-linux and aarch64-macos (1.4); Windows is an
    ungated target only from toolchain 0.3. The owner's own machine (Windows 11 ARM64) can
    never produce a release-platform result.
16. **H** Two policy homes plus a third. `[policy]` in `lithos.toml`, per-product `policy { }`
    in source (overrides per product), and `std.policy.*` packs. Precedence between a member's
    source block and the workspace table for keys such as `min_grade` is one sentence in 10.2.
17. **H** Store configuration is split: `[workspace] stores` and `ledger_store` in the manifest,
    `[store] remote` as the one hand-edited line of the lock.
18. **H** Goldens and result pins are per platform (4.8 platform scope, CANON K20) but a
    `[locked]` line has no platform field; two developers on different gated hosts cannot both
    `test --accept` one golden, and the other host silently leaves the result out.
19. **H** Grade vs outcome vs posture vs view tag. `proved` names four things (GLOSSARY);
    `assumed`, `estimated`, `est`, `temp_assumed`, `placeholder` and `sketch` are all distinct
    (1.7 has a paragraph just to separate them). The summary line counts `graded` rows that pass
    on weaker evidence, and plain `check` exits 0 with open rows.
20. **H** Volume. 10.1 alone is 1025 lines; single paragraphs (Scheduling, `derive` passes,
    Readonly compare) run past 500 words with nested exceptions. The `derive` pass algorithm and
    the readonly leave-out rule for `engine_hash` are hard to verify by reading.
21. **H** `lithos derive --relock` has no `--yes` by design, so a toolchain bump (which stales
    every carry whose producer ships in the install) needs an interactive confirmation per
    changed subject and cannot be done in CI (10.1, 10.2 Version bumps).
22. **H** Kind spelling has three forms: unit head (`mV<u16>`), bracketed compound
    (`[rad/s]<f32>`), kind parameter (`V<f32, rms>`) and kind word head (`torque<N*m>`).
    Which form a kind requires is spread across 3.4, 3.5 and 4.3.

Not verified: the gate scripts (_work/) were not run; conformance cases were not read; CANON rows
were read only where cited above.
