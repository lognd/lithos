# ROWS-N-L: numerics, licence, hosts, part generators (lithos side), ticket ~X6J5VT2
Status: current

Package N-L, 2026-12-13. Edited: lithos 1.4, 1.5 (two rows), 1.6, 1.7, 4.2, 4.3, 4.7, 4.8, 4.10,
4.11, 4.12, 10.2, 10.3, 10.5, 13.10, 14.1, 14.7, 14.8, spec README. Not edited: DECISIONS,
CODES, GLOSSARY, registry/ (CANON, keywords, units), vectors, conformance. No gate script ran.
Sources: decisions_overnight.md (row ids in the last column), numerics_design.md (nd),
docs/notes/math_kernels.md (mk). Numbers N14-L386..N14-L398 were free in docs/spec and
docs/spec_review at the time of writing; the merge renumbers on a clash.

## 1. Decision rows (for DECISIONS.md)

| Row | Decision | Where applied | From |
|---|---|---|---|
| N14-L386 | Elementary members and typing. Members `tan`, `atan`, `atan2`, `asin`, `acos`, `x^(p/q)`, `root(x, n)` (amends N14-L362: `asin`, `acos` are members; `pow(x, y)` is respelled `x^(p/q)`). `tan`: angle -> dimensionless. `atan`, `asin`, `acos`: dimensionless -> angle. `atan2`: two values of one dimension and kind -> angle. A rational constant exponent takes any dimension (result `dim * p/q`); a band, run-time or pi-carrying exponent takes a dimensionless base only. A non-integer exponent needs `x >= 0` proved (`x > 0` for a negative exponent); odd roots of negatives only as `root(x, n)`, `n` odd. `sqrt(x)` is `x^(1/2)`. | 4.3, 4.7 | ND1, ND6 (rule), ND10, N6 |
| N14-L387 | Exact decision ladders for the added members (power tiers, cross-product angle tiers; margins of 30, 45, 60 degrees need no `atan`); caps are profile constants. Ladder exhaustion for the added members is `unproved: enclosure_limit` (`exact_cap` for the power tiers), not exit class 5; the six earlier members keep exit class 5. | 4.7, 4.11 | ND4, ND11 |
| N14-L388 | One affine family: min-range (4.7) for old and new members; `atan2` and a band exponent by composition. Quartzite s40.3 cites it (quartzite package). A Chebyshev form may return only as a profile bump replacing it everywhere. | 4.7, 4.10 | ND8 |
| N14-L389 | The added members and the constants `exact_pow_bits = 65536`, `special_angle_denominators = {1, 2, 3, 4, 6, 8, 12}` enter `regolith-profile 1` before its vectors freeze; no profile 2; earlier member vectors stay byte-identical. | 4.7 | ND9 |
| N14-L390 | Device elementary functions are first-party `std.math` laws by default. `fp_env.libm` becomes the `fp_env.elem` list, one row per called function with `impl` and `basis`; IEEE `sqrt` intrinsic only with the sourced profile fact `fpu.sqrt: ieee`; a target `libm` only by the foreign-code path, `assumed`; `periph`, `rom` reserved, v0.5, opt-in. | 4.2, 4.12 | L5, ND7, ND12 |
| N14-L391 | `std.math`, `std.linalg`, `std.dsp` member sections; rules for every law (first-party only, tables generated then proved, proved bound by fixed-split enclosure plus rounding sources, cost interval). Option D of mk 8 (law plus generic kernel). | 4.12 | N1, L2, ND13 (tables), N3/ND12 (cost line cited) |
| N14-L392 | An exhaustive on-target sweep of a non-law implementation is a `.shop_measured` package row keyed to part, silicon revision and ROM revision, grade `measured`, never `proved`, resting on A1b. `2^16` spaces swept at every bring-up; `2^32` on AVR and every `2^64` space sampled or `assumed`. | 4.12 | ND3 |
| N14-L393 | Kernel-derived A6 band for a linear stable recurrence is `proved(bound)`; nonlinear recurrences keep the authored band and `twin`. Not in v0 or v0.5. | 4.12 | N5 |
| N14-L394 | MIT-0 for everything that can land in a user image and for the `std` packages as files; amends N14-L345 and N14-L384 ("std sources stay MIT") for image-bound code only; compiler and kernel crates stay MIT. Not 0BSD, not MIT plus exception. New file `LICENSE-MIT-0`. | 14.7.1, 14.7.2, 10.5, README | Z5, L2, ND2 |
| N14-L395 | No toolchain archive member in a firmware image: freestanding link, first-party integer and soft-float helpers, stage 9 provenance map; a toolchain member fails the build; foreign-path objects are counted and reported. Replaces the `libgcc` exception of 14.7.1 item 4(b). The pinned C compiler stays an external user-installed process. | 14.7.1 | L3, L4, ND13 |
| N14-L396 | Numerics scope: `feldspar-opt` is its own pack, v0.5, first-party simplex over `regolith-solve`, exact certificate checker, no third-party solver; no JIT in v0 or v0.5; speed targets have a fixed form and no numbers until a baseline is measured; prior-art code only under the shipped list. | 10.3, 10.5, 14.7.1 | L13, L14, L16, N2 |
| N14-L397 | x86_64-windows is a v0 host for build, flash and `sim`, not gated, no bit identity, verdicts expected to agree. Amends CUT-L-4 (was: build target from toolchain 0.3). | 1.4, 1.5, 1.6, 1.7, 4.8, 10.2, 13.10, 14.1, 14.8, README | Z3 |
| N14-L398 | Part generators in v0, reading vendor files the user supplies (CubeMX XML, ATDF, SVD, BSDL, IBIS, pinout CSV); lithos ships none. Generated facets grade `authored`; a generated `.qzp` register skeleton is `assumed` until a human review mark. First-party v0 parts: STM32G4 (fixture part), one STM32G0, ATmega328P; kits `cuprite:kit.lattice.ecp5_evn@1`, `ice40up_brk@1`; RP2040 first on v0.5. Amends Q76 and CUT-L-3. | 1.5, 1.6, 1.7, README | Z1, S1, S2, L15 |

## 2. Codes (for CODES.md; C-2 allocates numbers)

| Need | Owner | Level | Note |
|---|---|---|---|
| toolchain archive member (or any non-compiler-emitted section or symbol) in the linked image | quartzite, stage 9 | error | 14.7.1 item 4a writes "code allocated by the registry wave"; the quartzite package may list the same need: allocate once |
| cost estimate exceeds budget (`estimate.hi > budget`) | quartzite | report, never an error | cited from 4.12 only as `qz explain kernel`; no lithos text names the code |
| added-member ladder exhausted where a value is needed outside a claim (a const position) | kernel | OPEN | N14-L387 fixes only the claim case (`unproved: enclosure_limit`). 4.7 says "returns no pair"; the refusal code for a non-claim position is not decided. Candidates: reuse the language's not-constant refusal, or a new R254xx |

No new R code was needed for typing or domains: `R25301 kind_mismatch`, `R25414 operand_outside_domain`, `T50805 lowering_field_missing` are reused.

New `unproved:` reason words (4.11 table rows added; 2.4.3 closed list and CANON need them):
`enclosure_limit`, `exact_cap`.

## 3. Keywords, function names, record words (for keywords.tsv, GLOSSARY)

| Word | Class | Home |
|---|---|---|
| `tan`, `atan`, `asin`, `acos` (`atan2` exists) | elementary function names | 4.3, 4.7, 4.12 |
| `root` | function `root(x, n)` | 4.3, 4.7 |
| `x^(p/q)` | operator form: rational constant exponent (grammar check owed: does `^` accept a parenthesised rational and a decimal literal such as `1.6` today, grammar.ebnf.md) | 4.3 |
| `elem`, `impl`, `law`, `intrinsic`, `libm`, `periph`, `rom`, `basis`, `bound`, `domain` | `fp_env.elem` row fields and values (`LoweringManifest@1`) | 4.2 |
| `fpu.sqrt: ieee` | architecture profile fact | 4.2; quartzite owns the profile schema |
| `exact_pow_bits`, `special_angle_denominators` | profile v1 constants; the second NAME is the editor's (the decision gives the set, no name) | 4.7 |
| `ElemFn::{Tan, Atan, Asin, Acos, PowRat, Root}` | IC-BAND variants; editor's spelling, G0 item | 4.10 |
| `LICENSE-MIT-0` | file | 14.7.2 |

Retired: `pow(x, y)` as the 4.7 member name (N14-L362) -> `x^(p/q)`; quartzite's device `pow(x, 1/3)` spelling is the quartzite package's call. `fp_env.libm` as the whole record -> `fp_env.elem` (`libm: <id@hash>` stays as the short form of one `impl`).

## 4. For the registry and corpus waves (not done here)

- CANON K19, K9: `fp_env { .., libm }` -> `elem` list; derived A6 band (N14-L393); A6 row wording.
- 2.4.3: add `enclosure_limit`, `exact_cap` to the closed reason list (4.11 has them).
- Cut register: CUT-L-3 (part data), CUT-L-4 (Windows) move to v0; Q76 amended.
- lithos 11.5 line 93 and the 11.11 case `fp_env.libm` (`message_contains = ["esc.release", "fp_env.libm"]`) still spell the old field: respell with the corpus.
- 14.3 T11e done-line and `elementary_vector_01.json`, `affine_vector_01.json`: cases for the added members and forms; none exists, none is claimed.
- units.tsv / keywords: nothing changed here. C1 (`ddegF` -> `degR`) is not in this package; 4.3 still says `ddegF` waits for a row.
- 14.7.2 says the README `## Licence` section is quoted verbatim; README and that quote already differed before this package. One of them should become the source.
- lithos 10.1 `<config>` directory names Linux and macOS only; the Windows path is not stated anywhere.
- 14.7.1 engine row and 10.3 still describe Verilator as a product engine (L6, L7, L8, L10, L11 are B-L2/B-G/B-H rows, not applied here).
- 1.6 "in, as checked design source" still has `extern "C"` at v0.5; Z2 (C, asm in v0, `assumed`) is the quartzite package's and 1.6 follows it.

## 5. Premises checked, and what stays unverified

Checked by reading: 4.7 before the edit already had N14-L362 (`tan`, `atan`, `atan2`, `pow`), with
`atan` "exact at 0 only" (now also `+-1`, since `pi/4` is an exact value of the number model) and
`asin`/`acos` not inline (reversed by ND10). 14.7.1 already had N14-L383..L385 and a `libgcc`
exception (removed by ND13). 4.12 had the three packages with "listings not written".
Checked by algebra here: `tan(pi/8) = sqrt(2) - 1`, `tan(3pi/8) = sqrt(2) + 1`,
`tan(pi/12) = 2 - sqrt(3)`, `tan(5pi/12) = 2 + sqrt(3)`; the direction of each power-claim
inequality; the least-slope end of each min-range form.
Editor's completions (overrule freely): A3 needs `d <= pi/2` (added); the Windows promise excludes
the release recipe (Z3 lists build, flash, sim only); the "Never" importer cell now reads
"from a design file" so that vendor-file generators are not forbidden by it; `asin`/`acos` exact
points are only those of their `atan2` definition (`x` in `{0, 1, -1}`), so `asin(1/2)` is an
adjacent pair, not the point `pi/6` (adding the Niven inverse points would be a further row).

NOT verified: the Niven citation (book and chapter from memory; the corollary number is not
given); the MIT-0 text (14.7.2 defers the text to the publisher and says so); IEEE 754 and Arm
FPU conformance behind `fpu.sqrt: ieee` (the fact needs a `source` in the profile); every cycle
count; licences of GCC, clang, libgcc, compiler-rt, newlib, CMSIS; part numbers, kit names
beyond their presence in cuprite 7.3b and galena 6.0/6.15; that `cup facet new --from` is the
spelling cuprite 7.3b ends with (taken from PLAN O1; the cuprite package owns it); the STM32G0
part is unnamed. mk supports only the member NAMES listed in 4.12; no law text, polynomial
degree, split count or table size is specified anywhere, and 4.12 says so.
