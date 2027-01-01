Up: [3. One syntax](README.md) | Prev: [3.7 Per-language idioms](3_7_per_language_idioms.md) | Next: [3.A Retired spellings](3_a_retired_spellings.md)

# 3.8 Decisions applied

Status: current

Every item of the shared syntax is decided. The decisions this chapter applies are listed below with their register ids ([DECISIONS](../../DECISIONS.md)); the CANON rows they rest on are cited. The rename sweep of the register (old -> new spellings) is applied throughout and listed in [3.A](3_a_retired_spellings.md).

| id | decision | rationale |
|---|---|---|
| Q20, U-D67 | `lithos fmt` drops a `;` written after the `}` that closes a declaration body; the `;` is accepted on input | the declaration is complete at `}`; one canonical form |
| Q78 | a bare `.nominal` in a proof position is refused, `R25413 nominal_in_proof`, with the fix-it `.wc.lo`/`.wc.hi` or `at rss(k sigma)` | a nominal proves nothing about built parts |
| Q92, Q446 | the first example of 3.4 is a complete quartzite source file of a workspace, read by `lithos check` (or `qz check`) | a learner can run the three lines as written |
| Q138 | `std.uart` names its byte-stream faces `recv` and `send` and synchronizes `rx` itself (galena 6.11) | `rx`/`tx` collided with the pin ports of the same `inst` |
| Q204 | in a claim position a comparison with a `Band` or interval operand holds at every point of the operand's interval (`.wc` under `at wc`, `.stat(k sigma)` under `at rss`); `==`/`!=` with an interval operand and any band used as a number outside a claim position are `R25403 interval_as_number` | the examples of every product compare bands directly (`uart.baud_error.wc <= 2%`, `v3v3.i_load <= u1.out.i_max`); every-point semantics is the sound reading |
| Q222 | a sensor's static error band is the quartzite `.err` band of quartzite 12.1 | one defined error model, no illustrative accessor |
| Q335, U-D61 | a `.view` sidecar is a regenerated file, not a carry: no lock line, never a subject, hash recomputed; one line per value `<path> \| <value> \| <est, impl, meas or op> \| <row id>`; a differing sidecar is `M00103 view_hand_edited` | a view reads and never feeds a proof |
| Q460 | no incumbent-tool migration appendix in this chapter; 3.A lists retired lithos spellings only, and each product specification carries its own from-tool tables | a table about another tool belongs with the product that replaces it |
| Q511 | bit operators take bit types only (galena `bits<w>`, `u<w>`; quartzite unsigned integers, `flags`, `levels<N>`), never `bool`; exact operators `+! -! *!` are compile-time obligations refused unless provably representable | quartzite 2.0 rule 10 and 9.1 already fix both; the family adopts them |
| Q515 | a `unit` declaration is an alias at module scope over `regolith::units`; a name that collides with a table symbol or another alias in scope is refused with `R25315 unit_alias_collision` (CANON K13) | one unit table (CANON K22) |
| Q545 | the temperature factor of a compound unit is the delta kind, `K` and `degC` alike; `W / [W/K]` yields `ddegC`; inside a compound the one spelling is `K` and `fmt` rewrites `degC` or `ddegC` there (superseded in part by N14-S8; the spelling `ddegC` is retired by N14-L365, N14-L371: the result is a `K` difference) | every thermal conductance in the family is `[W/K]` or `[W/(m*K)]`, and a computed rise must add to an absolute temperature |
| Q605 | the verb `rebase` is `rebind`; the origin word is `rebound` | "rebase" reads as a version-control operation |
| U-D8 | one semantic-hash normaliser over the AST of this chapter (`regolith_syntax::semantic_hash`, CANON K7), versioned in the numeric profile header | one hash for `body_hash`, `term_hash`, `expr_hash` and `bounds.when` |
| U-D11 | hash names: `hash` (ledger identity), `request_hash`, `self_hash`; `body_hash` only as the K7 semantic hash | one name per identity |
| U-D16 | products register keyword tables and body grammars at kernel build time; a keyword that collides with a G word is a build failure; one word registered by two products as heads with different meanings is legal only with a row in the 3.A homonym table or in the generated homonym section of keywords.md (N14-S13) | a shared word is a kernel word by definition; heads are reserved per product file |
| U-D45 | `proof_ref := ident \| proof_id`, `proof_id := field_path` (CANON K34) | a proof is cited by bare name from its own unit and by full id from any other |
| U-D64 | decision markers are stripped from specification text; an id survives only beside the rule it decides | readability |
| CH3-D1 | a product may reserve further words in every position of its own files (quartzite's reserved words); such a word is an ordinary name in another product's files (superseded by N14-S19: there is no product-wide reserved set; only the 18 words are reserved in every position) | reconciles the quartzite reserved-word table with the three shared word classes |
| CH3-D2 | `source <locator>` and `source(<locator>)` are one clause; the parenthesized form is the CANON K34 term form and is accepted wherever `source` is; `fmt` writes `source <locator>` without parentheses, except inside a CANON K34 term, where the parenthesized form is the text | both spellings occur in the product specifications with one meaning |
| CH3-D3 | a material allowable is written `<value> basis .a_basis \| .b_basis \| .s_basis \| .min_spec` (hematite 13.1) | the owner's spelling; one basis vocabulary |
| CH3-D4 | the board's `ambient` band is not a carry; it reaches fluorite inlined in every `temp_assumed` row as `bounds.ambient` | CANON K61 |
| CH3-D5 | authored facts another product reads (`Interface@1`, `MechIntent@1`, `BoardMech@1`) are `value` carries with `computed_from: []`; `intent` is reserved for `Obligation@1` rows and authored `Plant@1` | CANON K8 roles; decision U-D44 |

Up: [3. One syntax](README.md) | Prev: [3.7 Per-language idioms](3_7_per_language_idioms.md) | Next: [3.A Retired spellings](3_a_retired_spellings.md)
