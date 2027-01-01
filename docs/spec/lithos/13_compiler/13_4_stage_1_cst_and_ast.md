Up: [13. Compiler architecture](README.md) | Prev: [13.3 Stage 0: the fact base](13_3_stage_0_fact_base.md) | Next: [13.5 Stage 2: the typed IR and the type spine](13_5_stage_2_typed_ir.md)

# 13.4 Stage 1: lossless CST and AST

Status: current

## The CST

`regolith-syntax` owns the one lexer ([lithos 3.2](../03_syntax/3_2_lexical_grammar.md)). The CST it feeds is lossless: comments, blank lines and spaces are trivia attached to tokens, so `lithos fmt` and `lithos view` work from the same tree the compiler checks.

| Property | Rule | Why |
|---|---|---|
| Lossless | concatenating the token and trivia text of the tree reproduces the source bytes: `print(parse(lex(b))) == b` for every input `b` | `lithos fmt` is the single canonical writer ([lithos 3](../03_syntax/README.md), principle 10); a layout rewrite must provably change only trivia |
| Error-tolerant | `lex` never fails (a bad byte becomes an error token, `R10101 lexical_invalid`); a parse error becomes an error node that spans the bad tokens, and parsing resumes after the next `;` or balanced `}` at the nesting depth of the error, or at an item head that starts a line, whichever comes first | one run reports every syntax error in a file, and later stages still check the items that did parse |
| Trivia classes | `//` plain, `///` item doc, `//!` scope doc ([lithos 3.2.1](../03_syntax/3_2_lexical_grammar.md)) | doc comments attach to items; plain comments are visible to `lithos fmt` only |
| Lexical table | as lithos 3.2 Encoding defines it, trivia included ([lithos 3.2](../03_syntax/3_2_lexical_grammar.md)) | a violation is a lexical error token, not a silent repair |
| Literals | decimal literals lex as exact rationals; quantity literals carry their unit symbol as a token (one unit lexer, shared with `regolith-units`); `a..=b` and `a..b` are intervals, `[..]` is always a vector, matrix or list (CANON K15) | stage 2 never sees a binary float ([lithos 4.2](../04_regolith/4_2_number_model.md)) |
| Canonical layout | the layout `lithos fmt` writes is the lossless CST plus the layout table of [lithos 3](../03_syntax/README.md); a trailing `;` after a `}` body is dropped (decision U-D67) | one canonical form, one writer |

Guidance: the first-party compilers use a green/red tree in the Rowan style (immutable, position-independent, shared green nodes; red cursors with parent links and offsets), as quartzite states ([quartzite s29](../../quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/00_29_compiler_pipeline_stages_what_each_ir_feels_l.md), 29.2). Another representation is conforming as long as it is lossless.

## The AST

Lowering the CST to the AST drops trivia and keeps spans. Every node points back to the byte range of the CST it came from, so every diagnostic, `why` row and view cell can name a source location.

| Element | AST form | Checked here |
|---|---|---|
| Declaration | the PEG rule `item` of [grammar.ebnf.md](../03_syntax/grammar.ebnf.md) (a head word, a name unless the head is registered nameless, or registered `either` and followed by a comparison such as `require x <= y;` (grammar.ebnf.md, `<NAMELESS>`), then the parts of [lithos 3.3](../03_syntax/3_3_declaration_grammar.md)) | the keyword is registered by this product (13.1); the body grammar matches the keyword; a foreign product's item head at item start is `R10204 keyword_foreign`; a G word in a name position is `R10102 reserved_word_as_name` |
| Directive | attached to its target item or scope; `#[allow(..)]` lowers to one `Waiver{slug, site, because, expires}` record ([lithos 4.6](../04_regolith/4_6_obligation_spine.md)) | the directive is known (`R10202 directive_unknown`) and legal on its target (`R10203 directive_target_invalid`) ([lithos 3.2.2](../03_syntax/3_2_lexical_grammar.md)) |
| Doc comment | attached to its item; fenced examples become test items | doc text never reaches proof, grade or hash except through the doc carry ([lithos 3](../03_syntax/README.md)) |
| `use` header | `product:subject[@rev].name as alias`; `@` only on the two subject forms of CANON K1, a cuprite board `cuprite:<board>@<rev>` and a galena target kit `galena:kit.<family>@<version>` (the PEG `SEG` admits `@` on any segment; `@` on any other segment is `R10201 syntax_unexpected`, a stage 1 CST check, decision N14-L324); `#fit=<n>` only on a `#fit` subject (CANON K1) | spelling only; resolution is stage 2 |
| Tier gate | a construct outside the tier this compiler implements is parsed and refused | `Q10001 tier_construct_not_in_tier`, `G10001 construct_outside_tier`, `C10001 construct_outside_tier`, `H10001 construct_outside_tier`, `F10001 construct_outside_tier` (decision Q153; one stage-1 code per product, raised by its front end) |
| Retired spelling | parsed, flagged, and lowered to its replacement | `R10317 bracket_as_interval`, `R10318 retired_distribution_word`, product equivalents |
| Foreign layer | parsed and refused | `R10319 proto_layer_foreign` |
| Ragged wave literal | parsed and refused | `R10320 wave_lanes_ragged` |

The word-class check runs at lowering: the AST knows each word's position (item start, after an introducer, after `.`) and reads the word classes from the keyword table compiled into `regolith-syntax` from `registry/keywords.tsv` (13.1), never from a list in [lithos 3](../03_syntax/README.md).

## The semantic hash

`regolith-syntax` also owns the one semantic normaliser, `semantic_hash(item, ctx)` (CANON K7, decision U-D8): the six steps of [CANON](../registry/CANON.md) K7 over the K7 Tag table (CANON; inside a `board` body the elided `board.` prefix is made explicit before hashing, decision U-D46). Every product calls this one function for `body_hash`, `term_hash`, `expr_hash` and `bounds.when`. The normaliser version is recorded inside the numeric profile header, so a normaliser change stales exactly the hashes it changes. The function is defined in `regolith-syntax` and called at stage 2: its input is the AST item plus a resolver (`ctx`, the qualified path of each identifier and the unit table) that `regolith-tir` supplies; no hash exists before stage 2 (decision N14-L202).

**Guarantee.** After stage 1, every item has a resolved syntactic shape, a span and its attached directives and docs. Every retired spelling has been reported with its fix-it, and the fix-it is the rewrite `lithos fmt` applies. No name has been resolved yet, and no value has a type.
