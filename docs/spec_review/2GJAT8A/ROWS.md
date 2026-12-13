# Ticket ~2GJAT8A: regolith r2 audits (vet + newbie) applied to 04_regolith

Status: current

Up: [lithos 4. regolith](../../spec/lithos/04_regolith/README.md)

Sources: the r2 veteran audit (findings F1-F32) and the r2 newbie audit (B1-B6, H1-H14, M1-M7,
L1-L3) of `docs/spec/lithos/04_regolith`. Only that directory was edited. DECISIONS.md and
CODES.md were not edited: the rows below are proposals. The spec cites them as
`decision 2GJAT8A-<n>`; the row appender replaces each with its `N14-L` number.

## Proposed decision rows

| Id | Row text (proposed) | Findings | Where |
|---|---|---|---|
| 2GJAT8A-1 | Elementary exact cases: `sqrt(q*pi^(2j))` with `q` a square is `sqrt(q)*pi^j`; `sin`, `cos` at `r*pi^1` reduce `r` exactly mod 2 and return the Niven points exactly; every other argument is irrational. Argument range: `exp`, `sin`, `cos` inline for `abs(x) <= 2^10`; `exp` past it is `R25414 operand_outside_domain`, `sin`/`cos` past it give `-1..=1` conservative. Exact comparison across pi powers runs on the same ladder. Dyadic mantissa defined for negatives and zero; `0x..*2^n` is vector notation, not CN. | F1, F23, F31, M7 | 4.7 |
| 2GJAT8A-2 | Even powers: the fold, unless its `.wc.lo` is below `min t^n` on `a..=b`, then the exact range form; `n = 0, 1` trivial; `n <= -1` is `1/x^(-n)`. | F10 | 4.7 |
| 2GJAT8A-3 | Coefficient rounding: a coefficient or nominal mixing pi powers becomes the midpoint of its 256-bit outward enclosure, the radius goes to the fresh remainder; nothing else is rounded (rational growth stays exact). | F7 | 4.7 |
| 2GJAT8A-4 | **needs Logan.** `transition_re` is a physical value: move it to a fluorite registry row with a source. The row now sits in the constants table, flagged. | F11 | 4.7 |
| 2GJAT8A-5 | Pinned algorithms: interval linear solve (Gauss-Jordan first non-zero pivot, `R` rounded down, contraction `beta`, initial box `rho`, 16 full Krawczyk steps, `beta >= 1` gives no enclosure); expm (Pade `[13/13]` order of accumulation, remainder bound with `c_k` to `k = 90` and the tail rule, as `regolith-profile` implements it); band-matrix expm by the perturbation bound; v1 quantiles are uniform and `trunc(uniform)` only. | F6, F30, B4 (part), H11 | 4.7, 4.10 IC-PROFILE |
| 2GJAT8A-6 | Closed-loop certificate over bands: interval `A - B K`, Faddeev-LeVerrier in interval arithmetic, Kharitonov (s) or the bilinear map then Kharitonov (z); a leading interval containing 0 is `unknown`. | F19 | 4.9 |
| 2GJAT8A-7 | An authored interval `lo..=hi` is a design box source with the identity of its declaring site (`x0` the midpoint, `a` the half-width); "fresh" is enclosure class only. | F2, B2 | 4.4, 4.10 |
| 2GJAT8A-8 | Containment test: box vertices, disc rim points `(+-1,0)`, `(0,+-1)`, and the Philox sample with a rational disc map; the check is `V(p)` inside `wc()`. | F22 | 4.4 |
| 2GJAT8A-9 | `.stat(k sigma)` is a `Stat` interval `x0 +/- h` summed with the bound-only terms; it is what `at rss` compares; `sigma` per distribution (`lognorm` as `norm`, `uniform` `t/sqrt(3)` enclosed, `trunc` the inner sigma). | F26, H10 | 4.4 |
| 2GJAT8A-10 | A producer writes a binary64 enclosure end as its exact decimal expansion; a point value keeps the shortest round-trip form. | F3 | 4.2, 4.8 |
| 2GJAT8A-11 | Target float error: `ulp(M)/2` at the largest magnitude of the step's `.wc`, floor half the least subnormal; overflow is `R25414 operand_outside_domain`; a libm call is bounded by the `fp_env.libm` record, a missing bound is `T50805 lowering_field_missing`. | F18 | 4.2 |
| 2GJAT8A-12 | `Hz` is exactly `1/s`; `cycles` is not part of it; `[1/s]` and `Hz` are one dimension, kind `frequency`. | F32 | 4.3 |
| 2GJAT8A-13 | `self_hash` preimage: `self_hash: sha256:@@LITHOS_SELF@@` (as vector_02 already has); a signed carry's `---custody` `signature` value becomes `@@LITHOS_SIG@@`. | F28 (token) | 4.8 |
| 2GJAT8A-14 | `BandExpr` is the enum `Leaf, Add, Sub, Mul, Div, Scale, Neg, Apply, Max, Min`; its leaves are bands whose terms carry their class, so `compare` takes no `SourceTable`. | B1, B2 | 4.10 |
| 2GJAT8A-15 | `std.control` `limiter`: the rate state starts at `clamp(0, max)`, so the output never leaves `max`. | F20 | 4.12 |
| 2GJAT8A-16 | `norm`, `lognorm`, `trunc` over them and `ou` variates are v0.5 (their quantiles are not in profile v1); `trunc(uniform)` is v0 and exact. Alternative (needs Logan if preferred): pin a v0 `norm` quantile. | F21 | 4.9 |

CODES meaning change to propose (CODES.md not edited): `R25414 operand_outside_domain` also
covers an `exp` argument past the 4.7 range and a target-float step whose `.wc` passes the
format's largest finite value.

## Findings: status

| Finding | Status | Where |
|---|---|---|
| F1 Niven points | fixed (row 1); vectors added | 4.7, elementary vector |
| F2 authored fresh intervals | fixed (row 7); compare case `r - r <= 0` proved added | 4.4, 4.10, compare vector |
| F3 producer enclosure decimals | fixed (row 10); new `producer_decimal_vector_01.json`; no refuse vector, since a consumer cannot see the direction | 4.2, 4.8 |
| F4 crate DAG | **needs Logan**: 14.2 is outside scope. The crates today: `regolith-uncertain` holds its own (96-bit) elementary enclosures and `regolith-profile` depends on it. Proposal: option (a), move the elementary enclosures and the affine-form constants into `regolith-num::elem` (L0); add the `syntax -> num` edge to 14.2 (the crate already has it). | -- |
| F5 SatFace back-calculation sign | **needs Logan**: proposal, `SatFace` carries `applied: U` and `u_applied` reads it; `clamp` consumes the face by freezing the integrator in the saturating direction | -- |
| F6 profile members not pinned | fixed for expm, interval solve and quantiles (row 5) | 4.7 |
| F7 mixed pi powers in bands | fixed (row 3) | 4.7 |
| F8 disc sources in `Band` | fixed: `Coef::Box | Disc` (the crate's choice) | 4.10 |
| F9 `ElemFn` | fixed: `Atan` removed, `Abs` is a kink, `Pow(i32)` per 4.7 | 4.10, 4.7 |
| F10 even powers | fixed (row 2), vector added | 4.7 |
| F11 constants table | rows moved into the table; `transition_re` move **needs Logan** (row 4) | 4.7 |
| F12 absolute temperature scaling | **needs Logan**: proposal, allow a `temperature_absolute` value in multiplicative position only in K (offset 0); refuse degC there | -- |
| F13 angle-as-dimension, compound kind names | **needs Logan** (also B5, N14-L262 open). The 4.2 comment `100*pi rad/s` against 4.3 `Hz` angle exponent 0 is left as is until the convention is chosen | -- |
| F14 admit rule vs extra gates | **needs Logan**: proposal, fold the 4.4 statistical-grade gate and `admit_attested` into the one admit rule and `admit()` | -- |
| F15 `engine_hash` in scope `any` | **needs Logan**: proposal, move `engine_hash` out of `canonical_body` for scope `any` | -- |
| F16 affine vector | fixed: v2 with inputs and exact outputs for `*`, `1/x`, `sqrt`, `exp`, `ln`, `sin`, `x^2` | vector |
| F17 composite leaf spelling | fixed: `-20degC..=50degC`, rehashed | vector |
| F18 target float | fixed (row 11) | 4.2 |
| F19 closed-loop method | fixed (row 6) | 4.9 |
| F20 limiter | fixed (row 15) | 4.12 |
| F21 v0 RNG variates | fixed (row 16) | 4.9 |
| F22 containment test | fixed (row 8) | 4.4 |
| F23 large arguments | fixed (row 1) | 4.7 |
| F24 disc witness | not taken (optional; the vectors would change) | -- |
| F25 `1/x` exact | fixed | 4.7 |
| F26 `.stat` type | fixed (row 9) | 4.4, 4.10 |
| F27 RNG and hash framing | fixed: `stream_id` raw bytes, Philox KATs added; the CANON K8 list framing is already stated in CANON (outside scope) | 4.9, rng vector |
| F28 signing | token fixed (row 13); the 10.1 conflicts (custody bytes, `appended_at` vs custody `date`) **need Logan** / the 10.1 owner | 4.8 |
| F29 `Lock` `[refdes]` | fixed (the crate has it) | 4.10 |
| F30 expm signature | fixed (row 5): exact input, `expm_band` for bands | 4.10 |
| F31 `Ord` across pi powers | fixed (row 1) | 4.7, 4.10 |
| F32 Hz vs 1/s | fixed (row 12) | 4.3 |
| B1 `BandExpr` | fixed (row 14) | 4.10 |
| B2 design/disc/enclosure split | fixed (rows 7, 14) | 4.4, 4.10 |
| B3 affine vector | fixed (F16) | vector |
| B4 per-member pseudocode | expm, solve, quantiles fixed; DFT, interpolation, bisection, PWL left open | 4.7 |
| B5 compound kind names | open, with F13 (needs Logan) | -- |
| B6 `.lart` example | fixed: link to `carry_text_lf` of vector_02 | 4.8 |
| H1 `to_shortest_decimal` | fixed: `Result`, denominator `2^a 5^b` | 4.10 |
| H2 orphan rows | fixed (F11) | 4.7 |
| H3 `ElemFn`, min/max/saturate | fixed | 4.10 |
| H4 `Affinity` marker | fixed | 4.10 |
| H5 `Vec<LedgerRow>` | fixed | 4.10 |
| H6 kinds registry path | fixed in 4.8 and 4.10 to `crates/regolith-carry/data/kinds.toml` (the crate's) | 4.8, 4.10 |
| H7 unit fragment path | fixed: `crates/regolith-units/data/fragments/<letter>.toml` | 4.1, 4.3 |
| H8 14 README layers | outside scope (14_implementation_plan/README.md) | -- |
| H9 `mul<R, S>` | fixed: `Result`, runtime dimension | 4.10 |
| H10 correlation and sigma rules | fixed (row 9; groups live in `SourceTable`) | 4.4, 4.10 |
| H11 expm input | fixed (F30) | 4.10 |
| H12 IC-NUM signatures | fixed: full `checked_*` list, `NumError`, `Ord` rule | 4.10 |
| H13 sym, network, lti detail | open | -- |
| H14 `std.control` language and owner task | open | -- |
| M1 where to start | fixed | README |
| M2 type homes table | open | -- |
| M3 two `Verdict` types | left: they live in two crates (`regolith_uncertain::Verdict`, `regolith_scenario::Verdict`) | -- |
| M4 serde_json in 14.2 | outside scope | -- |
| M5 2.4.3 link | fixed | README |
| M6 glossary | fixed: a short table in the chapter README | README |
| M7 dyadic definitions, vector notation, cases | fixed (row 1), vectors added | 4.7 |
| L1 K range | fixed | README |
| L2 lithos README wording | outside scope | -- |
| L3 T02/T15 lists | outside scope (14.3); note: `IC-RECORDS` is `lithos-protocol` (T16a), so only T02's list is short | -- |

## Crate changes needed (no Rust was changed)

1. `regolith-uncertain`: elementary enclosures must be the correctly rounded 256-bit pairs on the
   320..2048 ladder (they are 96-bit and not correctly rounded); the exact cases of row 1; the
   `sin`/`cos` range bound `64` becomes `2^10`; `BandError::OutOfRange` prints
   `R25414 operand_outside_domain`; remove `ElemFn::Atan`; the even-power rule (row 2);
   coefficient rounding at 256 bits instead of 96 (row 3); an authored interval is
   `SourceForm::Box` under its declaring-site id, not a fresh id per read (row 7); the containment
   sample with the disc map (row 8).
2. `regolith-num`: `Ord` across pi powers walks the 320..2048 ladder and stops as a kernel defect
   after it (it now doubles precision without bound from 64).
3. `regolith-profile`: add `expm_band` and a public `interval_solve` (row 5).
4. `regolith-lti`, `regolith-checkers` (stubs today): `closed_loop_cert` per row 6;
   `regolith-checkers::interval_solve` calls the profile's.
5. Tests, once the corpus copies are refreshed: `regolith-uncertain/tests/vectors.rs` reads the
   affine vector v2 shape and the new compare case; `regolith-carry/tests/integrity.rs` the new
   composite hashes; `regolith-rng/tests/vectors.rs` may add `philox_kat`.

## Corpus copies to refresh (outside scope)

`conformance/lithos/numeric/{elementary,affine,rng}_vector_01.json`,
`conformance/lithos/compare/vector_01.json`, `conformance/lithos/hash/composite_vector_01.json`,
and the new `conformance/lithos/numeric/producer_decimal_vector_01.json`, copied byte for byte
from `docs/spec/lithos/04_regolith/vectors/`.

## How the vectors were computed

[vec_py.txt](vec_py.txt) (run it as `python -I vec_py.txt`), one pure-Python script (fractions, hashlib, decimal; no regolith code): exact partial sums with
a rigorous tail bound, isolation between adjacent 256-bit dyadics asserted, `pi` checked against
the published pair, `sqrt(5)` slope checked against the published `alpha`, every affine `wc`
checked to contain the true range, the composite rule checked to reproduce the old hashes from
the old spelling before rehashing, Philox checked against the Random123 answers and against the
first published stream case.
