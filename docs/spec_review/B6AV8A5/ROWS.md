# Ticket ~B6AV8A5: spec gaps found by the Rust implementers

Status: current

One decision row covers this ticket: N14-L262 ([DECISIONS.md](../../spec/DECISIONS.md#nov14-kernel-decisions-n14-l)). One CODES meaning changed: `M00118 store_hash_mismatch` now also covers a length that differs from `BlobRef.bytes`.

| Gap | Outcome | Where |
|---|---|---|
| no `ddegF` row | fixed: added `ddegF`, exactly 5/9 K, kind `temperature_delta`; there is no absolute Fahrenheit unit | units.tsv, units.toml, 4.3 |
| `K` kind is temperature by the rule, but vector_k7_01 says `temperature_absolute` | fixed: the kind-name rule (units.tsv kind words joined by `_`), and the `K` row now reads `temperature absolute` | 4.3, units.tsv |
| no kind name for compound units | open: this is a 4.3 kind-lattice policy (`V*A` against `W`, `N*m` torque vs energy) | -- |
| `support` vs postfix `@` | fixed: after a band, `@` needs a range (`support` production) | grammar.ebnf.md |
| spread vs range for `..x` | fixed: in an argument list `..x` is a spread and `..=x` a range; an exclusive open-start range is parenthesised; `parg` gains `!"="` | grammar.ebnf.md rule 6 |
| no per-language directive registry | fixed: a closed table in 3.2.2. Left open: `Q10401 attribute_unknown` vs `R10202 directive_unknown` in quartzite files | 3.2.2 |
| fluorite `flownet` has no body kind | fixed: `flownet` and `thermal` are `statements`; the fluorite cards' `Gas { .. }` becomes `Gas(..)` (2 cases) | keywords.tsv, fluorite CARDS |
| `Uri`, BlobRef bytes mismatch, `GcPlan` | fixed: `Uri`, `StoreError` and `GcPlan` are defined; a length mismatch is M00118; `GcReport` is shaped | 4.10 IC-STORE, 14.4, CODES, 4.11, 10.1 |
| time `before` range; events, masks, waveform records | fixed: `before` takes `width`; `Event`, `Window`, `Mask`, `Hold` and `Waveform` are added | 4.10 IC-TIME |
| 14.2.2 layers vs IC-RNG | fixed: `regolith-rng` depends on `num, hash` and stays in layer L2 | 14.2.2 |

The test `regolith-syntax` `semantic_hash` had a KNOWN_GAPS list. It is now empty: `9ddegF`, `1ddegF` and `298.15K` pass.
