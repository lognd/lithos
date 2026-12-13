# Kernel test vectors

Status: current

Up: [4.8 Carries](../4_8_carries.md)

The source of record of the kernel vectors (decisions N14-L186, N14-L191 to N14-L193). The conformance corpus holds byte
copies at the paths below; a difference between a copy and this directory is a corpus defect.

| File | Pins | Corpus copy |
|---|---|---|
| `vector_01.json` | CANON K8 `len_prefixed` and `hash` (body respelled in CN) | `conformance/lithos/hash/vector_01.json` |
| `vector_02_canonical.json` | CANON K8 CN accept and refuse lists; one carry text, its `canonical_body` and `hash` | `conformance/lithos/hash/vector_02_canonical.json` |
| `vector_k7_01.json` | CANON K7 semantic hash over the K7 Tag table (27 cases, `enc_hex` per case) | `conformance/lithos/hash/vector_k7_01.json` |
| `compare_vector_01.json` | 4.4 Comparison at `at wc` verdicts and witness values | `conformance/lithos/compare/vector_01.json` |
| `debt_vector_01.json` | CANON K35 swings, margins and debts | `conformance/lithos/debt/vector_01.json` |
| `elementary_vector_01.json` | 4.7 elementary enclosures (`pi`, `ln(100)`, `exp(1)`, `sqrt` rows; `exp(1)` and `ln(100)` rechecked by an exact series; ticket ~2GJAT8A added `sin`, `cos`, `exp(-1)`, a negative value, the Niven points and the pi-power square, each with how it was computed) | `conformance/lithos/numeric/elementary_vector_01.json` |
| `affine_vector_01.json` | 4.7 affine forms with inputs and exact outputs (`*`, `1/x`, `sqrt`, `exp`, `ln`, `sin`, an even power straddling zero), v2 | `conformance/lithos/numeric/affine_vector_01.json` |
| `rng_vector_01.json` | 4.9 Philox4x32-10 known answers (`philox_kat`, Random123), stream derivation, first words, variates | `conformance/lithos/numeric/rng_vector_01.json` |
| `composite_vector_01.json` | CANON K8 composite hash part lists (six cases; inputs are stand-in hashes) | `conformance/lithos/hash/composite_vector_01.json` |
| `producer_decimal_vector_01.json` | 4.2 producer decimals: point form against enclosure-end form of one binary64 value | `conformance/lithos/numeric/producer_decimal_vector_01.json` (to be copied) |
| `slice_helpers_vector_01.json` | 14.5.4 `svm`, `clarke_park`, `inv_park` real-number references | `conformance/lithos/slice_bldc/_fixtures/helpers_vector_01.json` |

Paths, dimension strings and kind names inside the K7 cases are resolved normaliser inputs, not
unit-table claims. All values are exact strings; the `approx` floats of the debt file are
informative only.

The vectors added or changed by ticket ~2GJAT8A, and how each was computed, are listed in
[spec_review/2GJAT8A/ROWS.md](../../../../spec_review/2GJAT8A/ROWS.md).
