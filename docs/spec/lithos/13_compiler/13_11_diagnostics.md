Up: [13. Compiler architecture](README.md) | Prev: [13.10 Determinism, incremental work and caching](13_10_determinism_and_caching.md) | Next: [13.12 Decisions applied](13_12_decisions_applied.md)

# 13.11 Diagnostics: format and where codes come from

Status: current

## Code shapes by origin

| Code shape | Raised by | Stage digit | Registered in |
|---|---|---|---|
| `R0ffnn` | regolith carry and profile acceptance | 0 | [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md) (`R00801 format_version_unsupported` to `R00814 carry_schema_invalid`) |
| `R1ffnn` | regolith lexer and the shared grammar | 1 | [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md) (`R10101 lexical_invalid`, `R10102 reserved_word_as_name`, `R10103 unit_bare_si_prefix` to `R10107 line_end_or_tab_noncanonical`, `R10201 syntax_unexpected` to `R10212 keyword_near_miss`, `R10317 bracket_as_interval` to `R10321 sugar_core_spelling_refused`) |
| `R2ffnn` | regolith type spine, uncertainty, obligation and scenario checks, and the `use`, ledger and release checks | 2 | [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md); the `R263nn` series continues by CANON K30 rule 4 |
| `Q`, `G`, `C`, `H`, `F` with stage 0 to 9 | the product's front end and domain IRs | the product's stage table (13.2) | the product's diagnostics section ([quartzite s32](../../quartzite/06_diagnostics/s32_error_codes/00_intro_and_rules.md), [galena 6.13](../../galena/6_13_diagnostics.md), [cuprite 7.18](../../cuprite/7_18_diagnostics.md), [hematite 14](../../hematite/HEMATITE_SPEC_part2.md), [fluorite 7](../../fluorite/FLUORITE_SPEC_part2.md)) |
| `T` | the testing range, raised by `lithos test`, lithos-sim and the bench ledger rather than a product compiler, except the commit and timing family `T202nn`, raised by the compiler that owns the commit point (CANON K6a; 13.2, Exceptions) | the `T` codes of [lithos 11](../11_testing/README.md) (stages 1, 2 and 5) | [lithos 11](../11_testing/README.md) |
| `M`, `P` | `M`: the `lithos` tools and magnetite; `P`: producers (feldspar packs) | 0 | [lithos 10](../10_tools/README.md) |
| `A` | reserved for calcite | none | [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md) |
| `unproved: <what>` | the claim IR | none | not a code ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)); `<what>` is a closed reason word |

Where an `R263nn` code is raised: the join-only codes (`R26205 carry_cycle`, `R26337 computed_from_missing`, `R26301 export_unproved` to `R26309 proof_proposition_mismatch`, `R26310 proof_stale`, and `R26204 proof_hand_written`, in every mode) are raised by `lithos check`; the others are raised wherever their kernel function is called, inside a compiler or a tool (CANON K7: `R26332 fit_unpinned` at a read site, `R26333 plant_edit_same_fit` at publish; `R26338 dynamics_hand_unlinked`, `R26339 dynamics_algebraic_loop`, `R26340 sym_fuel_exceeded` from `regolith-sym`; `R26331 fit_serials_short`, `R26330 narrow_not_enclosed` from `lithos identify`; `R26341 ledger_not_released`, `R26311 release_image_mismatch` from a release build). The product codes a product owns and the kernel emits are the CANON K3 absence codes; the codes one product owns and another emits are listed in CANON K3 and K69.

| Rule | Statement |
|---|---|
| Stage digit | a code's digit names the stage where its information first exists; it is raised there (CANON K30 rule 1), except for the exceptions to digit = raising stage listed in 13.2 |
| One printer | every code prints `CODE slug` with its registered text template and fix-it ([lithos 3.2](../03_syntax/3_2_lexical_grammar.md)); the level of a waivable code is `off`, `report` or `error` by policy, never `warn`; a code that is not waivable is always `error`, except the two fixed-`report` codes of Shared stage 1 and 2 codes, below |
| Waivable by slug | a waivable code is suppressed only by one `Waiver` naming its slug; a `hard_limit` refusal cannot be waived ([lithos 4.11](../04_regolith/4_11_diagnostic_registry.md)) |
| Kernel codes keep `R` | a product front end raising a kernel check prints the kernel's `R` code, so one fact has one code in every language; quartzite keeps a `Q` code only where the check is quartzite-specific, and for a waiver's missing `expires:` or reason (`Q10211 waiver_expires_missing`, on a `relax` `Q17204 cal_relaxation_unexpired`, `Q10207 waiver_because_missing`, lithos 4.6) |
| Codes are checks | a registered code names a closed-form check run at compile time; a failed check prints a diagnostic and makes no ledger row. Ledger rows come only from `require`, `expect`, export and keyworded rows ([lithos 4.6](../04_regolith/4_6_obligation_spine.md); decision N14-L317) |
| Stability | within one edition a code is stable and means one thing; a number is never reused for another meaning within the 0.x line; one error mode, one code (CANON K30 rule 8) |

## The format

Text (decision U-D14):

```text
R25201 dimensionless_literal: a bare literal `4700` where a resistance is required
  --> board/src/sensor.cup:41:12
  = fix: 4700ohm
  = note: <optional note lines>
```

JSON, one object per line on the record stream (13.8) or under `--format json`:

```json
{"v":1,"code":"R25201","slug":"dimensionless_literal","severity":"error","span":{"file":"board/src/sensor.cup","line":41,"col":12,"end_line":41,"end_col":16},"message":"..","fixit":{"text":"4700ohm","replace":{"line":41,"col":12,"end_line":41,"end_col":16,"with":"4700ohm"}},"emitter":"kernel(type_spine)","subject":null,"witness":{},"notes":[]}
```

and the summary object, one per run (the field lists of both objects are [lithos 10.1](../10_tools/10_1_lithos_cli.md), Exit codes and machine output; this section restates them and on a difference 10.1 is the rule, decision N14-L200):

```json
{"v":1,"summary":true,"verb":"check","selector":null,"counts":{"error":0,"report":0,"proved":0,"graded":0,"unproved":0,"open_obligations":0},"exit":0}
```

Severity is `off`, `report` or `error`, never `warn`. A fix-it is machine-applicable when `replace` is present; `lithos fmt` applies exactly the retired-spelling fix-its. `lithos explain <code | slug>` prints the registered template, the fix-it template and the code's conformance card, which is installed with the toolchain (decision U-D62).

## Shared stage 1 and 2 codes

Stages 1 and 2 of the shared pipeline can fail in ways [lithos 3](../03_syntax/README.md) calls errors. These codes are registered in [lithos 4.11](../04_regolith/4_11_diagnostic_registry.md), and none is waivable, so policy cannot lower any of them below `error`, except the two codes registered at the fixed level `report` (`R10107 line_end_or_tab_noncanonical`, `R25415 interval_half_open_quantity`, decision N14-M199), which are not waivable and never refuse. A quantity in an inline doc code span is type-checked at stage 2 against the documented item's dimension and fails as the ordinary spine refusal `R25301 kind_mismatch` (decision Q286, 13.5); it is not a lexical error. Fenced examples become test items separately (13.4). The word-class check runs at lowering, from the keyword tables the products register (13.1, 13.4).

| Code | Slug | Fires on | Source rule |
|---|---|---|---|
| `R10101` | `lexical_invalid` | a token the lexical rules refuse: a byte outside the lexical table (lithos 3.2, Encoding), a decimal with a leading zero before another digit (`007`; `0.5` and `0.0` are legal), a decimal of four or five digits with a leading zero outside a `size` position, a date outside an `@` pin, a string the 3.2 Strings row refuses, a decimal with no digit before its point (`.5`; decision N14-L728) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10102` | `reserved_word_as_name` | one of the 14 G words or the five expression words `orelse`, `catch`, `try`, `else`, `within` in a name position, or a PEG control or expression terminal (`if match for while return break continue select`) used as a name in value position (decision N14-L226); there is no raw-identifier escape in v0; a quartzite source file is an implicit module, so `module` is not a G word and is unreserved there (quartzite s02, decision Q51); in galena and cuprite it is an R item head | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10103` | `unit_bare_si_prefix` | a number with a bare SI prefix and no unit (`100k`, `4u7`) outside an importer slot | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10104` | `unit_compound_suffix` | a compound unit written as a bare suffix (`0.5L/s`, `400mm^2`) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10105` | `literal_prefix_case_confusable` | two literals in one file with the same number and the same unit symbol that differ only in the case of the prefix (`1mV` beside `1MV`); literals whose numbers differ (`1Mohm` beside `100mohm`) are not confusable | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10106` | `name_case_invalid` | a declared value name that is not `[a-z][a-z0-9_]*`, a declared type name that is not capitalized or a registered builtin, or a name with a leading `_` | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10107` | `line_end_or_tab_noncanonical` | a CR before LF or a TAB outside strings, reported once per file; fixed level `report`, never refuses; fix-it `lithos fmt` | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10201` | `syntax_unexpected` | a token the registered grammar does not allow, including a doc comment attached to no item; the CST error node | [lithos 3.3](../03_syntax/3_3_declaration_grammar.md) |
| `R10202` | `directive_unknown` | a directive name registered by no language in scope | [lithos 3.2.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10203` | `directive_target_invalid` | a known directive on a target it does not declare | [lithos 3.2.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10204` | `keyword_foreign` | an item head registered by another product at item start | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10205` | `precedence_undefined_between_groups` | two operators of unrelated precedence groups with no parentheses (`a and b or c`, `a & b == c`); a bitwise chain of two operator kinds (`a | b & c`) is `R10201 syntax_unexpected` (one operator kind per chain, grammar `bitwise`) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10206` | `comparison_chained` | a chained comparison (`a < b < c`) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10207` | `operator_whitespace_asymmetric` | a binary operator with trivia on one side only (`a* b`, `a -b`) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10208` | `unit_type_parens` | `()` in a type or value position (`-> ()`, `?()`, `push(())`) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10209` | `elab_list_empty` | an empty elaboration list `#()` | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10210` | `argument_positional_after_named` | a positional argument, or a spread, after a named argument | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10211` | `terminator_mismatch` | an entry closed by `,` where rule T wants `;`, or the reverse | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10212` | `keyword_near_miss` | an unregistered word in a head or clause position that the registry's `near_miss` column lists for a registered word, or that is within one edit (two for words over six letters) of one (grammar.ebnf.md, Refusals step 4) | [lithos 3.2](../03_syntax/3_2_lexical_grammar.md) |
| `R10317` | `bracket_as_interval` | a `[a, b]` list in an interval position; fix-it `a..=b` | [lithos 3.4](../03_syntax/3_4_quantities.md) |
| `R10318` | `retired_distribution_word` | the retired `gauss(..)` spelling; fix-it `norm(..)` | [lithos 4.4](../04_regolith/4_4_affine_engine_and_two_bounds.md) |
| `R10319` | `proto_layer_foreign` | a proto layer written outside its owner's language | [lithos 4.9](../04_regolith/4_9_kernel_libraries.md) |
| `R10320` | `wave_lanes_ragged` | a wave literal whose lanes differ in length | [lithos 4.9](../04_regolith/4_9_kernel_libraries.md) |
| `R10321` | `sugar_core_spelling_refused` | the core spelling of a fact where a registered sugar has exclusive territory | [lithos 3.1](../03_syntax/3_1_principles.md) |
| `R20201` | `name_unresolved` | a name that resolves to no item in scope (the module, its imports and the std prelude), in every language, including a doc symbol link that does not resolve; a `use` subject is `R26003 subject_unresolved`; an `evidence` name that is neither a test of the unit nor a binding in scope resolves `unproved: missing_evidence` ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)), never this code; in quartzite also `mode.<m>.entry` in an `on` or `ignore` item of a mode other than `m` (quartzite 20.6). A product front end prints this code, not one of its own | 13.5 |
| `R25415` | `interval_half_open_quantity` | `a..b` on a non-integer quantity; fixed level `report`, never refuses; fix-it `..=` (CANON K15) | [lithos 3.4](../03_syntax/3_4_quantities.md) |

## The editor surface, by tier

- **v0.** `lithos fmt`; `--format json` diagnostics with spans and machine-applicable fix-its (enough for any editor's problem matcher); `lithos explain <code | slug>`. No language server (decision U-D15).
- **v0.5.** One shared crate `regolith-lsp` over `regolith-syntax` and `regolith-tir` (diagnostics, go-to-definition, hover with the spine type and unit, fix-its), embedded by each product binary as `<prod> lsp`: one server per product binary (decision Q25). Its caches follow 13.10.
