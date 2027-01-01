Up: [4. regolith](README.md) | Prev: [4.6 The obligation spine](4_6_obligation_spine.md) | Next: [4.8 Carries: file, hashes, lifecycle](4_8_carries.md)

# 4.7 The numeric profile

Status: current

A routine runs inside a build only if it passes the **U+T criterion**: its specification fixes one exact output, including a total tie-break (unique), and its step count is bounded before evaluation (total). Anything else is a producer whose result arrives as a carry. The numeric profile (crate `regolith-profile`, IC-PROFILE, 4.10) is the versioned list of routines that pass, with their pinned parameters. The names in the table (Van Loan, Pade, Krawczyk, Sturm, Descartes, Bluestein, Philox) are published algorithms; the profile names each one so that two builds compute the same digits.

| Member | Pinned | Tier |
|---|---|---|
| matrix exponential | Van Loan scaling and squaring of an exact matrix `A`; Pade order 13; squaring count `s = max(0, ceil(log2(norm_1(A) / theta_13)))` (`norm_1` over the upper magnitude bound of each entry) with `theta_13 = 537/100` (Higham's bound rounded down); the interval solve below for `Q X = P`; the outward Pade remainder (Pinned algorithms, below); a band matrix through its nominal and a perturbation bound | v0 |
| interval linear solve | inverse-midpoint preconditioner (`interval_solve_precondition`), contraction test, initial box, `krawczyk_iterations` full steps, dyadic precision (Pinned algorithms, below) | v0 |
| PWL region enumeration | region order (lexicographic over element ids), range bounding per region, cap read from policy | v0 |
| real root isolation | Sturm sequences, canonical root order (ascending), isolation width from the request | v0.5 (a checker of `roots` carries; inline after the cross-architecture gate passes) |
| interval DFT | radix-2 for powers of two, rational twiddle enclosures, `N` bounded by fuel | radix-2 v0; Bluestein for other `N` v0.5 |
| table interpolation | method per table, admitted only with a declared derivative or Lipschitz bound | v0 |
| bisection solvers | interval bisection on a monotone residual: `op_point_split` steps (fluorite single-cycle operating point), `colebrook_split` steps (Colebrook root) | v0 |
| elementary enclosures | `pi`, `sqrt`, `exp`, `ln`, `sin`, `cos`, and (decisions N14-L362, N14-L386) `tan`, `atan`, `atan2`, `asin`, `acos`, `pow(x, p/q)`, `root(x, n)` of an exact argument: the correctly rounded outward dyadic pair at `dyadic_precision_bits` (Elementary enclosures and Added members, below); no other function is a member | v0 |
| affine nonlinear forms | `*`: exact first-order terms plus the radius product; `/`, `sqrt`, `exp`, `ln`, `tan`, `atan`, `asin`, `acos`, `pow(x, p/q)`, `root`: min-range form with the slope rounded toward zero to `affine_slope_bits`; `sin`, `cos`: range form; `atan2` by composition (Affine forms, below). Min-range is the one family (decision N14-L388) | v0 |
| RNG | Philox4x32-10 with the `lithos.rng.v1` key derivation and the exact uniform variate (4.9); the non-uniform variates enter with the distribution set | v0 |
| distribution set | `norm`, `lognorm`, `uniform`, `trunc` (4.4) and their quantile functions, with enclosure precision | v0: the set and the quantile of `uniform` and of `trunc(uniform, ..)`, exact (`lo + (hi - lo) * p` in normalised source units, a point); the `norm` and `lognorm` quantiles (and `trunc` over them) are not members of profile v1: `.q(p)` over them reads a `feldspar-stats` carry, and they enter by a profile bump when their member passes the bit-identity gate (toolchain 0.2) |
| semantic-hash normaliser | the CANON K7 rule list, versioned with the profile so a normaliser change stales exactly the hashes that used it | v0 |

**Profile v1 constants.** One data file, `crates/regolith/regolith-elem/data/profile_v1.toml`, holds every pinned parameter; the profile version string `regolith-profile 1` enters every `request_hash`. A build whose constants or members are not yet those of this section carries the string `regolith-profile 0-dev`, which no release gate, lock or record check accepts as `regolith-profile 1` and which `profile_from_str` does not list in `SUPPORTED`; the first build that conforms to this section is the first to emit `regolith-profile 1` (decision N14-L615). The values are decided here and change only by a profile bump:

| Constant | Value v1 | Read by |
|---|---|---|
| `dyadic_precision_bits` | 256 for every member: the mantissa bits of each dyadic endpoint (relative precision); a member rounds outward after every `+`, `-`, `*` and `/` of its inner loop | every member that rounds outward |
| `krawczyk_iterations` | 16, run in full (no early exit at a fixed point) | interval linear solve; the Krawczyk checker (v0.5) |
| `interval_solve_precondition` | inverse midpoint | interval linear solve (CANON K72) |
| `op_point_split` | 64 | fluorite single-cycle operating point (CANON K67, K72) |
| `colebrook_split` | 64 | fluorite friction factor (CANON K72) |
| `narrowing_passes` | 2 | fluorite property narrowing (CANON K72) |
| `lower_edge_combos_max` | 8 | fluorite merge hull (CANON K72) |
| `affine_slope_bits` | 64 (mantissa bits of a min-range slope) | affine nonlinear forms |
| `elementary_work_bits` | the ladder 320, 512, 1024, 2048 (working mantissa bits tried in order) | elementary enclosures |
| `rc_bound_rounding` | outward | fluorite RC bounds (CANON K72) |
| `pade_order`, `theta_13` | 13, `537/100` | matrix exponential |
| `exact_pow_bits` | 65536: the largest predicted operand size, in bits, of an exact integer power comparison (Added members; Exact claim ladders) | `pow(x, p/q)`, `root`; power claims |
| `special_angle_denominators` | `{1, 2, 3, 4, 6, 8, 12}`: the denominators of `r` for which a claim against `r * pi` is decided by a cross product with no `atan` (Exact claim ladders) | angle claims |

**Elementary enclosures.** For an exact argument `x` (a rational, or a rational times `pi^k`)
the enclosure of `f(x)` is the pair `(lo, hi)`: `lo` the greatest dyadic with at most
`dyadic_precision_bits` mantissa bits that is `<= f(x)`, `hi` the least such dyadic `>= f(x)`.
A dyadic here is `m * 2^e` with `m`, `e` integers; its mantissa bits are the bit length of
`abs(m)` once `m` is odd; zero is the dyadic `0`. The rule is the same for a negative value:
`lo` rounds toward minus infinity and `hi` toward plus infinity, so a negative `f(x)` has `lo`
of larger magnitude. The pair is a property of `f(x)`, so any routine that produces it conforms.
The vectors write a dyadic as `[-]0x<hex m>*2^<e>`; that is vector notation, not CN, and a carry
writes the same value in CN (CANON K8).

Exact cases are a point, never rounded (decision N14-L282):
- `sqrt(q * pi^(2j))` with `q` a rational whose reduced numerator and denominator are both
  squares: the point `sqrt(q) * pi^j`;
- `exp(0) = 1`, `ln(1) = 0`;
- `sin(r * pi^1)` and `cos(r * pi^1)` with `r` rational: `r` is first reduced exactly modulo 2
  into `-1 < r <= 1`; at the twelve values of `r` below (eight for each function, sixteen function-point pairs; `r` a multiple of `1/6` or of `1/2` whose value
  is rational: `sin` at `r` in `{0, 1/6, 1/2, 5/6, 1}` and their negatives, `cos` at `r` in
  `{0, 1/3, 1/2, 2/3, 1}` and their negatives) the value is one of `0`, `1/2`, `-1/2`, `1`, `-1`,
  returned as that point (Niven's theorem: these are the only rational values of `sin` and `cos`
  at a rational multiple of `pi`); `sin(0) = 0` and `cos(0) = 1` are the case `r = 0`;
- `exp(x)` with `0 < x <= 1` (monotone shortcut, decision N14-L616): the enclosure `[1, 1 + 2x]`, sound by convexity
  (`exp(x) <= 1 + (e - 1) x <= 1 + 2x`); `lo = 1` is known by sign and needs no ladder step. It is an interval, not a
  point, marked `conservative`, and it is the result where the ladder below exhausts on such an argument
  (`exp(2^-3000)`).

Every other argument has an irrational value (`exp`, `ln`, `sin`, `cos` at a non-zero rational,
Lindemann; `sin`, `cos` at any other rational multiple of `pi`, Niven; `pi^k` for `k != 0`), so
the pair is two adjacent dyadics. `sqrt` is decided by integer comparison. The others are
computed at each working precision of `elementary_work_bits` in turn until the computed interval
lies strictly between two adjacent dyadics; an argument `r * pi^k` is evaluated by refining the
`pi` enclosure on the same ladder step. **Argument range.** `exp(x)` is inline for
`abs(x) <= 2^10` and `sin(x)`, `cos(x)` for `abs(x) <= 2^10` (after the exact reduction above
when `x` is `r * pi^1`); `ln` and `sqrt` take any positive (non-negative for `sqrt`) argument.
An `exp` argument outside the range is `R25414 operand_outside_domain` (the inline domain of
`exp`); a `sin` or `cos` argument outside it gives the range enclosure `-1..=1`, marked
`conservative`. Inside the range a routine that exhausts the ladder returns no pair and never a
wider one (Ladder exhaustion, below; `exp(x)` for `0 < x <= 1` takes the shortcut above instead): legal arguments reach it (`exp(2^-3000)` lies nearer the
dyadic `1` than a 2048-bit working interval can show), so it is no kernel defect. `1/x` of a non-zero
rational is exact and is not an enclosure. For an interval argument `a..=b`: a monotone function
takes `lo` of one end and `hi` of the other; `sin` and `cos` take the hull of the two endpoint
pairs and add `1` or `-1` when the `pi` enclosure does not exclude an extremum inside `a..=b`
(a width `b - a >= 2 * pi` reaches both, so the result is `-1..=1`).

**Spelling of a power (decision N14-L400, amending N14-L386).** In source a power is the call
`pow(x, e)`: `pow(x, 3)`, `pow(x, 8/5)`, `pow(x, g)`. The operator `^` is bitwise xor on bit
types (3.2) and is never a power; inside a unit bracket `^` is the unit exponent
(`400[mm^2]`). Elsewhere on this page `a^b` in a formula (`2^10`, `pi^k`, `d^q <= x^p`) is
mathematical notation, not source.

**Added members (decision N14-L362, amended by N14-L386, N14-L387, N14-L400 and N14-L401).** Three v0 features
need them (`.tustin(prewarp: f)` needs `tan`; `.phase_at` and the margin views need `atan2`;
the hematite 7.4 lug `transverse` mode needs `pow(x, 1.6)`), and quartzite s09 and s40 need a kernel
member behind `asin` and `acos`. They are inline members with the same correctly rounded pair as
the list above, not `derived` carries; typing is 4.3. Only `atan` adds a series.

| Member | Value at an exact argument | Exact points (a point, never rounded) | Refused (`R25414 operand_outside_domain`) |
|---|---|---|---|
| `tan(x)` | `sin(x) / cos(x)`, on the ladder | `x = r * pi`, `r` reduced exactly modulo 1 into `0 <= r < 1`: `r` in `{0, 1/4, 3/4}` gives `0`, `1`, `-1` | `r = 1/2`; any `x` whose `cos` enclosure contains 0 (the pole) |
| `atan(x)` | the argument reduction and series its profile entry pins, on the ladder; the result lies in `-pi/2..pi/2` | `x` in `{0, 1, -1}`: `0`, `pi/4`, `-pi/4` | never |
| `atan2(y, x)` | `atan(y / x)` moved to the quadrant of `(x, y)` by exact sign tests; the result lies in `-pi..=pi`, `pi` on the negative real axis | the axes (`0`, `pi/2`, `pi`, `-pi/2`); `abs(y) == abs(x)`: `pi/4`, `3*pi/4`, `-pi/4`, `-3*pi/4` | `(0, 0)` |
| `asin(x)`, `acos(x)` | `atan2(x, sqrt(1 - x^2))`, `atan2(sqrt(1 - x^2), x)`: no series of their own | those of that `atan2` (`x` in `{0, 1, -1}`) | `abs(x) > 1` |
| `pow(x, p/q)` | `p/q` an exact rational constant in lowest terms, not an integer (an integer exponent stays exact rational arithmetic and is not this member; `1.6` is `8/5`; `sqrt(x)` is `pow(x, 1/2)`); power tiers 1 and 2 below | a perfect `q`-th root (tier 1); `pow(0, p/q) = 0` for `p/q > 0` | `x < 0`; `x = 0` with `p/q < 0` |
| `root(x, n)` | `n` an odd positive integer literal: `pow(x, 1/n)` for `x >= 0`, `-pow(-x, 1/n)` for `x < 0` | as `pow(x, 1/n)` | never |

A negative base with a non-integer exponent is refused whatever the denominator (`pow(x, 1.6)` defined
on negatives while `pow(x, 1.5)` is not would be a trap); `root` is the one spelling of an odd root of
a negative (decision N14-L386). Evidence for the exact-point lists: the only rational values of
`tan` at a rational multiple of `pi` are `0`, `1`, `-1` (I. Niven, Irrational Numbers, Carus
Mathematical Monographs 11, 1956, chapter 3, the tangent form of the theorem N14-L282 cites), so
`atan` and `atan2` of rationals have no other exact point; a reduced rational that is not a
perfect `q`-th power has an irrational `q`-th root. The kernel relies on neither for soundness
(Ladder exhaustion, below).

**Power value tiers.** Each tier is total and its size is computed before any big arithmetic.
1. `x` an exact rational (or `r * pi^(q*j)`, where `(r * pi^(q*j))^(p/q) = r^(p/q) * pi^(p*j)`):
   the integer `q`-th roots of the reduced numerator and denominator. Both perfect: the exact
   point `r^(p/q)` (N14-L282 extended from `sqrt`).
2. Otherwise the correctly rounded pair by integer comparison `d^q <= x^p` on scaled integers
   (as `sqrt` today), with no ladder, when the predicted operand size `p * bits(x) + q * 256`
   is at most `exact_pow_bits`. Above it the value is built from correctly rounded pairs only,
   so its bytes are pinned (decision N14-L401; `exp((p/q) * ln(x))` "at 320 working bits" was
   not, since the routines behind `ln` and `exp` are free): `(l, h)` the pair of `ln(x)`; the
   exact rationals `(p/q) * l` and `(p/q) * h`, ordered; the result runs from `lo` of the pair
   of `exp` at the lesser to `hi` of the pair of `exp` at the greater (the interval rule
   above), marked `conservative` (an enclosure, not the pair); inline while both products
   lie in `-2^10..=2^10`. A pi power that is not a multiple of `q` is
   handled as `sqrt` handles one (the `pi` enclosure refined on the ladder).

A band, interval or pi-carrying exponent `g` is `exp(g * ln(x))` and needs `x > 0` proved.
Monotone pieces take endpoint pairs by the monotone rule above; `atan2` over a box that
contains the origin is refused, and over a box that crosses the negative real axis is the range
enclosure `-pi..=pi`, marked `conservative`. A function outside the list (the hyperbolic
functions) is not inline: it reads a `derived` carry or is the language's own not-constant
refusal.

**Ladder exhaustion (decision N14-L387, amended by N14-L401).** One rule for every member,
the six earlier ones included (N14-L387 kept exit class 5 for them): an exhausted ladder
returns no pair and never a wider one, and it is never an internal error. A claim that reads
the value is `unproved: enclosure_limit` (4.11). A position that needs the value itself (a
folded constant, a table entry, a carry field) is refused with
`R25414 operand_outside_domain`, the message naming the member, the argument and the last
ladder step: the argument is outside the member's inline domain, as an `exp` argument above
`2^10` is. Irrationality (Lindemann, Niven) proves that the pair exists, not that 2048 bits
find it; that argument is evidence, not a premise the build depends on. Arguments known to
exhaust: `exp(2^-3000)`, `cos(2^-1500)`, `sin(2^-3000)`, `ln(1 + 2^-3000)`. Open (ROWS-L):
which argument exhausts depends on the routine's working interval at the last step, which
the profile does not pin; until it does, a vector pins each boundary case it lists and no
other.

**Exact claim ladders (decision N14-L387).** A claim comparison (4.2) over an added member runs a
fixed ladder; the first tier that decides wins; a tier computes its operand size first and is
skipped above its cap. The caps are profile constants because they change outcomes. `L` and
`t0` are exact; `x`, `y` are exact or bands.

| Claim | Tier | Method | Undecided |
|---|---|---|---|
| `pow(x, p/q) <= L` | P1 | `L < 0`: by sign. `p > 0`: `(x.wc.hi)^p <= L^q`. `p < 0`: `1 <= L^q * (x.wc.lo)^(-p)`. Exact integers on the interval end, so no root slack enters the verdict; predicted size `p * bits(x.wc.hi) + q * bits(L)` against `exact_pow_bits` | above the cap: P2 |
| | P2 | compare the tier-2 value enclosure with `L` | a straddle is `unproved: exact_cap`, the predicted size printed |
| | P3 | ends with unequal pi powers: Comparing exact values across pi powers, below | that rule |
| `pow(x, g) <= L`, `g` a band or irrational | P4 | `g * ln(x) <= ln(L)` by enclosures; no exact tier exists | `proved`, `refuted` or `unproved` by 4.2 |
| `atan2(y, x) <= t0` (or `>=`), `t0 = r * pi`, denominator of `r` in `special_angle_denominators` | A1 | `y`, `x` exact: the sign of `c0 * y - s0 * x` (`c0 = cos(t0)`, `s0 = sin(t0)`) in the proved half-plane. Denominators 1, 2, 4: rational. 3, 6, 8, 12: `tan(t0)` is one of `sqrt(3)`, `1/sqrt(3)`, `sqrt(2) + 1`, `sqrt(2) - 1`, `2 + sqrt(3)`, `2 - sqrt(3)` up to sign, decided by one squaring of exact rationals with sign cases | always decides |
| | A2 | `y`, `x` bands: `c0 * y - s0 * x` as one affine form, so shared sources cancel and `atan` is never linearised; a determinate sign is `proved` or `refuted` | a straddle is `unproved` (4.2) |
| the angle of `(x, y)` lies within `d` of `t0`, `d <= pi/2` and `cos(d)^2` rational (`d` a multiple of `pi/6` or `pi/4`) | A3 | `dot >= 0` and `dot^2 >= cos(d)^2 * (x^2 + y^2)`, `dot = x * cos(t0) + y * sin(t0)`: no root, no branch cut | other `d`: A4 |
| any other `t0` (another rational `r`, or rational radians) | A4 | `y * cos(t0)` against `x * sin(t0)` by enclosures on the ladder | `unproved: enclosure_limit` |
| `tan(a) <= L`, `a` a band inside one branch (`cos > 0` proved) | A5 | `sin(a.wc.hi) <= L * cos(a.wc.hi)` on the ladder | `unproved: enclosure_limit` |

A phase or gain margin (`.phase_at`, quartzite s34) is an A1 or A2 claim on the real and
imaginary parts of `H(j*w)`, so a margin of 30, 45 or 60 degrees is decided with no `atan`.
Denominators 5 and 10 and a general `r` are not in profile v1.

**Profile version (decision N14-L389).** The added members, `exact_pow_bits` and
`special_angle_denominators` enter `regolith-profile 1` before its vectors freeze; there is no
profile 2 for them, and the vectors of the six earlier members stay byte-identical. Had v1
vectors been frozen this would be a profile bump (14.6.1). `elementary_vector_01.json` gains the
cases (registry wave; no vector is claimed here).

**Comparing exact values across pi powers.** `p/q * pi^k` against `r/s * pi^j` with `k != j`
is decided on the same ladder: both sides are enclosed at each step of `elementary_work_bits`
until the enclosures are disjoint. Two non-zero values with different pi powers are never equal
(`pi` is transcendental), but four steps need not separate them (a long rational literal
that agrees with `pi` past about 620 decimal digits is legal source): the step count is
bounded by the ladder, and an exhausted ladder is `unproved: enclosure_limit` for the claim
(Ladder exhaustion, above; decision N14-L401), never a guess and never an internal error.
A sign test (one side zero) needs no enclosure.

**Affine forms.** Notation: `x = x0 + sum_k x_k e_k + rx e_fresh`,
`rad(x) = sum_k abs(x_k) + sum_disc hi(sqrt(x_u^2 + x_v^2)) + rx`, `a..=b = x.wc`.
- `z = x * y`: `z0 = x0 * y0`; `z_k = x0 * y_k + y0 * x_k` for every named source (exact);
  `rz = abs(x0) * ry + abs(y0) * rx + rad(x) * rad(y)`.
- `z = f(x)`, `f` one of `1/x`, `sqrt`, `exp`, `ln` (so `x / y` is `x * (1/y)`; division by an
  exact value is a scale): with `rad(x) = 0` the result is the elementary enclosure as a fresh
  enclosure source (`1/x` of an exact non-zero `x` is exact: no source, not `conservative`). Otherwise the slope `s` is `f'` at the end of `a..=b` where `abs(f')` is least
  (`exp`: `a`; `ln`, `sqrt`: `b`; `1/x`: the end of greater magnitude), taken as the enclosure
  end nearer zero and then rounded toward zero to `affine_slope_bits` mantissa bits. Then
  `g(t) = f(t) - s * t` is monotone on `a..=b`; with `G` the hull of the enclosures of `g(a)`
  and `g(b)`: `z0 = s * x0 + mid(G)`, `z_k = s * x_k`, `rz = abs(s) * rx + rad(G)`.
  No further rounding is taken: `mid(G)` and `rad(G)` are exact.
- `z = sin(x)`, `cos(x)`: `s = 0`; `z0 = mid(R)`, `rz = rad(R)`, `R` the interval enclosure
  of the function over `a..=b`. Shared sources do not cancel through `sin` and `cos` in
  profile v1.
- `z = f(x)`, `f` one of `tan`, `atan`, `asin`, `acos`, `pow(x, p/q)` (`p/q` not an integer),
  `root(x, n)` (decision N14-L388): the same min-range form as `1/x`, `sqrt`, `exp`, `ln`
  above, since each is monotone on a domain-checked `a..=b`. The end (or point) where
  `abs(f')` is least: `tan` (`f' = 1 + tan^2`) and `asin`, `acos` (`abs(f') = 1/sqrt(1 - x^2)`):
  the point of `a..=b` nearest 0; `atan` (`f' = 1/(1 + x^2)`): the end of greater magnitude;
  `pow(x, p/q)` on `x >= 0`: `a` when `p/q > 1`, else `b`; `root(x, n)`: the end of greater
  magnitude. `sqrt(x)` is `pow(x, 1/2)` and has no second rule. `pow(x, g)` with `g` a band, an
  interval or a value with a pi power is `exp(g * ln(x))` by composition of the forms above.
- `z = atan2(y, x)`: `atan(y / x)` plus the exact quadrant offset (`0`, `pi`, `-pi`) when the
  sign of `x.wc` is determinate; `pi/2 - atan(x / y)` (`-pi/2 - atan(x / y)` for `y < 0`) when
  only the sign of `y.wc` is; the origin inside the box is `R25414 operand_outside_domain`;
  a box that crosses the negative real axis gives the range form over `-pi..=pi` with a note
  naming the cross-product claim form (Exact claim ladders, angle tier 4), which needs no
  `atan`.
- `pow(x, n)`, `n` a literal integer: `n >= 2` odd is the left fold of `*` (`((x * x) * x) ..`);
  `n >= 2` even is that fold unless the fold's `.wc.lo` lies below `m`, the least value of
  `t^n` on `a..=b` (`0` when `a..=b` contains `0`, else `min(a^n, b^n)`), in which case it is
  the range form with `R = m..=max(a^n, b^n)` (exact), so an even power never has a negative
  lower bound (decision N14-L283); `n = 1` is `x`, `n = 0` is the exact `1`, and `n <= -1` is
  `1/pow(x, -n)` by the `1/x` form above.
- **Coefficient rounding** (decision N14-L284). A coefficient or nominal that a form computes
  as a sum of terms with unequal pi powers (`x0 = 1 + pi/180` from `1rad + 1deg`; a `z_k` of two
  operands with different pi powers) is not exact. It is replaced by the midpoint of its outward
  enclosure at `dyadic_precision_bits` (the hull of the elementary enclosures of its terms), and
  the enclosure's radius is added to the fresh remainder; the band is marked `conservative`.
  Nothing else is rounded: coefficients that stay rational, or a single power of pi, stay exact
  whatever their denominators grow to (the step count is bounded by the expression; the size is
  not a correctness property).
Every form marks the band `conservative`. A partial operation whose `a..=b` leaves its domain
is `R25414 operand_outside_domain` before any form is taken (4.4). `vectors/affine_vector_01.json`
gives inputs and exact outputs for `*`, `1/x`, `sqrt`, `exp`, `ln`, `sin` and an even power; cases for the forms of N14-L388 are owed by the registry wave and none is claimed here.

**Pinned algorithms** (decision N14-L286; the order of every loop is part of the member, so two
conforming builds compute the same bytes). `w` is `dyadic_precision_bits`. An interval operation
rounds its `lo` toward minus infinity and its `hi` toward plus infinity to `w` mantissa bits after
every `+`, `-`, `*` and `/` (`round_up` of a non-negative bound likewise). A matrix product
`(A B)_rc` folds `k = 0, 1, .., n-1` from `0`; `norm_1` is the largest column sum of the upper
magnitudes of the entries, and bounds every entry's magnitude.

- **Interval linear solve** `A X = B` (`A` square, entries intervals): (1) `M` is the exact
  midpoint matrix of `A`; `R` is the exact inverse of `M` by Gauss-Jordan elimination taking in
  each column the first row with a non-zero pivot, each entry then rounded toward minus infinity
  to `w` bits and used as a point; a singular `M` is a refusal of the solve. (2) `C = I - R A`
  and `beta = round_up(norm_1(C))`; `beta >= 1` means the preconditioner does not contract, and
  the solve returns no enclosure (a checker's `unverified`). (3) `Y = R B`; the initial box `X`
  has every entry `-rho..=rho` with `rho = round_up(norm_1(Y) / (1 - beta))`. (4) Exactly
  `krawczyk_iterations` steps `X = (Y + C X) intersect X`, entry by entry; an empty intersection
  is a kernel defect (exit class 5: it cannot occur when `beta < 1`). (5) Each end of `X` is
  rounded outward to `w` bits.
- **Matrix exponential** of an exact square `A`: (1) `s` as in the table; `B = A / 2^s`, an entry
  with a pi power enclosed at `w` bits. (2) The Pade `[13/13]` coefficients
  `b_k = (26 - k)! 13! / (26! k! (13 - k)!)` (exact, `b_0 = 1`); for `k = 1..=13` in order
  `B^k = B^(k-1) B`, `P = P + b_k B^k` and `Q = Q + (-1)^k b_k B^k`, from `P = Q = I`.
  (3) `X` solves `Q X = P` by the interval linear solve above; there `beta >= 1` is a kernel
  defect (`theta_13` excludes it for `w >= 64`). (4) The remainder: with
  `nb = round_up(norm_1(B))` and `E` the bound of `norm_1(Q exp(B) - P)`, namely
  `sum_{k=27..=90} c_k nb^k` with `c_k = abs(sum_j (-1)^j b_j / (k - j)!)` each rounded up to 64
  bits, plus the tail past `k = 90` bounded by `sum_j b_j nb^j T(nb, 91 - j)`
  (`T(x, n)` the bound `x^n / n! / (1 - x / (n + 1))` of `sum_{i >= n} x^i / i!`), which for
  `nb <= 6` is taken as `(nb / 6)^91` times its value at `nb = 6` computed at 64 bits; every
  entry of `X` widens by `delta = round_up(norm_1(R) / (1 - beta) * E)`. (5) `X = X X`, `s`
  times. (6) Each end is rounded outward to `w` bits.
- **Matrix exponential of a band matrix** (`to_z` of an `Ss` whose entries are bands): `A0` is
  the matrix of nominals (coefficient rounding applies to a pi mix) and `D` the matrix of `.wc`
  radii; the result is `expm(A0)` with every entry widened by
  `round_up(norm_1(D) * hi(exp(norm_1(A0) + norm_1(D))))` (the bound
  `norm(exp(A0 + E) - exp(A0)) <= norm(E) * exp(norm(A0) + norm(E))`); an `exp` argument past
  the elementary range is `R25414 operand_outside_domain`. The entries are intervals: source
  identity is dropped, every entry is an enclosure source and the result is `conservative`.
- **Quantiles.** Profile v1 holds only the exact `uniform` and `trunc(uniform, ..)` quantiles
  (the distribution-set row above). A `.q(p)` over a source whose quantile is not in the profile is refused unless a `feldspar-stats` carry is read; the future `norm` quantile is the first-order normal model of 4.4, clamped to `.wc`.

Constants are kernel constants, not physical defaults: they fix how a routine computes, never a value of the world. They enter `fidelity` through the lowering-manifest digest (CANON K72, K1). Fuel (`sym.fuel`, the const-evaluation fuel that bounds a DFT length) and region caps are policy values from the `std.policy` package, never kernel constants.

Rules:

- **Dyadic precision is per member.** The profile header fixes the dyadic precision of each member; changing one is a profile bump.
- **The version is in every hash.** The profile version is part of every `request_hash`, so a profile change stales exactly the carries whose requests used it. `R00807 profile_version_unsupported` refuses a carry naming a version this kernel does not carry.
- **The CI bit-identity gate.** One kernel CI gate runs a golden corpus (`conformance/profile/`) for every member on every gated host (x86_64-linux; aarch64-macos is supported, not a gate, decision N14-M237) and compares output bytes. A member, or a version of a member, enters the profile only after the gate passes. A failure blocks the kernel release, never a user build.
- **Roots stay producers in v0.** Roots and eigenvalues are producers (`roots` carries; the root-isolation checker of `regolith-checkers` is v0.5). The symbolic value `root_of(p, index)` evaluates inline from v0.5, when root isolation passes the gate; quartzite `.poles()` and `.zeros()` become inline views then (quartzite s34.0).
- **No-op reports.** `derived` on a call the profile can evaluate is reported `inline-able` and does nothing.
- **Inline searches.** Finite searches (baud divisors, PLL settings, CAN bit timing, sampling time) are inline when U+T holds: the kernel states the objective and a total tie-break and the space is bounded; the choice is printed in the build report and is not stored in a carry. `std.periph.uart.baud_error` is one kernel function, read by quartzite and galena alike. When more than one representable value lies inside an interval, the pick is the one nearest the interval's midpoint, ties to the greater value, and the pick is printed.

**Producers.** Everything that fails U+T implements one kernel signature, `Producer{request, checker, max_posture, repro_tol, predicts}`: a canonical request (hashed), the checker that re-proves the result on every build (or none), the highest posture a claim over the result may carry, the reproduce tolerance, and the `predicts <observable> within lo..=hi` claims a `conforms` test reads (a `predicts` line is the result's statement that a measurable quantity lies within `lo..=hi`, listed in its `---claims` section, and that band is what `conforms` reads, [11. Testing](../11_testing/README.md)). A producer is a separate binary speaking the producer protocol: it receives the request JSON only, runs in a cleared environment, writes records to stdout, and passes a double-run determinism gate ([10. Tools](../10_tools/README.md) owns the protocol schema, the producer table with each producer's request fields and `max_posture`, and the feldspar packs; the per-language specifications name the producers they call).

- **Refuse unsupported input.** A producer whose request lies outside its declared envelope refuses with a typed diagnostic (`P00101 producer_input_unsupported`); it never returns a degraded answer (a two-phase request to a single-phase property producer, multiclock BMC on a single-clock engine).
- **Heuristic results.** A heuristic producer result never enters a const, carry or claim without a checker: `R26601 unchecked_in_const`. A checker-less result that is not heuristic is usable at its posture grade. (The family digits 66 sit outside Scenario core, 4.9; a code number is never reused.)
- **Licensing.** Every shipped crate, producer binary included, is MIT. GPL appears only in the separate, test-only simavr-derived harness (its own Cargo workspace, never linked into or published with MIT code), reached across a process boundary ([10. Tools](../10_tools/README.md)).

## External evidence adapters

A third-party tool that no product ships (a vendor timing or DRC report, a vendor place-and-route run, a static analyser, an EMC or lab report, a certifier attestation, an instrument's exported report file) fulfils an obligation only through an **adapter**: a user-registered `Producer` declared in the workspace manifest, one table per tool ([10. Tools](../10_tools/README.md)). Adapters ship in v0.5 (toolchain 0.2, together with `lithos adapter pin`); the `[adapters.<id>]` manifest spelling and the `derived adapter.<id>(..)` call below are final. Nothing else lets a foreign file into a carry: `lithos adopt` and `lithos seal` make an `authored` carry, never a tool result. The door splits facts from verdicts. An adapter whose `carry` is a fact kind (a part facet field, a capability row) may hand its output to `lithos adopt --from adapter.<id>`, which admits it as an authored fact whose `source` names the tool, version and request digests; a verdict kind (a bench-level `TestResult@2`, a check, a verdict over the artifact the tool read) is never adopted and enters only as the adapter's own carry at its declared posture (decision Q81).

| Field | Meaning |
|---|---|
| `tool`, `version` | the tool id and the exact version; both print in the carry's `producer` header line and enter `request_hash` |
| `kind` | `tool` (the default) or `lab_report`; only a `lab_report` adapter may set `carry = "TestResult"` (a bench-level result) or reach `measured` (Signed reports, below); `carry = "TestResult"` (a bench-level result) on a `tool` adapter is `P00204 adapter_posture_exceeded` |
| `binary` | the pinned `sha256` of the tool executable, or of a manifest file `{path: sha256}` over the tool tree, generated once by `lithos adapter pin <dir>` (the pin records whatever is installed when it runs and verifies no vendor signature: v0 and v0.5 have no supply-chain or time authentication, decision Q88, so pin from a tree whose origin you checked) and hashed as one value into `request_hash` (decision Q405) (at check only the executables the adapter invokes are re-hashed; the rest of the tree is trusted by manifest hash; a library or interpreter module inside the tree that the invoked executable loads is not re-hashed at run time unless it is listed under `data`); a mismatch at run time is `P00201 adapter_hash_mismatch` and nothing runs |
| `data` | the pinned `sha256` list of everything the tool reads outside its executable (device databases, IP cores, plugins, libraries), each entry a file hash or a manifest file from `lithos adapter pin` like `binary`; each hash enters `request_hash`, a mismatch is `P00201 adapter_hash_mismatch` |
| `network` | optional, set only in the workspace's `[adapters.<id>]` entry, never by the tool or its files: the endpoints the tool may reach (`network = ["flexlm://lic.example:27000", "flexlm://lic.example:27001"]`); Trust and sandbox, below |
| `request` | the input mapper: which request fields become the tool's arguments or input file; the request is canonical and hashed like any producer request, and the contents of every file a mapped argument names (not its path) are hashed into `request_hash` and copied into the sandbox before the tool starts |
| `parser` | the output parser, a separate pinned program (its own `sha256`) that turns the tool's output into canonical carry text; its hash enters `request_hash` |
| `carry`, `fields` | the kind the report answers, required and with no default: a registered value kind such as `impl_result`, `layout_check` or bench-level `TestResult@2`, or `verdict` for a verdict carry, a verdict over the artifact the tool read that enters only as `evidence` named on a `require` (a static analyser finding is never a `TestResult` and has no test level, [2.4.3](../02_boundaries/2_4_interface_catalogue.md)), and the closed map from tool output names to carry records; no new carry type is registered for an adapter. Each registered kind lists the validity records an adapter for it must map (`impl_result`: `unconstrained_endpoints == 0`, every corner of the request present, and a constraint hash equal to the pinned `constraints` input); a missing validity record is `P00203 adapter_field_unmapped`, a failing one refutes the claim |
| `step` | required when `carry = "TestResult"` (a bench-level result): the `inspection_plan` or `bench_procedure` step the report answers; `fields` may then address `value`, `custody.operator`, `custody.instruments.id`, `custody.instruments.cal` and `custody.board_serial`, and every other custody field comes from the signature rule below. A bench result without a resolving step is `P00203 adapter_field_unmapped` (decision Q79) |
| `completion` | the tool output that says the run finished (an exit code, a SARIF `executionSuccessful`); absent or false writes the carry `status: failed`, and an adapter with no such output declares `completion = none`, which the report prints beside every result; the field names which output means finished, not a callback run when it does |
| `kinds` | for a verdict carry, the closed map from the tool's result kinds to verdicts. For SARIF: `pass` is `pass`; `fail` is `fail(witness)` whatever its `level`; `open` and `review` are `inconclusive(uncertainty)`; `notApplicable` and `informational` are not verdicts. The tool's `level` is ignored: severity is `std.policy`'s, never the tool's |
| `fingerprint` | for a verdict carry, the tool field that identifies one finding across runs (a SARIF `partialFingerprints` entry); a waiver on an attested finding binds to it, and `lithos diff --with` reports each finding `new`, `unchanged`, `updated` or `absent` |
| `ignore` | optional: tool output names the adapter deliberately does not map; the list enters the carry's `request_hash` (decision Q405: `binary` and `ignore` are hashed like `data` and `parser`, so a swapped tool tree or a widened `ignore` list stales the carries the adapter wrote) and is printed in the report, so an unmapped field is never hidden by pre-filtering the output (declared, hashed and printed: the opposite of a silent ignore list) |
| `checker` | optional: a kernel-registered regolith checker (4.9) for that carry kind that recomputes the result from the request inputs, not from the report, on every build; with one, the carry is `model_derived` like any checked producer. A check that only re-reads the report (a slack sign, a pass flag) is a consistency check and never lifts posture |
| `max_posture` | declared; `attested(<tool>, <version>)` by default, `model_derived` only with a `checker`, never higher (`P00204 adapter_posture_exceeded`); a `lab_report` adapter also declares `attested(..)`, and its result enters `measured` only by the signature rule under Signed reports, never by declaration |

The call is `derived adapter.<id>(..)`, parallel to `derived feldspar.<pack>.<fn>(..)`. Its `---request` lists each input as `{name, carry, digest}`, and `request_hash` is computed over those digests, so a result is bound to the bytes it read, not to file names. The CLI runs it only when named (`lithos derive`, `lithos test`), never implicitly. The adapter answers the `Producer` signature exactly: it refuses a request outside its declared envelope (`P00101 producer_input_unsupported`), carries `repro_tol`, and may list `predicts` claims a `conforms` test reads. An id that names no manifest table is `P00205 adapter_undeclared`.

- **The posture `attested(tool, version)`.** A tool result the kernel cannot recheck has this posture. It sits below `model_derived` in the one lattice ([2.4.3](../02_boundaries/2_4_interface_catalogue.md)), grades `estimated`, never reaches `proved` by any marker or waiver, and never proves a `hard_limit` claim (a hard-limit row refuses the posture, [2.4.3](../02_boundaries/2_4_interface_catalogue.md); the ledger refuses it with `R26302 export_refuted_or_undergraded`). The parameters are stored, so a tool version bump stales the carries that cite it and a report of version `v` is never read as one of version `v'`. The posture is a taint: a proof or check computed over an `attested` input is at most `attested`. Because `attested` sits above `authored` in the posture lattice and grades `estimated`, release admits it only from a tool named in the package `policy { admit_attested: [..] }`, which is empty by default; an `attested` carry from an unlisted tool is refused at release (`P00206 adapter_tool_unlisted`), and the `lithos show ledger@release=<selector> --pack` print lists every `attested` row; the release record carries an optional `grades:` line with a count per grade and a count of hand-entered entries, and posture details stay in `--pack` (decision Q230).
- **Trust and sandbox.** The parser is a pinned native executable run across a process boundary (decision Q68). The tool and its parser are separate processes, never linked by a product or by the CLI, so a GPL tool is legal under the licence rule of [10. Tools](../10_tools/README.md). The tool runs with a read-only copy of the request inputs, one scratch output directory, no network and no write to the workspace (`derived/`, `lithos.lock` and the ledger included); the one exception to no network is the endpoints the workspace grants the adapter in its `[adapters.<id>]` entry (`network`, above; nothing the tool ships can grant it egress, but a pull request that edits the manifest can: in CI the job compares the trust sections of `lithos.toml` (`[adapters.<id>]`, keys, `[toolchain]`) with the protected base branch before the first verb; equal, the job may pass `--licensed`; different, it runs without it and the diff is a review item (decision Q342)). Each granted name is resolved outside the sandbox and the tool's socket is pinned to that address, so the tool makes no DNS query; each granted endpoint and the tool's version fingerprint are printed in the carry's `---notes`, the endpoint is not part of the result hash, a missing version fingerprint fails the carry, and any other reach is `P00207 adapter_escape`. A granted endpoint can receive data from the tool; that risk is accepted and printed. A FlexLM licence is two entries, the `lmgrd` port and the vendor daemon port, which the licence server must pin; a licence server with no free seat is an infrastructure failure (exit class 2, [10. Tools](../10_tools/README.md)), never a design refusal, and under `--readonly` (the CI mode) adapters get no egress unless the verb is also given `--licensed`, and a reach without it is `P00207 adapter_escape`. Node-locked licence files are not supported; the parser reads only that scratch directory; a write outside it is refused and the carry is written `status: failed` (`P00207 adapter_escape`). The tool's output is untrusted data: the parser's result is accepted only as canonical carry text under the 4.8 acceptance matrix (`R00801 format_version_unsupported` to `R00813 platform_scope_mismatch`), a parse failure is `P00202 adapter_output_unparsed`, and a tool field absent from both `fields` and `ignore`, a mapped carry record the output does not supply, or a missing validity record is `P00203 adapter_field_unmapped`. Every one of these is a refusal that writes the carry `status: failed` (`R26007 carry_failed` on read); nothing is dropped, defaulted or narrowed. The adapter never signs anything. The tool runs with a cleared environment and a scratch `HOME`; it reads nothing outside the request inputs (the user's lithos config directory, which holds operator private keys, included); an `[adapters.<id>] env = [..]` list passes named variables through, and their names (never their values) are printed in the carry's `---notes` (decision Q244).
- **Signed reports.** The adapter never signs, and a lab's signature covers its raw report, not the parsed carry, so `measured` is bound to the raw bytes. A lab, certifier or instrument report enters as `origin: measured`, posture `measured`, only when all of these hold: the adapter is declared `kind = "lab_report"`; it yields a bench-level `TestResult@2` with the full `---custody` record (`T50301 custody_missing`, [11. Testing](../11_testing/README.md): `operator`, `instruments`, `board_serial`, `tool_version`, `signed_by`) plus `report_hash`, the `sha256` of the raw report bytes; the signature verifies over those raw bytes with a key listed under the manifest class `labs` (distinct from `operators`: an operator key signs bench runs and never makes an imported report `measured`, [10. Tools](../10_tools/README.md)); and the pinned parser is re-run over the raw bytes at check and yields the same carry. It then follows every measured rule (`R00810 signature_invalid` on a bad signature, unsigned refused at release). Without that signature the same report is `attested(<tool>, <version>)`. A lab-report bench-level `TestResult@2` has no procedure, image or run of its own: it carries `procedure_hash: none(lab_report)` and never closes a `requires: tests [bench]` entry ([11. Testing](../11_testing/README.md)); named as `evidence` on a hard-limit row it is review evidence only ([2.4.3](../02_boundaries/2_4_interface_catalogue.md)). A live bench instrument with a driver goes through `lithos bench run --drivers`, not through an adapter; only its exported report file does.

```text
# lithos.toml
[adapters.vivado_timing]
tool = "vivado"
version = "2025.1"
binary = "sha256:7c0e..."
parser = "sha256:91ab..."
data = ["sha256:3d5f..."]  # the device database the run reads
request = { netlist = "--netlist", constraints = "--xdc" }
carry = "impl_result"
fields = { "WNS" = "slack.setup", "WHS" = "slack.hold" }
max_posture = "attested(vivado, 2025.1)"
```

| Report | Carry kind | Posture it can reach |
|---|---|---|
| vendor timing or place-and-route (Vivado, Quartus) | `impl_result` ([galena 6.9](../../galena/6_9_build_report_and_ledger.md)) | `attested(..)` only; the galena slack checker checks consistency over the report and does not lift posture (a closed vendor flow enters through a user-registered adapter, never a producer) |
| layout DRC or ERC from an external layout tool | `layout_check` ([cuprite 7.14](../../cuprite/7_14_pcb_intent_layout.md)) | `attested(..)` |
| static analyser verdict (coding standard, data-flow) | a verdict over the artifact it read: `evidence` named on a `require`, grade `estimated`; never a test and never a test level | `attested(..)` |
| EMC, safety or environmental lab report; certifier attestation | a bench-level `TestResult@2` ([11. Testing](../11_testing/README.md)) | `measured` from a `lab_report` adapter whose raw report bytes are signed by a `labs` key, with full custody and `report_hash`, else `attested(..)` |
