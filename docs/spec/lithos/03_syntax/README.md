Up: [lithos specification](../00_README.md) | Prev: [2. Boundaries](../02_boundaries/README.md) | Next: [3.1 Principles](3_1_principles.md)

# 3. One syntax

Status: current

**In one paragraph.** The five lithos languages (quartzite, galena, cuprite, hematite, fluorite) share one lexer, one declaration shape, one directive sigil, one spelling for every quantity, interval, tolerance, import, carry, obligation and waiver, and one naming rule; a reader who knows one of them can read the others. The base grammar is brace-delimited and semicolon-terminated with no significant indentation or line ends (four rules read adjacency: a unit suffix, `#(`, a `<` that opens type arguments, a literal's sign): `keyword name<params>(args): Type clauses { body }`, `#[directive]`, `?T` (a value of type `T` that may be absent), `T!E` (a `T` or an error), `orelse` and `catch`, `a..=b` intervals, `x +/- d` tolerances, and registered diagnostic codes printed `<code> <slug>` with a fix-it. Each language keeps a short, listed set of idioms its domain demands (3.7); everything not listed is spelled the family way, and [3.A](3_a_retired_spellings.md) lists every retired spelling with its replacement.

**Ownership.** regolith owns the lexer, the literal grammar, the unit table, the shared declaration forms and the shared term grammar (library `regolith-syntax`, [lithos 4](../04_regolith/README.md)); each product registers its keyword table, body grammars and restrictions with it ([lithos 13](../13_compiler/README.md), front-end registration). The binding shared rows are [CANON](../registry/CANON.md): K1 (subject and id spellings), K7 (the one semantic-hash normaliser over the AST this chapter defines), K15 (interval spelling), K22 (unit table), K30 (code spelling and numbering), K34 (the relation, `progress`, `unmodelled` term, `source(proof(..))`, `retire` level and `premise` productions) and K36 (`computed_from` on every value carry). This chapter presents them and cites them by number; where a sentence here and a CANON row disagree, the CANON row is the rule.

New to programming languages? Read 3.2 for the shared spelling only, then the first example of 3.4. Two words used throughout: the **lexer** is the part of a compiler that splits source text into words (tokens), and a **sigil** is a symbol that marks a form, here `#` in `#[name]`.

| Section | File | Contents |
|---|---|---|
| 3.1 | [3_1_principles.md](3_1_principles.md) | the eleven principles every language follows |
| 3.2 | [3_2_lexical_grammar.md](3_2_lexical_grammar.md) | the shared lexical grammar: encoding, word classes, literals, units, operators, precedence, `fmt` layout; 3.2.1 comments and documentation; 3.2.2 directives and the profile rule |
| 3.3 | [3_3_declaration_grammar.md](3_3_declaration_grammar.md) | the shared declaration grammar and the table of shared forms |
| 3.4 | [3_4_quantities.md](3_4_quantities.md) | quantities, units, intervals, tolerances, distributions, uncertainty (`.wc`, `.stat`, `.q`, `.sens`, `.nominal`), claim bounds and refusals |
| 3.5 | [3_5_type_spine.md](3_5_type_spine.md) | the type spine (representation, dimension, kind, domain, frame, band) and its refusals |
| 3.6 | [3_6_shared_forms.md](3_6_shared_forms.md) | imports, carries, derived values, obligations and waivers, relations and terms (CANON K34), provenance, protocols, waves, refinement, mates and datums, queries, life and drift, views and the CLI surface |
| 3.7 | [3_7_per_language_idioms.md](3_7_per_language_idioms.md) | one program per language and the table of its idioms, each with its reason |
| 3.8 | [3_8_decisions_applied.md](3_8_decisions_applied.md) | the decisions this chapter applies, one line each |
| 3.A | [3_a_retired_spellings.md](3_a_retired_spellings.md) | every retired spelling and its replacement; homonyms (one word, two jobs) |
| grammar | [grammar.ebnf.md](grammar.ebnf.md) | the consolidated EBNF of the shared lexical and declaration grammar |
| keywords | [keywords.md](keywords.md) | the keyword registry of all six facets: word, language, meaning, guessability note |

Reading order: 3.1, 3.2 (first-reading rows), the first example of 3.4, then 3.6 Imports and The carry. The product chapters cite 3.3 to 3.6 by section; [keywords.md](keywords.md) is reference.

Up: [lithos specification](../00_README.md) | Prev: [2. Boundaries](../02_boundaries/README.md) | Next: [3.1 Principles](3_1_principles.md)
