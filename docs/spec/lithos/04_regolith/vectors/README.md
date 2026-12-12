# Kernel test vectors

Status: current

Up: [4.8 Carries](../4_8_carries.md)

The source of record of the kernel vectors (decision N14-L186). The conformance corpus holds byte
copies at the paths below; a difference between a copy and this directory is a corpus defect.

| File | Pins | Corpus copy |
|---|---|---|
| `vector_01.json` | CANON K8 `len_prefixed` and `hash` (body respelled in CN) | `conformance/lithos/hash/vector_01.json` |
| `vector_02_canonical.json` | CANON K8 CN accept and refuse lists; one carry text, its `canonical_body` and `hash` | `conformance/lithos/hash/vector_02_canonical.json` |
| `vector_k7_01.json` | CANON K7 semantic hash over the K7 Tag table (27 cases, `enc_hex` per case) | `conformance/lithos/hash/vector_k7_01.json` |
| `compare_vector_01.json` | 4.4 Comparison at `at wc` verdicts and witness values | `conformance/lithos/compare/vector_01.json` |
| `debt_vector_01.json` | CANON K35 swings, margins and debts | `conformance/lithos/debt/vector_01.json` |

Paths, dimension strings and kind names inside the K7 cases are resolved normaliser inputs, not
unit-table claims. All values are exact strings; the `approx` floats of the debt file are
informative only.
