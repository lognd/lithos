Up: [4. regolith](README.md) | Prev: [4.10 Module inventory](4_10_module_inventory.md) | Next: [4.12 `std.control` specification](4_12_std_control.md)

# 4.11 The diagnostic registry

Status: current

Every refusal in the family is a registered code. The kernel owns the registry (crate `regolith-diag`, IC-DIAG, 4.10); each product publishes its own block in its specification, and the registry data is one TOML file per code letter, merged at kernel build (a duplicate code or slug is a build failure). The complete list of final codes, one line each with slug, meaning, tier, defining section and case path, is `CODES.md` at the top of the handoff (the stage is the first digit; the emitter is a field of the registry row).

**Format.** A code is `<P><s><ff><nn>`: a product letter, a stage digit, two family digits and two sequence digits. `R25411 ksigma_on_asymmetric` is regolith, stage 2, family 54, sequence 11. A code is always printed with its slug (`R25411 ksigma_on_asymmetric`), never bare.

| Letter | Owner |
|---|---|
| `R` | regolith kernel: type spine, numerics, carries, use checks, ledger, acceptance, relations, scenario core |
| `Q` | quartzite ([spec](../../quartzite/README.md)) |
| `G` | galena ([spec](../../galena/README.md)) |
| `C` | cuprite ([spec](../../cuprite/README.md)) |
| `H` | hematite ([spec](../../hematite/README.md)) |
| `F` | fluorite ([spec](../../fluorite/README.md)) |
| `T` | testing: the `test` grammar, test levels, custody, co-simulation, calibration ([11. Testing](../11_testing/README.md)) |
| `M` | the `lithos` CLI and magnetite ([10. Tools](../10_tools/README.md)) |
| `P` | producers (feldspar and adapters, [10. Tools](../10_tools/README.md)) |
| `A` | calcite (reserved) |

| Stage | Meaning |
|---|---|
| 0 | facts, profiles, carry acceptance |
| 1 | syntax, word classes, retired spellings |
| 2 | types |
| 3 to 9 | product-defined; each product specification publishes its stage table (quartzite s29 and s32; galena uses 3 for domains and resets, 4 for control and match, 5 for structural timing, 6 for claims, depth and memories, 7 for refinement, intent and memory map, 8 for the implementation result, 9 for the target; cuprite, hematite, fluorite and testing domain rules are stage 5) |

**The stage digit is where the information exists, not when the check runs.** A front end parses the `use` header (stage 1 work) before it knows which carries to load, and a stage 0 fact such as a carry hash is computed before any stage 1 tree exists; the digit still names the earliest stage whose information decides the check ([13. Compiler](../13_compiler/README.md); quartzite's table lists stages in digit order, not run order). In particular `R26004 carry_hand_edited` and `R26005 carry_stale` on an import depend only on carry hashes, which stage 0 computes, but they are numbered stage 2 because they are checks 4 and 5 of a `use` ([2.4.6](../02_boundaries/2_4_interface_catalogue.md)) and are raised where the `use` binding is typed. A compiler computes freshness for every `use` before any other stage 2 work so that one message names every stale import, and the numbers are kept as registered (a compiler-formed request: where it is formed, 4.8).

Every product block uses the same five-digit width; hematite is `H5ffnn`; testing uses `T1ffnn`, `T2ffnn` and `T5ffnn` (stages 1, 2 and 5).

**Numbering.** Codes follow CANON K30: within one edition a code is stable and means one thing; between editions a code may be renumbered or split, recorded in that edition's code table, and `lithos explain <old>` prints the new code for one edition; a number is never reused for another meaning within the 0.x line; one fix rule per code (decision N14-L358, rewording K30 rule 7): a code may take an argument from a closed table (the reason word of an `unproved` outcome, a cut-table row id, a 3.A retired-spelling row id, a row kind) when every value of the argument has the same fix rule, and two findings with different fix rules never share a code; a slug is the stable name a waiver cites, and a slug rename is a retired spelling with a fix-it for one edition (decision U-D33). A new kernel code takes the next sequence number in the family whose title covers it (K30 rule 2).

**Entries.** Each code has a number, a unique `snake_case` slug, a stage, a message template, a fix-it template, a waivable flag (per code; a row whose `hard_limit` flag is true takes no waiver whatever the flag says, 2.4.3), an emitter role, an owner product, a card id and the edition it entered (IC-DIAG `Row`); a row that states no emitter takes the family default of lithos 11.11 (`expect.toml`, `emitter`). The template and fix-it live in the registry; specification tables list code, slug and section. In the rows below, template and fix-it share one quoted string for readability: the closing instruction ("Rename it ..", "Write the unit ..") is the fix-it, and a `Nearest:` list is a note, neither message nor change; the registry stores them as two fields, and the printer renders the message in sentence case with a closing period and the fix-it on its own `= fix:` line (decision Q506). Every registered code has a template before it ships (decision Q99), and every code has a conformance fixture (decision U-D26).

**Levels.** Each waivable code has a level, `off`, `report` (recorded in the build report and printed; it does not fail the build and is never a warning to be cleared) or `error`, set by policy; a code that is not waivable is always `error`, and policy cannot lower it; a third class, fixed `report`, holds the codes that are always `report` and not waivable, which policy can neither lower nor raise (`R10107 line_end_or_tab_noncanonical`, `R25415 range_end_open`; their CODES rows say "fixed `report`; not waivable"; decision N14-L314) (a lowered level would be a waiver by another name). For the same reason, a policy line that lowers a waivable code below its `std.policy` level is one `Waiver` record per code: it takes `because:` and `expires:` like any waiver (`policy { lint.naming: off assumed(because: "..", expires: "..") }`), it is counted ([4.6](4_6_obligation_spine.md)), and a release that allows it lists it; the same rule covers a prover-limit switch such as a step bound (decision Q73). There is no uncounted level change; raising a level is free. A level line never lowers a finding on a row whose `hard_limit` flag is true (2.4.3): there the code stays `error` with the note `hard_limit`. A product may admit no level line for its codes (cuprite 7.18, where the only waiver is per site): such a line lowers nothing, every finding stays `error`, and the line is `R25905 waiver_unused`, its `<site>` the policy line (delete it; such a product takes a waiver only on the offending element).

**Slugs are the waiver names.** `#[allow(..)]`, `assume(..)` and `assumed(..)` name the slug (`rss_kink`, `domain_crossing`), never the number. `rss_kink` is the slug of `R25408 rss_kink` and is waivable; `R25407 rss_on_hard_limit` (the `hard_limit` case) and `R25416 stat_in_bound_position` have no waiver slug and cannot be waived. `hard_limit` is a schema marker, not a slug. Rule names such as cuprite E1 to E26, hematite M1 to M51 and ledger R1 to R3 are check names; the codes they emit are registry entries. A conformance case names the code and its slug the same way. An `unproved: <what>` row ([2.4.3](../02_boundaries/2_4_interface_catalogue.md)) has no code; its waiver slug is its reason word without its argument (`missing_fact`, `missing_evidence`, `mechanical`, `bounded`, `timeout`, `trace`, `bound`, `layout_tool`, or a rule name), and a rule name is the waiver slug only for that rule's own row. A row the reason table marks not waivable takes no waiver: `mechanical` on a cuprite barrier creepage or clearance row or a mains row is not a waiver slug in v0, and a waiver naming it there is `R25905 waiver_unused` (decision N14-C184).

## Templates and fix-its (decision N14-L14)

Every registry row has a message template and a fix-it; the registry build refuses an empty one (`tools/codes_lint.py`). A row of this chapter, of [lithos 10.1](../10_tools/10_1_lithos_cli.md), of [lithos 11](../11_testing/README.md) or of a product code table (quartzite s32, galena 6.13, cuprite 7.18, hematite 14.1, fluorite 7.1) that states no fix-it gets both by this rule (decision N14-L35), applied once by `tools/registry_fill.py` (run as `python3 -I`; deterministic; it writes the two fields into the letter's registry TOML and never overwrites an authored one):

- **Template.** `<site>: ` followed by the trigger clause of the row with its first article dropped and every backquoted placeholder (`<name>`, `<carry>`, `<what>`) kept as a field; a row that names no placeholder gets the fields `<site>` and, for a carry code, `<carry>`.
- **Fix-it.** The explicit text of the table below when the code is listed; otherwise the default of its family:

| Family | Codes | Default fix-it |
|---|---|---|
| carry format and integrity | `R008xx` | "re-derive the carry with the pinned toolchain (`lithos derive <carry>`, `lithos derive --relock <carry>` for a locked one); never edit a `.lart` file by hand" |
| lexical | `R101xx` | "write the token as lithos 3.2 states it: `<expected>` (only the bytes of the lexical table, lithos 3.2 Encoding; a literal brace in a string is `\{` or `\}`; no leading zero; one unit symbol or a bracketed compound; a value name in lower_snake case)" |
| syntax and word classes | `R102xx`, `R103xx` | "write `<expected>` here (lithos 3, the section the message names)" |
| names | `R201xx`, `R202xx`, `R203xx` | "declare `<name>`, or `use` the carry that exports it; nearest names: `<candidates>`" |
| literals, units, dimensions | `R252xx`, `R253xx` | "write the quantity with its unit and kind as `<expected>`" |
| bands and propagation | `R254xx` | "narrow `<operand>`, or state the bound the row lacks; `lithos why <row>` prints the contributing sources" |
| numerics, conversions, vectors, errors and cleanup | `R250xx`, `R251xx`, `R255xx`, `R256xx`, `R257xx`, `R258xx` | "write the explicit form `<expected>` the owning section states (the rounding mode, conversion, shape or error handler the message names)" |
| validity, expiry, waivers | `R259xx` | "renew, re-source or delete the dated item at `<site>` in one reviewed edit (`lithos show --expiring` lists them)" |
| use and boundary checks | `R260xx`, `R261xx` | "read the fact through the product the edge table routes it by (lithos 2.4.7), at the revision and case mapping the writer exports" |
| roles | `R262xx` | "an intent or proof carry is never read through `use`; read the owner's value carry, or state the claim and let the ledger join it" |
| ledger, release, relations, fits | `R263xx` | "run `lithos why <row>`; close the row in the product the message names, or site the waiver the message names" |
| scenario and RNG core | `R266xx` | "add the missing scenario field (`seed`, `duration`, `world`) to the test" |
| CLI, lock, store | `M001xx` | "run the local command the message names and commit the result" |
| producers and adapters | `P001xx`, `P002xx` | "pin, list or re-run the producer the message names (`lithos derive`, `lithos adapter pin`)" |
| test grammar | `T1xxxx`, `T2xxxx` | "apply the form the 11.2 or 11.4 row of this code names" |
| levels, bench, custody | `T5xxxx` | "run the step, sync or disposition the message names (`lithos bench ..`, `lithos sync`)" |
| product rows | any `Q`, `G`, `C`, `H` or `F` row without a fix-it | "write the accepted form stated in `<Sec>`" (the row's owning section, printed as a link; for a product table with no section column, the defining-section link of the code's `CODES.md` row) |

| Code | Fix-it |
|---|---|
| `R26001 no_edge` | "read the fact through the product the edge table (lithos 2.4.7) routes it by, or remove the `use`" |
| `R26003 subject_unresolved` | "name an existing subject; a carry that reads a `derived` binding before its first `derive` (4.8): run `lithos derive`; a prover named by `proved_by` is never this code" |
| `R26004 carry_hand_edited` | "restore the file from git and re-derive it; after a textual merge, run `lithos check` in a clone with the merge driver" |
| `R26201 intent_reads_use` | "an intent states an assumption: write its bound as a literal with `source`, never from a `use`d carry" |
| `R26202 product_reads_proof` | "remove the `use` of the proof; read the value carry or state a `require` the ledger joins" |
| `R26203 exporter_reads_own_value` | "read the source expression, not the exported carry" |
| `R26204 proof_hand_written` | "delete `<file>`; proofs are written only by `lithos check`, to the run cache" |
| `R26345 erasure_violated` | "a defect of the tool: report it with the case; the design needs no change" |
| `R26205 carry_cycle` | "make one carry on the loop an `intent`, or an authored value with `computed_from: []`" |
| `R26206 schedule_unsettled` | "one of `<carries>` is computed from another without saying so; add the `computed_from` entry so the cycle is reported, or break the feedback with an `intent`" |
| `R26207 carry_id_duplicate` | "the ids take `@<rev>` or the owner segment by CANON K1; rename one writer's subject" |
| `R26301 export_unproved` | "write `require <name>: .. proves <export>` in `<prover>`, or, until the prover exists, site `assume(no_prover, ..)` on the export and write `at assumed` on it" |
| `R26302 export_refuted_or_undergraded` | "fix the design the witness names, or lower the export's minimum with `at <grade>` if `<grade>` (cause `<cause>`) is acceptable; an inline row: raise the evidence or lower `[policy] min_grade`; a hard-limit row: no `at`, waiver or `evidence` carry admits it; close it inline at worst case over inputs no owner marks `simulated` (a `sim`- or `twin`-closed term or a traced load leaves it `simulated(..)`); its product names the route, and where it names none the row does not release (a hematite strength row: hematite 14.4)" |
| `R26303 proof_without_export` | "name an export that exists: `<nearest>`" |
| `R26306 unspecified_at_release` | "add the `refines` unit, or remove the spec" |
| `R26307 allocated_at_release` | "write the allocated share as a literal `+/-` value, then prove the row" |
| `R26308 sketch_at_release` | "replace `<cause>` by a picked part, a `+/-` tolerance, a sourced value or a pinned budget" |
| `R26309 proof_proposition_mismatch` | "prove the export's proposition as written (`<export text>`) or its stated lowering" |
| `R26310 proof_stale` | "a defect of `<prover>`: it read an input it did not record; report it against the toolchain with the case (exit class 3)" |
| `R26326 fit_escapes_envelope` | "the fit lies outside the row's `valid` box: fit inside it, or widen the box in source with a `source`" |
| `R26330 narrow_not_enclosed` | "the measurement refutes the band: correct the row with `corrects #fit=<n> because \"..\"` (lithos 4.4)" |
| `R26331 fit_serials_short` | "bench more serials, or set `envelope { min_serials: <k> }` on the release (printed in the record as a relaxation, CANON K17)" |
| `R26332 fit_unpinned` | "write `#fit=<n>` at the read site; the newest generation is `<n>`" |
| `R26335 rev_incoherent` | "name one `@<rev>` in every `use` of `<board>`" |
| `R26337 computed_from_missing` | "the writer must emit `computed_from` (empty for an authored literal); report against the toolchain if a compiler wrote the carry" |
| `R26346 correction_without_refutation` | "a `corrects` row needs a bench entry that refutes generation `<n>`; record the measurement first, or use `lithos identify`" |
| `R25301 kind_mismatch` | "convert explicitly (`<expr>.as(<kind>)`) or change the declared kind" |
| `R25407 rss_on_hard_limit` | "a `hard_limit` field is checked at `wc` only: remove `at rss(..)`" |
| `R25416 stat_in_bound_position` | "a bound needs the worst-case value: write `.wc`" |
| `R00814 carry_schema_invalid` | "the carry does not meet its schema: re-derive it with the pinned producer (`lithos derive <subject>`)" |
| `R25414 operand_outside_domain` | "narrow `<expr>` or write the guard `given <expr> > 0`" |
| `R25904 waiver_expired` | "`<site>` relies on `<slug>` (a waiver, an adoption or a seal), which expired on `<date>`: renew it in a reviewed edit or remove the need for it" |
| `R00803 kind_unregistered` | "use a registered kind (lithos 2.4.4), or update the toolchain that knows `<kind>`" |
| `R10319 proto_layer_foreign` | "state the layer in the `proto` that owns it" |
| `M00103 view_hand_edited` | "run `lithos view <file>` to regenerate the view; edit the source, not the view" |
| `M00109 lock_busy` | "another lithos process holds `lithos.lock.lck`; retry when it ends" |
| `M00115 carry_would_change` | "run `<command>` locally and commit `<carry>`" |
| `P00101 producer_input_unsupported` | "pass the producer an input kind it lists (`lithos explain <producer>`)" |
| `T50209 rev_netlist_changed` | "bump rev (bench records of the old revision do not carry over; `lithos impact` lists them)" |
| `T50303 bench_ledger_stale_index` | "run `lithos sync`, commit the new ledger-index line, re-run `check --release`" |

## Kernel entries

Every `R` code of edition 0.1. Section numbers in the trigger column are this chapter's unless linked.

| Code | Section and trigger |
|---|---|
| `R00801 format_version_unsupported` | a carry file whose format version is not one this kernel reads (4.8) |
| `R00802 header_order_invalid` | a header with a missing, repeated or out-of-order field (4.8) |
| `R00803 kind_unregistered` | a carry `kind` not in the kind registry of this kernel version (4.8) |
| `R00804 record_order_invalid` | records not in canonical sorted order, or a non-canonical text form (4.8) |
| `R00805 number_not_exact` | a record number that is not an exact decimal or rational (4.8) |
| `R00806 enclosure_malformed` | an `enclosure lo..=hi` with `lo > hi`, or one not rounded outward (4.8) |
| `R00807 profile_version_unsupported` | a header naming a numeric profile version this kernel does not carry (4.7, 4.8) |
| `R00808 producer_version_unpinned` | a header with a producer id but no exact producer version (4.8) |
| `R00809 origin_fields_missing` | an origin without its required field (`source`, `adopted_from`, `rebased_from`, `---custody`) (4.8) |
| `R00810 signature_invalid` | a `measured` carry whose `signed_by` key is absent from the manifest, whose signature does not verify, whose ledger `appended_at` (for an imported report under a `labs` key, its covered `signed_at`) lies outside the key's `valid` window, or whose kind the key's `signs` list does not name (4.8); covers every signed section, the `---custody` record of an adopted or sealed carry included (decision Q420); every diagnostic names one `cause` of `key_absent`, `signature_bad`, `outside_window`, `kind_not_signed`, `signed_at_absent`; an unsigned carry is `R00815 measured_unsigned`, not this row (decisions N14-L695, N14-L696) |
| `R00811 status_invalid` | a status outside `ok`, `failed`, `model_invalid`, `superseded`, or one inconsistent with the stored records (4.8) |
| `R00812 claim_mode_invalid` | a claim mode outside `solves`, `satisfies`, `describes`, or one the producer's declared envelope does not allow (4.8) |
| `R00813 platform_scope_mismatch` | a header whose platform scope does not cover the reading build (4.8) |
| `R00814 carry_schema_invalid` | a carry whose `self_hash` matches and whose body does not meet its `type@schema` (a missing or unknown field, a leaf of the wrong form; 4.8); fix-it: re-derive it with the pinned producer (decision N14-L316) |
| `R00815 measured_unsigned` | a `measured` carry `<carry>` has no `signed_by`; sign it by running the bench with an operator key (`lithos adopt` / `seal` for an imported carry), or let it grade below `measured` (4.8); a fixed `report` outside `--release` (the grade line prints `unsigned`), an error and not waivable under `--release` (decision N14-L695) |
| `R10101 lexical_invalid` | a token the lexical rules refuse: a byte outside the lexical table (lithos 3.2, Encoding), a decimal literal with a leading zero before another digit (`007`; `0.5` and `0.0` are legal), a decimal of four or five digits with a leading zero outside a `size` position, a date outside an `@` pin, a string the 3.2 Strings row refuses ([3. Syntax](../03_syntax/README.md); grammar.ebnf.md Refusals step 5 selects the byte and string cases); not waivable |
| `R10102 reserved_word_as_name` | one of the 19 reserved words (the 14 G words `and`, `or`, `not`, `in`, `before`, `after`, `implies`, `true`, `false`, `none`, `auto`, `use`, `let`, `const` and the expression words `orelse`, `catch`, `try`, `else`, `within`) in a name position ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<word>` is a reserved word and cannot name an item at `<span>`. Rename it (for example `<word>_`)." |
| `R10103 unit_bare_si_prefix` | a number with a bare SI prefix and no unit (`100k`, `4u7`) outside an importer slot ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<lit>` has a prefix and no unit. Write the unit, for example `<lit>ohm`." |
| `R10104 unit_without_brackets` | a compound unit written as a bare suffix (`0.5L/s`, `400mm^2`) ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<lit>` writes a compound unit as a bare suffix. Write `<dec>[<unit expr>]`, for example `0.5[L/s]`." |
| `R10105 literal_prefix_case_confusable` | two literals in one file with the same number and the same unit symbol that differ only in the case of the prefix (`1mV` beside `1MV`); literals whose numbers differ (`1Mohm` beside `100mohm`) are not confusable ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<a>` and `<b>` differ only in prefix case (`m` milli, `M` mega). Write the intended one in bracket form, for example `1[MV]`." |
| `R10106 name_case_invalid` | a declared value name that is not `[a-z][a-z0-9_]*`, a declared type name that is not capitalized or a registered builtin, or a name with a leading `_` ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<name>` is declared in a <value or type> position. Rename it `<fix>`."; for a leading `_`: "`<name>` starts with `_`; `_` alone is the discard. Rename it `<name without _>`." |
| `R10107 line_end_or_tab_noncanonical` | a CR before LF or a TAB outside strings (3.2, Encoding); reported once per file at level `report`; fix-it `lithos fmt` |
| `R10201 syntax_unexpected` | a token the registered grammar does not allow, including a doc comment attached to no item; the CST error node spans the bad tokens and parsing resumes after the next `;` or balanced `}` at the nesting depth of the error, or at an item head that starts a line, whichever comes first ([3. Syntax](../03_syntax/README.md); [13. Compiler](../13_compiler/README.md)); not waivable; template: "unexpected `<tok>` at `<span>`; expected `<what>`." When `<what>` is `;`, the template adds: "Add `;` at the end of the statement before `<tok>` (`<tok>` is usually the first word of the line after the one to fix); statements end with `;`, the last in a block included ([3. Syntax](../03_syntax/README.md))." |
| `R10202 directive_unknown` | a directive name registered by no language in scope ([3. Syntax](../03_syntax/README.md)); not waivable |
| `R10203 directive_target_invalid` | a known directive on a target it does not declare ([3. Syntax](../03_syntax/README.md)); not waivable |
| `R10204 keyword_foreign` | an item head registered by another product at item start ([3. Syntax](../03_syntax/README.md)); an R head elsewhere, and a C word outside its introducer, is an ordinary name; not waivable; template: "`<word>` is a `<other product>` item head; this is a `<product>` file. Move the declaration to a `.<ext>` file of that product, or rename it." |
| `R10205 brackets_missing` | two operators of unrelated precedence groups with no parentheses (`a and b or c`, `a & b == c`); a bitwise chain of two operator kinds (`a | b & c`) is `R10201 syntax_unexpected` (one operator kind per chain, grammar `bitwise`) ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<op1>` and `<op2>` have no relative precedence. Add parentheses: `<fix>`." |
| `R10206 comparison_chained` | a chained comparison (`a < b < c`) ([3. Syntax](../03_syntax/README.md)); not waivable; template: "comparisons do not chain. Write `<a> < <b> and <b> < <c>`, or `<b> in <a>..<c>`." |
| `R10207 blanks_uneven` | a binary operator with trivia on one side only (`a* b`, `a -b`) ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<op>` has space on one side only. Write `<a> <op> <b>`." |
| `R10208 unit_type_parens` | `()` in a type or value position (`-> ()`, `?()`, `push(())`) ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`()` is not a type or a value. Write `void` for the type; pass no argument for the value." |
| `R10209 elab_list_empty` | an empty elaboration list `#()` ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`#()` holds nothing. Delete it: `<m>(..)`." |
| `R10210 argument_positional_after_named` | a positional argument, or a spread, after a named argument ([3. Syntax](../03_syntax/README.md)); not waivable; template: "positional argument `<arg>` follows named argument `<name>:`. Move it before the first named argument, or name it." |
| `R10211 terminator_mismatch` | an entry closed by `,` where rule T wants `;`, or the reverse ([3. Syntax](../03_syntax/README.md)); not waivable; template: "`<entry>` is a <record entry, declaration or row> and ends with `<want>`, not `<got>`." |
| `R10212 word_misspelt` | an unregistered word in a head or clause position that the registry's `near_miss` column lists for a registered word, or that is within one edit (two for words over six letters) of one ([grammar](../03_syntax/grammar.ebnf.md), Refusals); not waivable; template: "`<word>` is not a <product> word here. Did you mean `<registered>`?" |
| `R10215 semicolon_missing` | `<statement>` has no `;`; [1.0, page 2](../../quartzite/1.0/02_grammar.md) |
| `R10216 bracket_unclosed` | the `<bracket>` of `<item or call>` is never closed; [1.0, page 2](../../quartzite/1.0/02_grammar.md) |
| `R10217 limit_exceeded` | <limit> <what> are allowed, this is <the next one, or the number>; [1.0, page 22b](../../quartzite/1.0/22b_installing_and_later_releases.md) |
| `R10218 line_belongs_to_program` | `<word>` stands in the program only, not in <`tests` or a package>; [1.0, page 1](../../quartzite/1.0/01_programs.md) |
| `R10317 bracket_as_interval` | a `[a, b]` list in an interval position; fix-it `a..=b` ([3. Syntax](../03_syntax/README.md)) |
| `R10318 retired_distribution_word` | the retired `gauss(..)` spelling; fix-it `norm(..)` (4.4) |
| `R10319 proto_layer_foreign` | a proto layer written outside its owner's language (4.9; [3. Syntax](../03_syntax/README.md)) |
| `R10320 wave_lanes_ragged` | a wave literal whose lanes differ in length (4.9; [3. Syntax](../03_syntax/README.md)) |
| `R10321 sugar_core_spelling_refused` | the core spelling of a fact written where a registered sugar has exclusive territory ([3. Syntax](../03_syntax/README.md), principle 11); not waivable; template: "`<core form>` is written `<sugar form>` here. Replace the line with: `<sugar line>`." |
| `R20102 unit_without_number` | a bare kind-ambiguous type such as `Hz` with no explicit `[Hz]<..>` kind (4.3) |
| `R20103 angle_untyped` | an angle without `rad`, `deg` or a binary-angle type (4.3) |
| `R20104 rotation_representation_missing` | a rotation with no stated representation (4.3) |
| `R20201 name_unresolved` | a name that resolves to no item in scope (the module, its imports and the std prelude), in every language, including a doc symbol link `` [`name`] `` that does not resolve in its item's scope ([3. Syntax](../03_syntax/README.md)); a `use` subject that does not resolve is `R26003 subject_unresolved` ([13. Compiler](../13_compiler/README.md)); in quartzite also `mode.<m>.entry` in an `on` or `ignore` item of a mode other than `m` (quartzite 20.6); the message prints up to three nearest names in scope; not waivable; template: "`<name>` is not in scope at `<span>`. Add a `use` line for the module that defines `<name>` ([3. Syntax](../03_syntax/README.md)), or fix the spelling." (in quartzite, for `mode.<m>.entry` in an item of another mode, in place of the second sentence: "Move the item into mode `<m>` (quartzite 20.6).") followed, only when a near name exists, by "Nearest: `<n1>`, `<n2>`, `<n3>`." |
| `R20203 duplicate_name` | `<name>` is <the kind of thing> in line <n> of `<file>` already; [1.0, page 1](../../quartzite/1.0/01_programs.md) |
| `R20204 member_unknown` | `<value>` is a `<type>` and has no `<member>`; near: <at most three members>; a member of an enum is written `.<member>`; [1.0, page 1](../../quartzite/1.0/01_programs.md) |
| `R20303 let_const_mixed` | a runtime `let` mixed with a compile-time `const` in a const context ([quartzite](../../quartzite/README.md)) |
| `R25001 narrowing_without_mode` | a narrowing with no `.sat`, `.round`, `.wrap`, `.check` or `.exact` ([quartzite](../../quartzite/README.md)) |
| `R25006 check_missing` | a restricted-range value reached without `.to(T, .check)` or `.parse(L)` ([quartzite](../../quartzite/README.md)) |
| `R25008 sat_on_checked_port` | `.sat` narrowing into a ranged port, register or layout field that requires `.check` ([quartzite](../../quartzite/README.md)) |
| `R25009 fixed_precision_lost` | a fixed-point conversion that loses precision without a stated rounding ([quartzite](../../quartzite/README.md)) |
| `R25101 intermediate_over_64` | an exact intermediate wider than 64 bits ([quartzite](../../quartzite/README.md)) |
| `R25104 intermediate_over_budget` | an intermediate wider than the program's width budget ([quartzite](../../quartzite/README.md)) |
| `R25201 dimensionless_literal` | a bare literal in a quantity position (4.5); template: "`<literal>` has no unit where `<quantity>` is expected. Write the unit after the number, for example `<literal><unit>`."; `<quantity>` prints the kind word of the slot (`resistance`), and the fix-it prints the literal unscaled with the slot's base unit (`4700ohm`, not `4.7kohm`); the message names the slot by its kind word, not by its source span (decision Q210) |
| `R25206 db_in_sum` | two referenced terms of a `dB` view in one sum (4.3) |
| `R25210 wire_int_arithmetic` | arithmetic on a wire-order integer ([quartzite](../../quartzite/README.md)) |
| `R25211 byte_order_store` | a store across byte orders without a conversion ([quartzite](../../quartzite/README.md)) |
| `R25214 angle_goes_round` | an order comparison on a `wrap` value ([quartzite](../../quartzite/README.md)) |
| `R25216 epoch_mismatch` | instants of two epochs subtracted or compared (4.9 `time`); first raised by quartzite `Instant` ([quartzite](../../quartzite/README.md)) |
| `R25217 polarity_mixed` | `and` or `or` on two `signal`s of different polarity ([quartzite](../../quartzite/README.md)) |
| `R25218 bare_int_to_port` | a bare integer written to a port, also a bare number as the `duty(..)` argument or a `Duty3` field ([quartzite](../../quartzite/README.md)) |
| `R25219 serial_width_invalid` | `before` or `after` width outside `1..=64` |
| `R25220 pi_powers_inexact` | a proof-position expression mixing pi powers (`1rad + 1deg`), which is only a tight interval (4.2) |
| `R25221 posture_waiver_misplaced` | a posture-waiver slug used away from its registered site, or twice in one program (4.6); in edition 0.1 no language registers a posture-waiver site, so the slug `timing_measured` written in any waiver is this code (quartzite timing is the A5 release premise, quartzite s00); not waivable |
| `R25222 fixed_raw_container` | a store or cast of a `bits<k>`, integer or byte value into a binary fixed `T` without `T.from_bits`, or `from_bits` with `k` not equal to the width of the first argument of `T` or the container width |
| `R25223 int_width_invalid` | a `fixed<.., frac: n>` whose first argument is wider than 64 bits; not waivable (decision N14-L764) |
| `R25301 kind_mismatch` | same dimension, different kind (`N*m` with `J`), or unequal dimensions in a sum, a difference, a comparison or a store: every kind fixes its dimension, so a dimension mismatch is a missing row of the kind operation table and prints this code with both exponent vectors (decision Q286) ([3. Syntax](../03_syntax/README.md)) |
| `R25302 gauge_absolute_mixed` | a gauge pressure combined with an absolute one ([3. Syntax](../03_syntax/README.md)) |
| `R25303 point_and_difference_mixed` | an absolute temperature in a delta position ([3. Syntax](../03_syntax/README.md)); template: "`<expr>` is an absolute temperature (`degC`) where a temperature difference is expected. Write the difference in the plain scale unit (`25K`), or subtract two absolute temperatures." (the glued unit `ddegC` is retired, 3.4, 3.A) |
| `R25304 angle_exponent_lost` | an operation that drops the angle exponent (`rpm * m`) ([3. Syntax](../03_syntax/README.md)) |
| `R25305 tf_domain_mismatch` | a continuous `tf<s>` applied to a sampled signal ([3. Syntax](../03_syntax/README.md)) |
| `R25306 signal_domain_mismatch` | a spectrum combined with a time signal ([3. Syntax](../03_syntax/README.md)) |
| `R25307 sample_period_mismatch` | transfer functions of different sample periods combined ([3. Syntax](../03_syntax/README.md)) |
| `R25308 frame_mismatch` | vectors in different frames combined without a transform ([3. Syntax](../03_syntax/README.md)) |
| `R25309 db_ratio_mixed` | a `dB` view added to a linear ratio ([3. Syntax](../03_syntax/README.md)) |
| `R25310 rms_peak_mismatch` | a peak literal where an rms value is expected, or the reverse ([3. Syntax](../03_syntax/README.md)) |
| `R25311 voltage_kind_mismatch` | a voltage of one kind into a slot of another, for example `Vll` into `Vln` (4.3) |
| `R25312 impedance_band_mismatch` | impedances compared or combined whose frequency supports do not overlap (4.3) |
| `R25313 unit_unknown` | a unit symbol not in the `regolith::units` table (4.3, CANON K22); the message prints up to three nearest symbols; not waivable |
| `R25314 angle_unit_mismatch` | an angular rate where a cyclic frequency is expected or the reverse (`rad/s` against `Hz`, `rpm` against `rad/s`); fix-it `.to([rad/s])` or `.to(Hz)` (4.3, CANON K22) |
| `R25315 unit_name_taken` | a module `unit` alias whose name is a `regolith::units` symbol or another alias in scope ([3. Syntax](../03_syntax/README.md) 3.3, decision Q515); fix-it: pick another name; not waivable |
| `R25401 uncertainty_dropped` | a store that drops the uncertainty of its source ([quartzite](../../quartzite/README.md)) |
| `R25403 range_as_number` | an interval or band in a position that needs one number: an arithmetic operand of a point type, a store into a scalar, an index (4.2, 4.5); a comparison reads every point and is never this code (decision Q204); template: "`<expr>` is an interval where one number is needed. Pick the bound the claim needs: `.lo` or `.hi` of an interval, `.wc.lo` or `.wc.hi` of a band; for `x <= c` the bound is `.hi`, for `x >= c` it is `.lo`." |
| `R25406 end_not_chosen` | a three-way `Side` used as a `bool` ([quartzite](../../quartzite/README.md)) |
| `R25407 rss_on_hard_limit` | `at rss` or `at q(p)` on a `hard_limit` check kind or claim (the `hard_limit` marker is a schema flag, not a slug) (4.4, 4.5, 4.6; a `Stat` in a bound position is `R25416 stat_in_bound_position`, decision N14-L316); not waivable |
| `R25408 rss_kink` | `at rss` over a kink not waived by `assumed(rss_kink, ..)` (4.4); waivable by the slug `rss_kink` only |
| `R25409 stat_without_distribution` | a statistical combination with a tolerance source lacking a distribution, or an `at q(p)` over mixed families with no `feldspar-stats` carry (4.4); template: "`<expr>` combines tolerances statistically, but `<source>` states no distribution. Write the distribution after the tolerance, `x +/- d ~ norm(..)` (4.4), or prove at the worst case (`.wc`)." |
| `R25410 stat_mixed_with_wc` | a statistical combination mixed with `.wc` (4.4) |
| `R25411 ksigma_on_asymmetric` | `.stat(k sigma)` or `at rss(..)` over a source that is not symmetric about its mean; fix-it a quantile, for example `.q(99.87%)` (4.4); template: "`<expr>` combines `<source>` by k sigma, but its distribution is not symmetric. Use a quantile, `.q(<p>)`, instead: the claim's required confidence sets `<p>`; `.q(99.87%)` is the one-sided level of `3sigma`." |
| `R25412 rss_confidence_missing` | `at rss(..)` or `.stat(..)` with no `k sigma` confidence (4.4) |
| `R25413 nominal_in_proof` | a bare `.nominal` in a `require`, a `const` a claim reads, a `+/-` a proof reads, a condition, a `match` guard or an `assert`; fix-it `.wc.hi` or `.wc.lo` (proof) or `at rss(k sigma)` (graded claim); legal in a print, a view, a test-local `let`, a galena `params` value and inside an expression whose result is a `Band` ([3. Syntax](../03_syntax/README.md); refused, never graded, decision Q78); template: "`<expr>` uses the typical value (`.nominal`) where a proof needs a bound. For `x <= c` write `x.wc.hi`, for `x >= c` write `x.wc.lo`; to grade instead of prove, write the claim `at rss(k sigma)` (4.4)." |
| `R25414 operand_outside_domain` | `<op>` over `<expr>` whose worst-case interval `<lo>..=<hi>` leaves the domain of `<op>` (a divisor containing zero, a negative `sqrt` or `log` operand) (4.4), or an exact argument outside a member's inline domain, an argument at which the 4.7 ladder ends without a pair included (4.7, Ladder exhaustion; decision N14-L401); emitter `kernel(type_spine)` (crate `regolith-uncertain`), stage 2, v0 |
| `R25415 range_end_open` | `a..b` on a non-integer quantity (3.4, CANON K15); fixed `report`, not waivable; fix-it `..=` |
| `R25416 stat_in_bound_position` | a `Stat` value (`.stat(k sigma)`) where a bound is required (4.4, 4.5, 4.6); fix-it `.wc`; not waivable (decision N14-L316) |
| `R25418 exact_value_over_cap` | a kernel exact value passes the cap: more than 65536 bits in a numerator or denominator, or `\|k\| > 64` in `pi_pow` (4.2; decision N14-L688); not waivable |
| `R25420 nominal_on_exact_value` | `.nominal` of a value with no tolerance sources (decision N14-L765) |
| `R25502 float_class_implicit` | an implicit `ieee f32` to `f32` conversion, which could introduce NaN or infinity ([quartzite](../../quartzite/README.md)) |
| `R25503 float_class_crossing` | a float class crossing with no stated conversion: `f32` and `f64` mixed, or float with int ([quartzite](../../quartzite/README.md); kernel predicate, first raised by quartzite; a quartzite program mixing float with int gets `Q25502 implicit_int_float_conversion`; decision [N14-L690](../../DECISIONS.md#n14-l690)) |
| `R25505 overflow_path` | a plain operator whose result can overflow (kernel predicate, first raised by [quartzite](../../quartzite/README.md)) |
| `R25506 float_equality` | `==` on a float (4.2) |
| `R25507 tolerance_under_error` | a tolerance narrower than the computed error ([quartzite](../../quartzite/README.md)) |
| `R25610 mode_needs_static` | a stateful storage mode on a `var` ([quartzite](../../quartzite/README.md)) |
| `R25705 array_length_differs` | matrix or vector shapes that do not conform (4.5) |
| `R25816 error_in_cleanup` | an error raised inside a cleanup ([quartzite](../../quartzite/README.md)) |
| `R25901 temperature_not_covered` | a read of a narrowed library row outside its `valid` box; prints the escaping state (4.9 Record schemas) |
| `R25902 capability_expired` | a capability row read after its `expires:` date (4.9); waivable by `assumed(capability_expired, because: "..", expires: "..")` on the claim, counted; the message names the package, the row id and the expiry date; template: "row `<row>` of `<package>@<version>` expired on `<date>` and is read by `<claim>`. Update to a version that renews it, or waive at the claim: `assumed(capability_expired, because: "..", expires: "..")`." |
| `R25903 row_without_source` | a capability row with no source (4.9) |
| `R25904 waiver_expired` | a waiver or adoption read after its `expires:` date (4.6, 4.8; an `expires` of `ModeExit` or `Unset` has no date and is never read, 4.10); a fixed `report` in plain `check` and in a non-release build, where the lapsed waiver still waives, and an error under `--release` (decision N14-L359); not waivable; template: "`<site>` relies on `<slug>`, which expired on `<date>`. Write a later `expires:` date on it in a reviewed edit (for an adoption, re-run `lithos adopt`), or remove the reliance. `lithos show --expiring` lists dates ahead of time." |
| `R25905 waiver_unused` | a waiver whose code no longer fires at its site, or a policy level line its product does not admit (4.6; never a record of slug `unsafe`; 4.11, Levels; decision Q259), including an `assume(serial_nonconforming, ..)` naming a serial that is not excluded and any policy level line for `T50212 serial_nonconforming` (decision N14-C193), and a waiver naming `mechanical` on a cuprite barrier or mains row, which takes none in v0 (decision N14-C184), and an `assumed(..)` on a cuprite `inst` or `bus` naming any slug but `net_unreachable` (decision N14-L901); template: "waiver at `<site>` names `<slug>` and admits no finding there. Delete it." |
| `R25906 waiver_binding_changed` | a waiver whose bound carry `self_hash` or site content address changed since the waiver was written (4.6; never a record of slug `unsafe`; decision Q259); template: "the waived `<thing>` changed since the waiver at `<site>` was written. Re-review the waiver and re-commit it, or delete it." |
| `R25907 spread_cycle` | a spread `..<x>` that reaches its own body (3.6 Spread, decision N14-L347); not waivable |
| `R25908 spread_kind_differs` | a spread `..<x>` of a kind other than the body's (3.6 Spread, decision N14-L347); not waivable |
| `R25910 row_without_expiry` | a `.vendor`, `.shop_measured` or `.assumed` capability row with no `expires:` (4.9); not waivable (decision N14-L721) |
| `R26001 no_edge` | a `use` whose (exporter product, reader product, name) is not in the edge table (CANON K4, [2.4.7](../02_boundaries/2_4_interface_catalogue.md)) ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 1) |
| `R26002 registry_mismatch` | a carry name unregistered, or its stored type or schema version differs from the registry ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 2) |
| `R26003 subject_unresolved` | a subject, `@rev` or `#key` that does not exist, is unregistered or is orphaned ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 3), or a carry that reads a `derived` binding before its first `derive` ([4.8](4_8_carries.md)) |
| `R26004 carry_hand_edited` | a carry whose `self_hash` does not match (a carry with an intact hash whose body does not meet its schema is `R00814 carry_schema_invalid`, decision N14-L316) ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 4; fix-it `lithos adopt` or `lithos derive`; decided from the stage 0 hash, numbered stage 2 where the `use` is typed, see the stage digit note above); template: "carry `<subject>` (`<path>`) does not match its `self_hash`. Files under `derived/` are generated; an editor save that rewrites line endings or whitespace, or a merge, also triggers this. Run `lithos derive <subject>` (`lithos derive --relock <subject>` if it is locked) to regenerate it; to keep the edit, `lithos adopt <subject> --by .. --because .. --expires ..`." (`--by` names who vouches for the value, `--because` the reason, `--expires` the date the adoption lapses, [10. Tools](../10_tools/README.md)) |
| `R26005 carry_stale` | a value carry whose recomputed `request_hash` differs from the stored one, or a compiler-formed one with no `request` record in the run `lock` or `rebind` reads ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 5; imports: one batched message naming `lithos derive --stale`, or `lithos derive --relock --stale` when a stale carry is locked; stage 0 information, stage 2 code, see the stage digit note above); template (every batch, locked carries included): "<n> derived carry stale: `<subject>` (request: `<field>` `<old>` -> `<new>`). Run: lithos derive --stale (locked carries: lithos derive --relock --stale), then commit `derived/`."; the message names the request field and prints the old and new values as shortest exact decimals, not the source line that changed it (decision Q211) |
| `R26006 claim_refuted` | a checker re-run that refutes the claim (claim, checker, witness; [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 6) |
| `R26007 carry_failed` | a read of a carry with `status: failed`; the stored diagnostics are reported ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 6) |
| `R26101 case_space_unmapped` | a carry `over S` read where the reader is quantified over a different set, and some element of the reader's set gets no writer case or gets two that disagree (by `cases`, or in fluorite by a state's key, [fluorite](../../fluorite/README.md)); [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 9 |
| `R26201 intent_reads_use` | an `intent` carry that reads a `use`d name ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 10) |
| `R26202 product_reads_proof` | a product that reads a `proof` carry ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 10) |
| `R26203 exporter_reads_own_value` | an exporter that reads its own value carry ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 10) |
| `R26204 proof_hand_written` | a `Proof@1` file anywhere in the working tree outside `.lithos/` (the run cache `.lithos/run/` and its staging directories, which every run rebuilds, and the store), in any mode (CANON K33; [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 10) |
| `R26205 carry_cycle` | a cycle among `(subject, name)` nodes of the CANON K36 graph (edges from each node's current `computed_from` only), found by `lithos check` at the ledger join, naming the loop ([2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 11) |
| `R26206 schedule_unsettled` | the scheduling rounds of `lithos check`, of a `derive` pass or of a `rebind` ([lithos 10.1](../10_tools/10_1_lithos_cli.md), Scheduling) reached their bound with carries still changing; template: "`<verb>` did not settle after `<n>` rounds: `<carries>` still change"; emitter `cli`, v0 |
| `R26207 carry_id_duplicate` | two records of one run carry one carry, row or proof id (two board revisions in one tree whose ids lack `@<rev>`, or two rows one prover would prove under one proof id) ([lithos 2.4.1](../02_boundaries/2_4_interface_catalogue.md), decision N14-L27); emitter `kernel(ledger_join)`, stage 2 of the join; not waivable; template: "`<id>` is written by `<writer a>` and `<writer b>`"; fix-it: "write `@<rev>` after the board name, or give the second proof its own id (CANON K1)"; v0 |
| `R26301 export_unproved` | an export whose `proved_by` no passing `proof` carry closes, or whose only proof is `unproved: <what>` (4.6; [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 12); not waivable (decision Q174): to accept a weaker proof, lower the export's `at` posture, or waive the proof's own `unproved` reason at the claim; template: "export `<name>` has `proved_by <prover>` but no passing proof carry closes it. Run `<product> check` in the proving product, narrow the exported claim, lower its `at` posture, or remove `proved_by` (4.6)." |
| `R26302 export_refuted_or_undergraded` | an export whose proof is refuted; an export, or at release an inline claim row, graded below its minimum (`at`, or `[policy] min_grade`) and not admitted by the `assumed` row; at release an inline claim row left `unproved` under no owner code; a hard-limit row closed `simulated(..)`, `attested(..)` or `unproved` (4.6; 2.4.3; [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 12) |
| `R26303 proof_without_export` | a `proves` that matches no export (4.6; [2.4.6](../02_boundaries/2_4_interface_catalogue.md) check 12) |
| `R26304 fit_as_own_evidence` | a `lithos identify` fit used as evidence for the claim it was fitted against (4.6; [11. Testing](../11_testing/README.md)) |
| `R26305 evidence_conflict` | two evidence carries for one claim disagree beyond their bands (4.6) |
| `R26306 unspecified_at_release` | a release with an `unspecified` row (4.6) |
| `R26307 allocated_at_release` | a release with an `allocated` row (4.6); an allocated tolerance is a request, not a met value: write the numbers as literal `+/-` values, then prove or grade the row |
| `R26308 sketch_at_release` | a release with a `sketch` row (4.6; the grade, not an Arduino sketch); template: "release refused: `<claim>` is still a `sketch` (`<cause>`: a `generic.*` part with no facet and no adopted `part_pick`, a `Supply` with no part behind it, an interval dimension, an unresolved `select` or an `auto` budget number). For a generic part, name a facet (`part <name>: <facet> { }`) or adopt a pick (`lithos adopt .. part_pick`, [cuprite 7.12](../../cuprite/7_12_netlist_demand_select.md)); for a range or `Supply`, give it a part; for an unresolved `select`, resolve it; for an `auto` number, fix it with `qz pin` (quartzite s27); then prove the claim, grade it, or remove it before `lithos check --release`." |
| `R26309 proof_proposition_mismatch` | a `proves` expression that is not the export's proposition or its stated lowering, or a stated side condition of the lowering fails (quartzite s27: `budget.mission >= d`; `budget.energy` is the port's `capacity`) (4.6) |
| `R26310 proof_stale` | a `proof` carry whose stored `request_hash` differs from the hash recomputed from (a) the `expr_hash` or `term_hash` of what it proves as now stated and (b) the prover's current inputs (CANON K32), at the ledger join; every proof the join sees was returned by this run, so the code marks a prover that read an input it did not record (a defect, case kind `defect`, lithos 11.11; decision N14-L46); the export stays unproved; not waivable; template: "proof `<id>` was computed against an input its prover did not record (`<x>`: `<old>` -> `<new>`); a defect of `<prover>`." |
| `R26311 release_image_mismatch` | a release build whose linked image `H_rel` differs from the `H_img` of the passing release record for its selector; the build writes no image and no `build_report`, and an image from an earlier build at that path is left untouched, so a check run alone afterwards hashes the same file and binds the same `H_img`; the message and the JSON object carry both hashes as `record_h_img` and `linked_h_rel`; fix-it: when the record's `sources` hash differs from the tree's (the tree was edited since the record was written, decision Q157), `qz build <selector>` then `lithos check --release <selector>` (as for `R26341 ledger_not_released` reason `source_set_changed`); when the `sources` hashes agree, the toolchain did not reproduce its own bytes (assumption A3): do not rebuild, do not retry, record both hashes and investigate. A failed build writes nothing (`lithos-io` writes by temp-and-rename on success only, decision U-D3), and a selector that resolves to more than one image is refused at `--release` until each image has its own selector (decision Q108), so neither is a cause ([10. Tools](../10_tools/README.md)) |
| `R26320 relation_direction` | `refines` between subjects not both `side controller`, or `encloses` between subjects not both `side plant` (4.6; CANON K34); emitted at relation check |
| `R26321 relation_interface_mismatch` | related subjects whose `interface O` differ on an observable a transferred claim names (4.6; CANON K5) |
| `R26322 progress_missing` | a liveness claim (`eventually`, `until`) transferred across a rung with no `progress` claim on it (4.6); a note; quartzite v0 does not emit it (CANON K18) |
| `R26323 encloses_counterexample` | an `encloses` check that finds behaviour of the enclosed subject outside the enclosing one (4.6) |
| `R26324 eps_unaccounted` | a `within(eps)` whose `eps` names no `unmodelled` term (4.6; CANON K11) |
| `R26325 claim_not_transferable` | an existential, statistical or resource claim offered for transfer along a relation, or a `progress` claim across rungs in quartzite v0 (note `v0.5`) (4.6; CANON K18) |
| `R26326 fit_escapes_envelope` | a fit outside the plant's `valid` box (4.4; CANON K5 E1) |
| `R26327 widening_unretirable` | a term written `retire: never`, an authored `retire: closed(derived)`, or a plant, joint or dynamics term with `retire: bench(NAME)` whose scope is declared `rig` (note "rig closes nothing on the plant") or is not declared in the workspace `[bench_scopes]` (note "bench scope not declared"; lithos 10.2, decision N14-L504) (4.6; CANON K10, K34) |
| `R26328 widening_zero` | an authored zero-width term band, or a term whose band is neither authored nor derivable (4.6; CANON K9) |
| `R26329 structure_change_in_fit_chain` | a structural change to a model inside one `#fit` chain; a new structure is a new subject with an `encloses` row to the old one (4.4) |
| `R26330 narrow_not_enclosed` | a `#fit=n+1` band not inside the old band widened by instrument resolution and serial hull over `covered_box`; the verdict `fail(model_fault)` lands on the plant envelope (4.4; CANON K5 E1) |
| `R26331 fit_serials_short` | a fit with `serials < min_serials`: written, narrows nothing, retires nothing (4.4; CANON K17) |
| `R26332 fit_unpinned` | a read site of a `#fit` subject (compose, lower, quartzite read) without a literal `#fit=` (CANON K7) |
| `R26333 plant_edit_same_fit` | a semantic change to a plant body at an existing `#fit=n`, refused at publish (CANON K7) |
| `R26334 proof_recheck_failed` | a kernel recheck of a certificate (affine form, Krawczyk box (v0.5), covered mode table) that fails (4.9; CANON K23, K33) |
| `R26335 rev_incoherent` | one workspace reading two revisions of one board (CANON K23 D2) |
| `R26336 premise_reason_unchecked` | a `retire: premise(<reason>)` whose kernel check fails, or a reason outside `destructive`, `one_shot`, `unsafe_to_excite`, `unobservable` (4.6; CANON K10) |
| `R26337 computed_from_missing` | a value carry with no `computed_from` envelope field (4.8; CANON K36) |
| `R26338 dynamics_hand_unlinked` | a hand `ss` or `Dynamics@1` beside a derived one for the same plant with no `computed_from` link (4.9 `sym`) |
| `R26339 dynamics_algebraic_loop` | a closed algebraic chain or a DAE met by first-order reduction (4.9 `sym`) |
| `R26340 sym_fuel_exceeded` | a symbolic derivation or linearisation that exceeded `policy { sym.fuel: n }`; never reclassified as a producer (4.9 `sym`) |
| `R26341 ledger_not_released` | a release build whose selector has no acceptable `ledger@release=<selector>` record (CANON K33 gate edge); one reason per build: `no_record` (never checked under `--release` for this selector, or only by a plain check), `refused` (the record's `verdict` is `refused(..)`), `stale` (the record's own hashes do not recompute), `index_behind` (its `index` is older than the ledger-index line in `lithos.lock`), `source_set_changed` (its `sources` hash differs from a fresh hash over the rule-defined source set, decision Q157; the message names the changed path), `expired` (its `expires_first` is before the build's `as_of`, decision Q107) or `no_image` (its `H_img` is `none`; fix-it `qz build <variant>` first); the fix-it names the exact command (`lithos check --release <variant>`, or bare `lithos check --release` for the default selector); the JSON object carries a `reason` field ([10. Tools](../10_tools/README.md); quartzite s27; [galena 6.9](../../galena/6_9_build_report_and_ledger.md)) |
| `R26342 gating_debt_exceeded` | `gating_debt > max_hil_debt` of the release `envelope` (CANON K35; [11. Testing](../11_testing/README.md) 11.10); premise debt never triggers it; compared exactly; an `inf` `gating_debt` refuses at every `max_hil_debt`, a negative `max_hil_debt` refuses every release; the witness prints the exact value (decision N14-L698) |
| `R26343 release_refused` | a claim in `requires: ladder` with an open `bench(..)` or `identify(..)` term not listed in `residuals_closed_except [..]`, a term reopened by `retire_expired` included (CANON K10; 11.10) |
| `R26344 too_many_waivers` | counted exceptions above `policy { waivers: n, dep_waivers: k }`, or retire rows above `policy { retire_waivers: m }`, a counted `unsafe` block or construct included (4.6) (CANON K10; 11.10) |
| `R26345 erasure_violated` | a differential conformance build changed a product artifact (CANON K80 Conformance; lithos 11.11, differential case); a defect of the tool, never of the design |
| `R26346 correction_without_refutation` | a `corrects #fit=<n>` row (4.4, Correction) with no `bench_result` entry on the ledger that refutes generation `<n>`; emitter `kernel(ledger_join)` (publish of the correcting generation), v0 |
| `R26601 unchecked_in_const` | a heuristic producer result with no checker entering a const, carry or claim (4.7) |
| `R26611 evidence_below_proved` | simulated or measured evidence offered for a proved obligation (4.9 Scenario core) |
| `R26612 seed_missing` | a test with no `seed` and no suite or CLI seed (4.9 Scenario core) |
| `R26613 noise_model_missing` | a noise source without a noise model (4.9 Scenario core) |
| `R26614 fault_target_kind` | a fault target of the wrong kind (4.9 Scenario core) |
| `R26615 expect_unbounded` | a temporal `expect` with no `within` and no test `duration` (4.9 Scenario core) |
## `unproved:` reasons (decision N14-L357)

One table for the whole family. The closed list is defined in [2.4.3](../02_boundaries/2_4_interface_catalogue.md); this table adds who owns each reason and what the reader does next. A product specification cites a reason by its word and this table, and restates neither the meaning nor the next step. The waiver slug is the reason word without its argument (4.6, the admit rule); a reason on a `hard_limit` row takes no waiver. Reasons marked r3 enter with the decision row named and are defined in the owner's section.

| Reason | Owner | Next step |
|---|---|---|
| `missing_fact <name>` | the product whose row reads the fact | write the fact with a `source`, or import the carry that holds it |
| `missing_evidence` | kernel | run the test or bench step the row names and commit its result; a report in plain `check` |
| `no_prover(<product>[:<unit>])` | kernel ledger join | add the proving unit to the workspace, or name another with `proved_by`; a report in plain `check` |
| `mechanical` | kernel | write the binding in the product that owns it (the row names the product) |
| `bounded(n)`, `timeout` | the prover | raise the fuel or time in policy (a counted change, 4.11 Levels), or split the claim |
| `trace`, `bound(<row>)` | the prover | the conservative law gives a bound, not a witness: tighten the inputs the row names, or supply a `trace` producer result as evidence |
| `envelope(<term>)` | kernel (CANON K9) | give the term a band with a `source`, or retire it at a test level |
| `layout_tool(<reason>)` | cuprite | fix what the layout tool refused; the reason is the tool's |
| `missing_fairness`, `bound_k`, `vacuous`, `bmc_unavailable`, `uninitialized_read` | galena | state the fairness assumption as a `given`, bound the claim, make the antecedent reachable within the depth (`vacuous`), select a backend that runs the check, or reach the address with a write or `init` |
| `no_watchdog_line`, `no_node`, `mode_unmapped(<mode>)` | kernel, cross-product (CANON K37, K45, K61) | write the `watchdog` line, the node, or the `case` binding for the mode |
| `heat_unplaced(<mode>)`, `conductance_upper(<edge>)`, `net_not_chain(<state>)` | fluorite | place the remaining board heat on a node; ask hematite for a `bound: .lower` record; make the net a chain or take the interval solve |
| `enclosure_limit` (N14-L387; every member by N14-L401) | kernel (`regolith-elem`) | the 4.7 ladder ended without a pair for an elementary member the claim reads, or without separating the two sides of a claim (any member of 4.7, and a comparison across pi powers): restate the claim in a cross-product or integer form (4.7, Exact claim ladders), or widen the margin |
| `exact_cap` (N14-L387) | kernel (`regolith-elem`) | an exact power comparison exceeded `exact_pow_bits` and the enclosure straddles the limit; the predicted size is printed: use a smaller exponent denominator or shorter operands, or widen the margin |
| `no_bracket`, `singular_hessian` | kernel checkers | widen the search box; the transform has no inverse there, state the model another way |
| `nonlinear`, `johnson_out_of_range`, `euler_out_of_range`, `no_section`, `no_polymer_method`, `wall_not_thin`, `rotation_unconstrained`, `lever_arm` | hematite (fix-its in hematite 14.4) | as hematite 14.4 lists per reason |
| `vds_monitor_unavailable` | cuprite | pick a PWM mode that has the monitor, or prove the row another way |
| `<rule>` (a protocol rule name) | the party driving the other face | prove the rule there, or waive it on that rule's own row |
| `zone_unsupported(<kind>)` (r3, N14-H66) | hematite | a GD&T key outside the v0 set was transcribed; check that zone by hand until its tier, or waive it |
| `mechanical` (cuprite barrier creepage and clearance rows and mains rows; N14-C127, N14-C184; replaces the retired `creepage_unchecked`) | hematite | v0.5 `mech_intent` carry (the row is then checked against `spacing_to_chassis`); it blocks release and is not waivable in v0 |
| `clamp_missing` (r3, N14-C134) | cuprite | add a freewheel path across the switched inductive load, or a rated avalanche fact |

The list is closed: a prover that needs a new reason word adds a row here through a decision row, and never prints free text after `unproved:`. The r3 rows are listed here so that the three products do not each define a next step; their meaning sentences belong in 2.4.3 when the registry wave merges them.

## Kernel codes that take a table argument (decision N14-L358)

Four findings were one code per product, per stage or per spelling. Each is one kernel code whose argument is a row of a closed table, and conformance keeps one case per table row. Numbers are the next free in their families; the registry wave confirms them and retires the product codes with a `retired -> <kernel code>` line each.

| Code | Trigger | Template | Replaces |
|---|---|---|---|
| `R10213 form_of_later_version` | a construct, type feature, profile feature, context feature or obligation kind that its product's cut table places in a later tier than the toolchain carries; raised at the stage that recognises it, numbered stage 1 as registered; not waivable | "`<construct>` is cut-table row `<row id>` (tier `<tier>`); this toolchain carries `<product>` tier `<have>`. In `<have>`: `<the row's v0 rule>`." The message always prints the row id, its tier and the row's own v0 workaround; a row with no workaround prints "no `<have>` form: target `<tier>`" | the per-stage tier codes (`Q00001 tier_profile_feature_not_in_tier`, `Q10001 tier_construct_not_in_tier`, `Q20001 type_not_allowed_here`, `Q30001 tier_context_feature_not_in_tier`, `Q40001 tier_obligation_not_in_tier`) and each other product's tier refusals |
| `R10214 other_language_word` | a retired spelling in source; the argument is its 3.A row; fix-it is the row's new spelling, applied by `lithos fmt`; accepted with the fix-it for one edition, then refused (10.2, `edition`); not waivable | "`<old>` is a retired spelling (3.A row `<id>`). Write `<new>`." | the `spelling_*` codes of quartzite, `R10318 retired_distribution_word`, and each `*_retired` spelling code of a product |
| `R20202 import_shadowed` | a declaration or a later `use` binding that hides an imported name in the same scope; not waivable | "`<name>` hides the import `<path>` bound at `<site>`. Rename one, or bind the import `as <alias>`." | `Q26703 import_shadowed` and the same finding in the other products |
| `R25903 row_without_source` (meaning widened, number kept) | an authored number, record field, capability row or calibration field with no `source` where CANON K31 requires one; the argument is the row kind | "`<what>` (`<row kind>`) has no `source`. Add `source \"<locator>\"`, or mark a guess `assumed(placeholder, ..)`." | `C53806 supply_event_unsourced`, `H51301 factor_without_source`, `F52502 field_unsourced`, `Q27214 cal_field_unsourced` |

Row-kind absence and refutation fold the same way: an exported row with no proof is `R26301 export_unproved` and a refuted or under-graded one is `R26302 export_refuted_or_undergraded`, each printing the row id `<subject>.<row_kind>[.<arg>]`, whose row kind tells the reader which product proves it. The per-row-kind owner codes (`C53904 thermal_intent_refuted`, `C53905 thermal_intent_unproved`, `H52401 part_temp_refuted`, `H52402 part_temp_unproved`, `F50607 speed_sync_refuted`, `F50608 speed_sync_unproved` and their like) stay printed in this edition's examples until the registry wave regenerates the cards once, after the row syntax of [3. Syntax](../03_syntax/README.md) lands; this chapter does not retire them.

## Product entries whose template this chapter carries

These product codes are cited by the shared chapters; their owners list them in their own code tables, and the template text below is the registry text. Every other product code is specified, with its template, in its owner's specification and listed in `CODES.md`.

| Code | Owner and trigger |
|---|---|
| `G30108 pin_as_clock` | galena (a pin used as a clock; not in v0, decision Q52); template: "pin `<pin>` is used as a clock; v0 makes clocks only from oscillator fields through `fabric`. Declare `<pin>` as data and oversample it in a domain with `f_sys >= 4 * f_<pin>` using `ff_sync` and `.rose()` (galena 6.7); source-synchronous capture is not in v0 (decision Q52)." |
| `G70103 model_required` | galena; template: "module `<m>` exports `<what>` (regmap, design-top proto port or carry) and has no `model`. The smallest honest model: `model { state ..; on <port> ..; }` covering only the exported behaviour, or `impl todo;` beside it to defer the body." |
| `G90103 raw_constraint` | galena; not waivable; template: "`<file or directive>` carries hand-written constraint text; constraints are generated. For a crossing use a `crossing` module (it emits its own lines); for a timing exception use `relax`; pins come from `pin_map` (galena 6.10). Not waivable." |
| `Q10001 tier_construct_not_in_tier` | quartzite; template: "`<construct>` is not in tier `<tier>`; it is admitted from tier `<tier2>` (`<section>`, the section that defines it). In `<tier>` write `<v0 alternative>`, or target `<tier2>`." |
| `Q10003 runtime_key_missing` | quartzite; no trigger remains: a `runtime` entry a program needs and did not write is `Q34401 runtime_entry_missing`, raised at stage 3, where the services entered are known (20.0 rule 2, decision N14-Q264); the row and its case stay until the retirement is applied (RENUMBER). Former template: "`runtime { }` has no `<key>`. Add `<key>: ..`; the runtime block of quartzite 20.4 shows a value for each key." |
| `Q37210 task_not_watched` | quartzite; template: "context `<ctx>` is not watched. Add `watch <ctx> within <d>;` to the `watchdog` line, `<d>` being how long the context may go without reporting alive: at least its period plus how late it may start plus its response time (`T + J + R`, quartzite s21); otherwise `watch <ctx> assumed(context_unwatched, because: "..", expires: "..");`. A handler is watched only by its arrow's `as name` (quartzite 21.4)." (a shorter `<d>` is `Q34301 watch_time_too_short`, quartzite s21; `context_unwatched` is a quartzite waiver slug, quartzite s27) |
| `Q48512 rollback_counter_written` | quartzite (a write to the rollback counter from anywhere but `verify_signature`, or to the boot record, which holds the tombstone floor, from anywhere but `verify_signature` and `swap`, or any flash or OTP write reachable from a context live in `safe_hold`); template: "`<fn>` writes `<target>` at `<span>`. Only `verify_signature` writes the rollback counter, only `verify_signature` and `swap` write the boot record, and no flash or OTP write is reachable from `safe_hold`. Move the write into its owner or out of `safe_hold`." |
| `Q48514 secure_boot_debug_open` | quartzite (a `--release` build whose `Slots` has an `anchor` while `policy.debug` is `.open`, or the part facet states no provisioning-applied `region` protection of the boot image, the boot record and the rollback counter against the application image (a run-time lock alone does not count, decision Q91), or the build report carries `secure_boot: pending`); template: "`--release` of `<image>`: `Slots` has an `anchor` but `<cause>`. Close `policy.debug`, or state the boot-image `region` protection in `<part facet>`; `secure_boot: pending` has no fix before the v0.5 provisioning tool (decision Q23)." |
| `Q48515 version_beyond_counter` | quartzite (an image whose declared version exceeds the part's rollback counter capacity); not waivable; template: "image `<name>` version `<v>` exceeds the rollback counter capacity `<cap>` of `<part>` (`boot_protect`, cuprite 7.3). Lower the version or use a part with a larger counter." |
| `Q48516 handoff_by_jump` | quartzite (an `exit .. to(<slot>)` whose target is an image slot of the same `Slots`, in a program whose `vectors:` is the app image and whose `Slots` has an `anchor`; the bootloader's `exit launch` and `board.dfu_boot` are outside the rule, decision Q74); not waivable; template: "`exit <mode> to(<slot>)` in application image `<name>` jumps into an image slot of a `Slots` with an `anchor`. Write the request with `cslot.request(..)` and exit `to(reset)` (quartzite s26)." |
| `Q82105 boot_record_mismatch` | quartzite (the request-mailbox layout hash or the `Slots` configuration hash differs between the bootloader and application images, paired by identical resolved `record:` and `mailbox:` paths); template: "the `<mailbox layout \| Slots configuration>` hash of bootloader `<image_a>` differs from application `<image_b>` (paired by `record:` `<path>`). Rebuild both images from the same `Slots` and mailbox declarations." |
## Testing, tool and producer entries

The `T`, `M` and `P` blocks cited by the kernel and the shared chapters, with their templates. [11. Testing](../11_testing/README.md) and [10. Tools](../10_tools/README.md) own their blocks and add the codes not listed here (among them `T20202 commit_point_missing`, `T50403 induced_delay_exceeded` to `T50407 b2b_mismatch`, `T50501 sim_obligation_open`, `T50603 spent_data_leak`, `T50801 replay_closed_loop` to `T50805 lowering_field_missing`, `M00120 engine_missing`).

| Code | Owner and trigger |
|---|---|
| `T10101 skip_without_waiver` | [11. Testing](../11_testing/README.md) (a `skip` test without `assumed(skip_without_waiver, because:, expires:)`; a test not run is a counted waiver; the slug a skip takes is `skip_without_waiver`, the code's own slug, decision Q209); quartzite s28; template: "`skip` on test `<name>` has no `assumed(skip_without_waiver, because:, expires:)`; a test not run is a counted waiver. Add `assumed(skip_without_waiver, because: \"..\", expires: \"..\")` or run the test." |
| `T10103 duration_missing` | [11. Testing](../11_testing/README.md) (Run length: a test with a temporal expectation or an endless `drive` and no `duration`, no `within` bound, no finite stimulus and no time-bounded fault activation has no run length; a constant `drive`, a `sine` and a transaction-counted, operation-counted or periodic activation bound nothing; a static or one-shot body test is exempt) |
| `T20102 conforms_needs_band` | [11. Testing](../11_testing/README.md) (`conforms` against an exact value, not a `Band`) |
| `T20103 wave_args_unbound` | [11. Testing](../11_testing/README.md) (a bare proto wave with argument-bound lanes driven without an applied transaction) |
| `T20104 fault_ambiguous` | [11. Testing](../11_testing/README.md) (two unlabelled faults with the same site and constructor head in one `test`, or an electrical and a device-protocol fault whose statically counted transaction sets definitely intersect; run-time coincidence is accepted and recorded) |
| `T20105 fault_unlabelled` | [11. Testing](../11_testing/README.md) (two unlabelled faults with the same head in one test) |
| `T50101 level_cannot_run` | [11. Testing](../11_testing/README.md) (a test step the named test level cannot execute); manual-fault-step template: "fault `<site>` in test `<test>` needs a timed activation at `bench`, and `test_access` has no injector of class `<class>` for it; a clip-on by hand cannot meet `<at>`. Add a `<class>` driver to the rig, or drop `bench` from `runs` and write a separate bench test with a manual step." |
| `T50102 unobservable_at_level` | [11. Testing](../11_testing/README.md) (an expectation the named test level cannot observe) |
| `T50103 case_point_unestablished` | [11. Testing](../11_testing/README.md) |
| `T50201 level_order` | [11. Testing](../11_testing/README.md) (a `bench` run before its `twin` or `sim` passed for the same image, netlist, geometry or system hash) |
| `T50202 level_not_satisfied` | [11. Testing](../11_testing/README.md) (a `requires: tests [..]` entry whose required test level has no result at that level) |
| `T50203 twin_form_unsatisfied` | [11. Testing](../11_testing/README.md) |
| `T50204 bench_image_mismatch` | [11. Testing](../11_testing/README.md); quartzite |
| `T50205 bench_no_wdt_freeze` | [11. Testing](../11_testing/README.md); quartzite |
| `T50206 sample_insufficient` | [11. Testing](../11_testing/README.md) (a v0 bench result never closes a population or statistical claim: `rss`, `stat`, yield; it attaches as evidence and the claim keeps its analysis grade; sampling plans are not in v0 or v0.5, decision Q28) |
| `T50207 twin_disagreement` | [11. Testing](../11_testing/README.md) (a measured or simulated value outside the simulated interval but inside the proved `.wc` band; level `report`, recorded in `disagreements`; a release policy may raise it) |
| `T50208 cal_expired` | [11. Testing](../11_testing/README.md) (a measured entry whose measurement time lies outside its instrument's `cal` window, the `cal` date plus the declared `cal_interval`, or is later than the entry's `appended_at`; an instrument with no `cal_interval` gives reason `no_interval`; the result is downgraded and release refuses it) |
| `T50209 rev_netlist_changed` | [11. Testing](../11_testing/README.md) (`H_phys` under an `@rev` changed while a measured `bench_result` for it exists, a facet-only edit never fires it; fix-it: bump the rev) |
| `T50210 site_unresolved` | [11. Testing](../11_testing/README.md) (a counterexample or waiver names a fault site that no longer resolves; level `report` in `check`, `error` at release) |
| `T50211 retest_limit` | [11. Testing](../11_testing/README.md); [10. Tools](../10_tools/README.md) (a `retest(..)` disposition beyond `policy { retests: n }`, 2 by default, for one (serial, step, `step_key`)) |
| `T50212 serial_nonconforming` | [11. Testing](../11_testing/README.md) (release evidence from a serial whose `bench_result` carries a non-empty `nonconformance` is excluded; error at release, reason `failing` or `rate`, when no counted `assume(serial_nonconforming, ..)` names a serial that holds an unsuperseded `fail` entry or, when `5 * e > m`, any excluded serial; otherwise report; decision N14-C193) |
| `T50213 rig_undeclared` | [11. Testing](../11_testing/README.md) (a result key `rig=` with no `rig .. { }` declaration) |
| `T50214 bench_procedure_stale` | [11. Testing](../11_testing/README.md) (a `bench_result` step entry whose `step_key` differs from the freshly planned step's (11.6); `stale(procedure)`, that step closes nothing; other steps of the entry are re-judged) |
| `T50301 custody_missing` | [11. Testing](../11_testing/README.md) (a measured `bench_result` lacking a custody field, whose `operator` differs from the signing key's manifest name, or naming an undeclared instrument) |
| `T50302 bench_ledger_unresolved` | [11. Testing](../11_testing/README.md) |
| `T50303 bench_ledger_stale_index` | [11. Testing](../11_testing/README.md); [10. Tools](../10_tools/README.md) |
| `T50304 bench_ledger_diverged` | [11. Testing](../11_testing/README.md); [10. Tools](../10_tools/README.md) |
| `T50305 bench_ledger_append_conflict` | [10. Tools](../10_tools/README.md); [11. Testing](../11_testing/README.md) |
| `T50306 bench_supersedes_invalid` | [11. Testing](../11_testing/README.md); [10. Tools](../10_tools/README.md) |
| `T50307 bench_ledger_clock_behind` | [10. Tools](../10_tools/README.md); [11. Testing](../11_testing/README.md) (a local append whose predecessor's `appended_at` is more than 24 h after the writer's clock; nothing appended) |
| `T50502 compliance_test_unmeasured` | [11. Testing](../11_testing/README.md) |
| `T50601 validation_overlaps_fit` | [11. Testing](../11_testing/README.md) |
| `T50602 fit_workspace_dirty` | [11. Testing](../11_testing/README.md) |
| reserved block `T507xx`, sequences 01 to 11 | reserved: the tuning construct (`setup`, `identify`, `adjust` clause words), a later tier; the words are reserved as clause words and the block is reserved in the registry (decision Q27) |

| Code | Owner and trigger |
|---|---|
| `M00101 lock_mismatch` | [10. Tools](../10_tools/README.md) |
| `M00102 subject_unnamed` | [10. Tools](../10_tools/README.md) |
| `M00103 view_hand_edited` | [10. Tools](../10_tools/README.md) |
| `M00104 word_unknown` | [10. Tools](../10_tools/README.md) |
| `M00105 rebind_not_satisfies` | [10. Tools](../10_tools/README.md) (the verb is `lithos rebind`, decision Q605; the slug `rebase_not_satisfies` is a retired spelling) |
| `M00106 store_ref_missing` | [10. Tools](../10_tools/README.md) |
| `M00107 lock_not_derived` | [10. Tools](../10_tools/README.md) |
| `M00108 lock_conflict_markers` | [10. Tools](../10_tools/README.md) |
| `M00109 lock_busy` | [10. Tools](../10_tools/README.md) |
| `M00110 ledger_store_unusable` | [10. Tools](../10_tools/README.md); template: "ledger store `<url>` cannot be read (`<reason>`). Fetch or fix the store ([10. Tools](../10_tools/README.md), `ledger_store`), then re-run. A workspace with no `ledger_store` never raises this: it reads no bench evidence." |
| `M00111 adopt_custody_incomplete` | [10. Tools](../10_tools/README.md) |
| `M00112 key_in_workspace` | [10. Tools](../10_tools/README.md) (a private key file anywhere under the workspace root); not waivable; template: "private key `<path>` is inside the workspace. Move it with `lithos key new` (config directory), remove it from version control, and rotate it if it was committed." |
| `M00113 newer_release_needed` | [10. Tools](../10_tools/README.md) (a lithos verb run by a binary other than the `[toolchain]` pin, or, where the optional `[toolchain].cc` is written (the test-oracle `cc` backend, decision N14-L399), a C compiler other than that pin; never raised for an absent `cc`; also a manifest `edition` the toolchain does not accept, or a written `[<product>] version` other than the tier it carries, 10.2); not waivable; template: "`<tool>` is `<version>` sha256:<found>; `[toolchain]` pins `<pinned>` sha256:<expected>. v0 ships no installer (decision Q92), so the two builds differ by hand: change the `[toolchain]` table of `lithos.toml` (one pin per workspace) to the running build in a reviewed edit, or put the pinned build first on PATH." (`<tool>` is `lithos` or the stage-7 `cc`, so the message names which one differs and prints both hashes) |
| `M00114 board_not_written` | [10. Tools](../10_tools/README.md) (`qz flash` found no probe, had its write refused, or read back a mismatch); not waivable; template: "`qz flash` could not program `<variant>`: `<reason>`. `<fix>` Nothing was recorded.", one of: no debug probe found (`--debug-probe` or user config), fix "connect the probe over USB or name it with `--debug-probe <id>`"; write refused (`protected`) at `<address>`, fix "the chip's read-out protection is set (option bytes); clear it with the chip maker's programming tool, which at level 1 mass-erases the image (the provisioning tool is v0.5, decision Q23)"; read-back mismatch at `<address>`, fix "check the probe connection and run `qz flash` again" |
| `M00115 carry_would_change` | [10. Tools](../10_tools/README.md) (under `--readonly`, except in `lithos reproduce`, a committed carry or pinned lock line that would differ, or an unlocked result carry absent under `check --release --readonly`; exit code 4); not waivable; template: "`--readonly`: carry `<subject>` `<name>` would change (`<field>`: `<old>` -> `<new>`), or is absent at release (reason `absent`). Run `lithos test <subject>` (result carry), `lithos derive <subject>` (unlocked derived carry) or `lithos derive --relock <subject>` (locked carry) locally and commit the diff; CI writes nothing." |
| `M00116 host_date_behind` | [10. Tools](../10_tools/README.md) (the host UTC date is earlier than the `appended_at` date of the newest ledger-store entry the committed ledger-index line names, or, in a release build, earlier than the `as_of` date of the release record it reads; a wrong-clock guard, not an adversary control; decision N14-L697); not waivable; template: "host date `<d>` is earlier than `<d2>`, the date of <ledger-store entry `<seq>` that the committed ledger index names \| release record `<path>`>; fix the host clock, or run on a host whose clock is right. `--as-of` applies only under `--readonly`." |
| `M00117 package_unknown` | [10. Tools](../10_tools/README.md) (a `[dependencies]` version the installed toolchain does not carry and no `path` names); not waivable; template: "`<package>` `<version>` is not in this toolchain and no `path` names it. Install the toolchain release that carries it, or name the package directory (decision Q92: v0 ships no installer and no registry)." |
| `M00118 store_hash_mismatch` | [10. Tools](../10_tools/README.md) (a blob from `.lithos/store/` or the ledger store hashes to other than the citing hash, or its length differs from the citing `bytes`; the citing carry is refused and the cell grades nothing); not waivable; template: "store blob `<uri>` hashes to `<h2>`, cited as `<h>`. Restore it from a trusted copy; a `uri` is a hint, never an identity." |
| `M00119 as_of_without_readonly` | [10. Tools](../10_tools/README.md) (`--as-of` given to a run that writes, that is, without `--readonly`; any verb that accepts `--as-of` refuses it without `--readonly`); not waivable; template: "`--as-of` judges expiry on another date and applies only under `--readonly`. Re-run with `--readonly`, or drop `--as-of`." |
| `M00131 tag_date_behind` | [10. Tools](../10_tools/README.md) (a tagged-tree `--readonly` run reads the tagger date of the annotated tag on `HEAD` as its date, decision N14-L359, and that date, as a UTC date, is earlier than the `appended_at` date of the newest ledger-store entry the committed ledger-index line names; decision N14-L697); not waivable; template: "tag `<name>` is dated `<d>`, earlier than `<d2>`, the date of ledger-store entry `<seq>` that the committed ledger index names; re-create the annotated tag with a correct tagger date on a host whose clock is right." |

| Code | Owner and trigger |
|---|---|
| `P00101 producer_input_unsupported` | [10. Tools](../10_tools/README.md) |
| `P00201 adapter_hash_mismatch` | [10. Tools](../10_tools/README.md) (an external evidence adapter whose tool or parser binary, or a pinned `data` file, does not match its pinned hash; 4.7) |
| `P00202 adapter_output_unparsed` | [10. Tools](../10_tools/README.md) (an adapter parser that does not yield canonical carry text; 4.7) |
| `P00203 adapter_field_unmapped` | [10. Tools](../10_tools/README.md) (a tool output field absent from the adapter's `fields` and `ignore` lists, a mapped carry record the output does not supply, or a missing validity record of the carry kind; 4.7) |
| `P00204 adapter_posture_exceeded` | [10. Tools](../10_tools/README.md) (an adapter declaring `max_posture` above `attested(..)`, or `model_derived` with no checker, or `carry = "bench_result"` on an adapter not declared `kind = "lab_report"`; 4.7) |
| `P00205 adapter_undeclared` | [10. Tools](../10_tools/README.md) (`derived adapter.<id>(..)` naming no manifest table; 4.7) |
| `P00206 adapter_tool_unlisted` | [10. Tools](../10_tools/README.md) (an `attested` carry at release from a tool not listed in `policy { admit_attested: [..] }`; 4.7) |
| `P00207 adapter_escape` | [10. Tools](../10_tools/README.md) (an adapter tool that writes outside its scratch output directory or reaches any network endpoint its workspace `[adapters.<id>]` entry does not grant, or under `--readonly` without `--licensed` any endpoint; 4.7) |
