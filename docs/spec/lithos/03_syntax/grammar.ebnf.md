Up: [3. One syntax](README.md) | Prev: [3.A Retired spellings](3_a_retired_spellings.md) | Next: [Keyword registry](keywords.md)

# Shared grammar (closed PEG)

Status: current

This file is the grammar of every lithos source file. It is a parsing expression grammar (PEG): every nonterminal is defined in this file, every production is reachable from `file`, none is left-recursive, and the fenced block tagged `peg` below is loaded and run by `tools/grammar/check_grammar.py` on every fenced example of the handoff (Specification checks, below). Status: `tools/grammar/` was imported from the research tree (decision N14-L307, amending N14-L225); it runs on every fence and the conformance corpus, its baseline is empty, and it is a blocking CI gate (N14-L442). `regolith-syntax` ([lithos 4](../04_regolith/README.md)) may be written by hand; it must accept and refuse the same strings as this grammar with the same registry tables, and on a refused string it must report the code and position that the Refusals section below selects. Until `check_grammar.py` runs in this repository's CI, that equivalence is the intent, not a verified fact (decision N14-L263), so a string on which `regolith-syntax` and this file disagree is a specification defect, settled by a decision row that changes this file or the parser, never by either side alone; the accept and refuse corpus of every X, L, T and W rule (Rules the grammar encodes) is the first deliverable of the rebuilt checker, kept apart from the fenced examples.

The grammar fixes shape and words: tokens, brackets, separators, operators and precedence, and in every head, clause and statement-start position a word of the product's registry tables (never any word). Words come from the registry ([keywords.md](keywords.md), generated from `registry/keywords.tsv`): a product registers its item heads, clause words and type qualifiers, and regolith registers the unit table (CANON K22). A product grammar (quartzite 2, galena 6.3 to 6.8, cuprite 7.3, hematite 13.1, fluorite 5.1) restricts these productions and names its words; it never adds a token, a literal, an operator or a bracket form. Where a product section restates a shared production, the restatement must derive the same strings; the specification checker runs the shared grammar on every tagged fence, and a product grammar section is reviewed against it. The relation and term forms are CANON K34; on any difference CANON wins.

## Notation

`name := e` defines; `a | b` is ordered choice (the first alternative that matches is taken, and a later failure does not come back to try another); `[e]` optional; `e*` zero or more; `e+` one or more; `( )` groups; `"x"` a terminal; `/../` a regular expression; `!e` succeeds when `e` does not match, consuming nothing; `&e` succeeds when `e` matches, consuming nothing; `^e` means `e` starts here with no trivia before it; `<TABLE>` matches one word of a registry table; `//` starts a note.

A rule whose name is in UPPER CASE is lexical: nothing is skipped inside it. Every other rule is syntactic: trivia is skipped before each terminal and before each lexical rule it uses. Trivia is spaces, LF, CR before LF, TAB and comments (`//` plain, `///` doc for the next item, `//!` doc for the enclosing scope; no block comments); the lossless CST keeps it (`print(parse(b)) == b`). A terminal that ends in a letter, digit or `_` matches only when the next character is none of those.

## Registry tables

| Table | Content | Source |
|---|---|---|
| `<HEAD>` | the item heads of the file's product, kernel heads included; an item takes exactly one head word; a control, jump or expression word is never a head (it is a terminal of the grammar, position `control`, or a `<LEAD>` word: `try g();`, `assert x > 0;`, `defer f();` are statements) | keywords.tsv rows with position `head` |
| `<HEAD2>` | the two-word heads, one entry each (`pure fn`, `const fn`, `producer fn`, `anytime fn`, `interrupt fn`, `syscall fn`, `thread fn`, `no_trap fn`, `extern region`, `region split`, galena `crossing module`, kernel `require progress`); the two words are separated by spaces or tabs | rows with position `head2` |
| `<NAMELESS>` | the heads that may stand without a name (`boundary { }`, `policy { }`, `runtime { }`, `require x <= y;`, quartzite `atomic { }` and `atomic budget 2us { }`, one statement that needs no `;`); a nameless head is never followed directly by `within` (`atomic within 1us { }` stays refused and is `Q10315 spelling_body_within_for_budget` by Refusals step 6; decision N14-Q182); after such a head, a path or call followed by a comparison operator (`require x <= y;`, `require a.b <= c;`, `require f(x) <= c;`) is the nameless form, tried before `named`, so the first word is never taken as a name; a named row of such a head writes its name before `:` (`require v_max: v.wc.hi <= 3.6V;`) | rows with position `head` and `naming` `nameless` or `either` |
| `<LEAD>` | the clause words that may start a statement (`why`, `alive`, `watch`, `todo`, `assume`, quartzite `assert` `defer` `await` `yield`, galena `assert` `cover`) | rows with position `lead` |
| `<FOREIGN_HEAD>` | the heads of the other four products that are not heads of this one | rows with position `head` of the other products |
| `<CLAUSE>` | the clause words of the file's product, kernel clause words included (the general set of 3.6, Clauses, records and fact slots: `source proved_by proves evidence given at over within when case from on role assumed refines`), store-mode words included, and every word of `<FACT>`; a clause word written tight before `.` is a path root, not a clause; where a value may start (after `=`, after a declaration's `:`, in a clause argument, at a statement start) a clause word followed by `.`, `(`, `[` or a binary operator (`+ - * / % & | ^`, `and`, `or`, `orelse`, `catch`; `-` counts only when not glued to a digit: `count -1` is the clause `count` with argument `-1`, so `let n = count -1;` declares `n` with no value and the clause `count(-1)`, while `let n = counter -1;`, where `counter` is no clause word, is a subtraction refused by `R10207 operator_whitespace_asymmetric`; write `count - 1`) is a name, and after the `=` of a declaration one followed by `;` or a comparison is a name too (`let n = count + 1;`, `let n = count;`, `let on_now = level == true;`) | rows with position `clause` or `callee`, plus `<FACT>` |
| `<FACT>` | the fact words of the pinned `std.facts@n` (3.6, Clauses, records and fact slots): the words of the positional fact slot of a tabular row (`register`, `field`, a regmap entry, `region`, `addrspace`, a profile `part` or `bus` line), such as `ro rw wo w1c bank burst latched retained`. They are data, loaded before the parse like the unit table, so a new part fact is a `std.facts` row and never a grammar edit. In the PEG a fact word is a clause word; CST check 14 holds it to its slot | `registry/facts.tsv`, shipped as `std.facts@n` |
| row kinds | not a PEG table: the closed set of exported obligation row kinds (`hard_fault`, `heartbeat`, `duty_max`, `phase_limit`, `progress`, `drive_limit`, `part_temp`, `dead_time`, `one_shot`, `loaded`; 3.6, Obligations). The PEG parses `require <word> [<subject>]: ..` for any word (`row_item`, `named`); CST check 15 resolves the word | `registry/row_kinds.tsv`, shipped as `std.rows@n` |
| `<QUAL>` | type qualifiers: `out`, `in`, `inout`, `shared`, `wrapping`, `secret`. The access words `rw`, `ro`, `wo`, `w1c` are no longer qualifiers: they are fact words written after the type in both quartzite and galena (the shared register row, 3.6; decision N14-L351) | rows with position `qualifier` |
| `<UNIT>` | lexically any word glued to a number or inside `[..]`; the word is resolved by CST check 10 against the unit table (whole symbol first, a power included as in `Nm^3`, then one binary prefix `Ki Mi Gi Ti` on a `binary` symbol, then one SI prefix `y z a f p n u m k M G T P` on an `si` symbol; a whole symbol shadows its prefix split: `min`, `cd`, `dB`, `mil`), plus the module `unit` aliases of the file | regolith unit table (CANON K22); its symbol set is `registry/units.tsv` |

A word of another product's `<HEAD>` at item start is `R10204 keyword_foreign`. A word in a head or clause position that is in no table is `R10212 keyword_near_miss` when it is a near miss of a registered word (Refusals, near-miss test), else `R10201 syntax_unexpected`. The codes are selected by the refusal productions of section 7.

## Grammar

```peg
// ---- 1. Lexical rules (UPPER case: no trivia inside) ----
EOF         := !/[\s\S]/
WORD        := /[A-Za-z][A-Za-z0-9_]*/
KW          := "and" | "or" | "not" | "in" | "before" | "after" | "implies" | "true" | "false" | "none" | "auto"
             | "use" | "let" | "const" | "orelse" | "catch" | "try" | "else" | "within"
NAME        := !KW WORD
MEMBER      := /[A-Za-z0-9][A-Za-z0-9_]*/                 // after "." any word; a pin number (j3.3) or frame code (.8n1) may start with a digit
LABEL       := WORD                                   // before ":" in an argument list and after "." any word is legal, any case
DIGITS      := /[0-9]+/
DEC         := /(?:0(?!x[0-9A-Fa-f]|b[01])|[1-9][0-9]*(?:_[0-9]+)*)(?![0-9_])(?:\.[0-9]+(?:_[0-9]+)*)?(?:[eE][+-]?[0-9]+)?/
HEX         := /0x[0-9A-Fa-f]+(?:_[0-9A-Fa-f]+)*(?![0-9_])/
BIN         := /0b[01]+(?:_[01]+)*(?![0-9_])/
CODE        := /0[0-9]{3,4}(?![A-Za-z0-9_.])/         // EIA package code; value of a `size` key only (checked on the CST)
DATE        := /[0-9]{4}-[0-9]{2}(?:-[0-9]{2})?(?![A-Za-z0-9_])/   // only directly after "@"
STATE       := /[A-Z][A-Za-z0-9]*(?![A-Za-z0-9_])/      // a state of a handle: the case of a type name (X1), so it is never an index
UNIT        := <UNIT> | "%"
UNIT_SUFFIX := UNIT !/[\/^][A-Za-z(]|\^/                   // one symbol; a bare compound (400mm^2, 0.5L/s) is R10104 unit_compound_suffix
UNIT_EXPR   := UNIT_TERM (/[*\/]/ UNIT_TERM)*
UNIT_TERM   := (UNIT | "1") [/\^-?[0-9]+/ | /\^\([0-9]+\/[0-9]+\)/] | "(" UNIT_EXPR ")"
NUMBER      := (HEX | BIN | CODE | DEC ["[" UNIT_EXPR "]" | refuse_compound | UNIT_SUFFIX] | refuse_zero) !/[A-Za-z_]/   // nothing word-like glued after a number is a clause
STRING      := /"(?:[^"\\\n{}]|\\["\\nrt0{}]|\\x[0-9A-Fa-f]{2}|\{(?!(?:and|or|not|in|before|after|implies|true|false|none|auto|use|let|const|orelse|catch|try|else|within)[.:}])[a-z][a-z0-9_]*(?:\.[A-Za-z0-9_]+)*(?::(?:\.[0-9]+(?:[A-Za-z%][A-Za-z0-9_%]*|\[\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+\/[0-9]+\))?\)*(?:[*\/]\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+\/[0-9]+\))?\)*)*\])?|[A-Za-z%][A-Za-z0-9_%]*|\[\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+\/[0-9]+\))?\)*(?:[*\/]\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+\/[0-9]+\))?\)*)*\]))?\})*"/
PRODUCT     := "quartzite" | "galena" | "cuprite" | "hematite" | "fluorite"
SEG         := WORD ["@" (DATE | WORD | DIGITS)] ["[" DIGITS "]"]
SUBJECT     := PRODUCT ":" SEG ("." SEG)* ["#fit=" DIGITS]          // CANON K1; no trivia inside; "#fit=" is the only "#key="

// ---- 2. Files, entries, items ----
file        := inner_attr* entry* EOF
inner_attr  := "#![" path [call_args] "]"
attr        := "#[" path [call_args] "]"
entry       := attr* (use_decl | control | chain_item | commit_group | migrate_group | retired_line | item | spread sep | k34_term sep | keyed | statement | refusal)   // a spread is legal in every record and typed-noun body (3.3 L6); the trailing entry `source "..",` is retired (N14-L347): `refuse_provenance`
locator     := STRING | postfix | "(" locator ")"
sep         := "," | ";" | &"}" | EOF
use_decl    := "use" (SUBJECT | path ["@" (DATE | WORD)]) ["." "{" LABEL ("," LABEL)* [","] "}"] ["as" NAME] ["assumed"] ["over" postfix] ";"   // `over <driver>`: a galena regmap import names its bus driver (N14-M214); `assumed`: the import mark of a package data path whose `.assumed` rows the file reads (N14-L366)
item        := !jump !("series" ^/[ \t]+/ NAME ";") &((<HEAD2> | <HEAD>) (destructure | !head_stop)) (<NAMELESS> [STRING] &(postfix relop) unnamed | row_item | head_word named | <NAMELESS> [STRING] !"within" unnamed)   // one head word; a name never becomes a second head; a comparison after a nameless-capable head is nameless; no `within` directly after a nameless head (N14-Q182)
row_item    := "require" ^/[ \t]+/ NAME ^/[ \t]+/ !(<CLAUSE> !/\s*[:.\[]/) postfix colon_value   // an exported obligation row with a subject: `require part_temp u1: <= 85degC ref .pad ..;` (3.6; N14-L346); a subject that spells a clause word and is followed by `:`, `.` or `[` is a subject (`require part_temp q: ..` for a part named `q`); the first word is a row kind (CST check 15); a row with no subject (`require hard_fault: ..`) parses by `named`
head_word   := <HEAD2> | <HEAD> [STRING (<HEAD> | &<CLAUSE>)]          // `pure fn`, `crossing module`; `export "C" fn`, `extern "C" from ..`
chain_item  := refuse_series_short | &("series" ^/[ \t]+/) <HEAD> ^/[ \t]+/ node_src ("->" node_src)+ ";"   // cuprite `series` (v0.5, 7.21): only where `series` is a registered head
commit_group := "commit" brace "at" postfix ";"             // quartzite 20.1, CANON K25: the writes applied together at one event
migrate_group := "migrate" &"(" call_args brace sep         // quartzite 25, decision N14-Q168: `migrate(from: 2) { gain: old.gain, offset: 0mV }` in a `layout` body; the braces are a record of the current version's fields (`old` names the version-2 record, a path), so they parse as `keyed` entries; quartzite only (Restrictions by product)
retired_line := "mux" ^/[ \t]+/ NAME ":" type clause* sep   // the retired quartzite sensor mux: parses so that stage 2 refuses it (`Q20307 spelling_sensor_shared_mux`, N14-L442)
destructure := "(" (NAME | "_") ("," (NAME | "_"))+ ")"       // destructuring only: there is no tuple type or value
named       := name ("," NAME)* [elab] [type_params] [params] ["->" type [call_args]] (colon_type | colon_value | tail)   // `state a, b: T` declares several names
unnamed     := [!(<CLAUSE> !/\s*(?:[.(\[+*\/%&|^]|-(?![0-9.>])|and\b|or\b|(?:orelse|catch)\b)/) value] tail                  // only after a <NAMELESS> head (`boundary { }`, `require x <= y;`)
head_stop   := /=(?!=)|[.(\[,;:]/ | binop
name        := destructure | refuse_underscore | NAME ("." LABEL)* ["[" expr "]"] ["@" unary]
colon_type  := ":" type [call_args] tail
colon_value := ":" [!(<CLAUSE> !/\s*(?:[.(\[+*\/%&|^]|-(?![0-9.>])|and\b|or\b|(?:orelse|catch)\b)/) value] tail
tail        := [relop value | "<->" value] iclause* (brace suffix* [":" value ";" | "=" value ";" | ";"] | "=" [!(<CLAUSE> !/\s*(?:[.(\[+*\/%&|^;<>]|[=!]=|-(?![0-9.>])|and\b|or\b|(?:orelse|catch)\b)/) value] clause* (brace suffix* [";"] | ";") | ";" | refuse_clause)
clause      := "within" range | "in" range | "forall" NAME ":" type | !KW !(WORD ":") <CLAUSE> !^"." [call_args | brace | relop expr | clause_arg]
iclause     := "within" range | "in" range | "forall" NAME ":" type | "step" &"budget" | "wrap" &("filter" "(") | "filter" &"(" call_args | !KW !(WORD ":") <CLAUSE> !^"." [call_args | brace &"{" | relop expr | clause_arg]
suffix      := "assumed" call_args | "source" locator     // the kernel clauses that may follow a closing "}"; a `source` here covers every field of the record without its own (3.6, Provenance; N14-L347); a product trailer (cuprite 7.3a rule 4: `leak_allowed`, `safe`) parses as the next statement and ends with `;`, and the product binds it to the item before it
clause_arg  := !(<CLAUSE> !/\s*(?:[.(\[+*\/%&|^]|-(?![0-9.>])|and\b|or\b|(?:orelse|catch)\b)/) expr (("->" | "<->") !(!SUBJECT NAME ":") expr)*   // a clause argument never swallows the next labelled chain node
brace       := "{" entry* "}"
keyed       := key ("," key)* ":" (brace | <QUAL> brace | &qualifier type | &("[" expr "]" ^/[A-Za-z?&\[(]/) type | value) clause* ["=" expr clause*] [brace suffix*] sep | NAME brace [sep]
key         := refuse_underscore | "_" | (LABEL | DIGITS) ["[" expr "]"] ("." LABEL)* [call_args] ["@" unary]   // a digit key names a connector position (`positions: { 1: .. }`); `@ off` is the offset of a regmap entry (`data @ 0x10: u8 wo = 0x00;`, N14-L351)
spread      := ".." postfix
statement   := place assign_op value sep | node_src ("->" node)+ [brace] sep | <LEAD> !^"." [!(<CLAUSE> !/\s*(?:[.(\[+*\/%&|^]|-(?![0-9.>])|and\b|or\b|(?:orelse|catch)\b)/) !head_stop value] clause* [brace] sep | !(!jump <HEAD> /[;,]/) value [clause+ [brace]] sep   // a <LEAD> word starts a statement (`why "..";`, `alive;`); an expression statement is a value with registered clauses
place       := destructure | "_" | postfix
assign_op   := /=(?!=)/ | ":=" | "+=" | "-=" | "*=" | "+|=" | "-|=" | "*|=" | "+%=" | "-%="   // ":=" is the register-field store (quartzite 2.6, galena 6.8): a bus write, never a binding
node        := &(<CLAUSE> ^/[ \t]+/ NAME) clause+ [brace] | node_src          // a clause-led node only after an arrow: `e -> run t(..) budget c`
node_src    := [NAME ":"] (type &("{" | "->" | WORD) | postfix) clause* [brace suffix*]   // `-> pg1: Meter { .. } source "gauge datasheet" -> ..`
control     := ["hardened" &"if"] "if" expr brace ("else" "if" expr brace)* ["else" brace] [";"]
             | ("for" | "forall") (NAME | "_") "in" expr brace | "while" expr clause* brace | "loop" clause* brace | match_expr [";"]
             | ("within" | "after") range brace [("orelse" | "catch") brace] [";"]      // quartzite 13: a timed block; which of the two words is right is a stage 2 question (quartzite 15.5)

// ---- 3. Lists ----
elab        := refuse_elab_empty | "#(" elab_arg ("," elab_arg)* [","] ")"                 // never empty: a module with no parameter writes no "#( )"
elab_arg    := LABEL (":" (type &("," | ")" | "where") | expr) | &"where") ["where" expr]   // a kindless parameter parses; stage 2 refuses it (`G20102 missing_width_kind`)
type_params := ^"<" NAME [":" type] ("," NAME [":" type])* [","] ">"
params      := "(" [param ("," param)* [","]] ")"
param       := ".." [postfix] | refuse_underscore | !SUBJECT LABEL ":" type clause* [brace] &("," | ")") | arg   // `[brace]`: a port attribute record in a module parameter list (`hb: bool at async(hb) { role: .heartbeat }`, galena 6.3, GA-40); CST check 3 reads it as a record
call_args   := refuse_arg_order | "(" [(parg ("," parg)* ("," narg)* | narg ("," narg)*) [","]] ")"   // positional first, then named
arg         := narg | parg
parg        := ".." !"=" [postfix] | !(!SUBJECT LABEL ":") (brace | value) clause*      // "..x" spread: positional, so written first
narg        := !SUBJECT LABEL ":" (brace | value) clause*
value       := relop expr | arrow
arrow       := expr (("->" | "<->") expr)*
list        := "[" [elem ("," elem)* [","]] "]"
elem        := [LABEL ":"] (brace | value) clause* [brace]

// ---- 4. Expressions (loosest first) ----
expr        := propagate [("orelse" | "catch") (brace | propagate)]      // one handler, and it binds no name: `orelse` for an absence, `catch` for an error (quartzite 15.5, N14-M265)
propagate   := ["try" | "await" !/\s*(?:[+*\/%&|^=<>;,)\]}:]|and\b|or\b|(?:orelse|catch)\b)/] deadline   // `(await e within d) catch ..` (quartzite 21.1); `await` before an operator is a name
deadline    := pipe ["within" range]                    // one node: a duration is a deadline, an interval is containment
pipe        := implication (("|>" | "!>") implication)*
implication := temporal implication | logic [("implies" | "until") logic [refuse_temporal_mix]]   // looser than and/or/not; does not chain or mix
logic       := relational [("and" relational)+ | ("or" relational)+] [refuse_andor]   // and/or never mix without parentheses
relational  := refuse_bitmix | bitwise !relop | band [relop band [refuse_chain]]      // comparisons do not chain; a bitwise chain beside a comparison needs parentheses
relop       := "==" | "!=" | "<=" | ">=" | "<" !^"-" | ">" | "in" | "before" | "after" | "conforms" | "matches"
bitwise     := unary (("&" !^"&" unary)+ | ("|" !">" unary)+ | ("^" unary)+ | ("<<" unary)+ | (">>" unary)+)   // one operator kind per chain
band        := range ["+/-" ("auto" | unary)] ["~" postfix] ["@" support]   // "@ support": frequency support
support     := concat ("..=" | "..") [concat] | ("..=" | "..") concat      // always a range: `@ 0Hz..=1kHz`; `x @ 1kHz` (no range operator) is the postfix `@` (N14-L262)
range       := concat [("..=" | "..") [concat]] | ("..=" | "..") concat      // `a..b`, `a..`, `..=b` (an open end: `buf[..n]`, `age ..=1.5s`)
concat      := additive ("++" additive)*
additive    := multiplicative (addop multiplicative)*
addop       := "+|" !"=" | "-|" !"=" | "+%" !"=" | "-%" !"=" | "+!" | "-!" | "+" !/\/-|=|\+/ | "-" !/[>=]/
multiplicative := unary (mulop unary)*
mulop       := "/_" | "/^" | "/~" | "/!" | "/|" | "*|" !"=" | "*!" | ".*" | "./" | "*" !"=" | "/" | "%"
binop       := addop | mulop | relop | "&" | "|" | "^" | "<<" | ">>" | "++" | "->" | "and" | "or"
unary       := ("-" !">" | "not" | "~" | "&" !"&" ["mut"])* postfix
temporal    := "always" | "never" | "eventually" | "next"      // property layer: only inside require / expect bodies and galena property blocks (N14-L312)
postfix     := primary ("with" brace | "." MEMBER | call_args | "[" expr ((":" expr) | ("," expr)*) "]" | elab | "@" (DATE | unary !".."))*
primary     := lambda | if_expr | match_expr | query | SUBJECT | type_expr | list | refuse_unit_parens | "(" expr ["at" NAME] ")"
             | "+" ^(NUMBER | NAME) | "+/-" unary | NUMBER | STRING | "." brace | refuse_dot_number | "." !/[0-9]+(?:\.[0-9]+)?[A-Za-z]*(?![A-Za-z0-9_])(?<![0-9]n[0-9])/ MEMBER | "$" | "true" | "false" | "none" | "auto" | jump
             | "select" postfix | "derived" postfix | refuse_underscore | NAME
jump        := "return" [expr !/\s*(?:orelse|catch)\b/] | "break" | "continue"      // one handler there too: a second one behind it is refused (quartzite 15.5, N14-M265)
lambda      := "|" [NAME ("," NAME)*] "|" expr
if_expr     := "if" expr brace "else" (if_expr | brace)
match_expr  := "match" expr "{" [match_arm ("," match_arm)* [","]] "}"
match_arm   := ("_" | set_pat | band ("|" band)*) ["if" expr] "=>" (brace | expr)
set_pat     := "{" ["." MEMBER ("," "." MEMBER)*] ["," ".."] "}"     // quartzite 6: a set pattern on a `flags` value
query       := "(" "select" NAME "in" postfix "where" expr ["rank" "by" expr] ")"
type_expr   := NAME type_args                           // a "<" tight after a word opens type arguments in any position

// ---- 5. Types ----
type        := ["?"] type_post ["!" (type_post | "(" type_post ("|" type_post)+ ")" | "auto")]
type_post   := type_prim ("at" ("async" "(" NAME ")" | NAME) | "in" "frame" "." NAME | "+/-" ("auto" | unary) | "@" range)*   // `async(..)` is tried before `NAME` (ordered choice): with `NAME` first, `at async` took `async` as a domain name
type_prim   := refuse_unit_parens | "[" UNIT_EXPR "]" type_args | "[" [expr] "]" opt_prim | "&" ["mut"] opt_prim | qualifier type_prim
             | "(" type ")" | "void" | path [type_args] [states]
opt_prim    := ["?"] type_prim
qualifier   := <QUAL> &/\s*[A-Za-z\[&(?]/
path        := NAME ("." LABEL)* ["@" DIGITS !^/[A-Za-z0-9_]/]
type_args   := ^"<" type_arg ("," type_arg)* [","] ">"
type_arg    := LABEL ":" (list | band) | type ("|" type)* &("," | ">") | band
states      := ^"[" state_set ["->" exit_set] ("," on_exit)* [","] "]"     // `Valve[Closed]`, `Valve[Opening -> Open, on Stuck -> Fault]` (quartzite 19.1)
state_set   := "_" | STATE ("|" STATE)*                                      // `_`: any state before the arrow, no promise after it
exit_set    := "same" | state_set                                            // `same`: the state the handle came in with; after an arrow only
on_exit     := "on" outcome ("|" outcome)* "->" exit_set                   // an exit in a bracket with no arrow parses and is refused by CST check 16 (R2-03)
outcome     := "true" | "false" | "none" | "error" | "cancelled" | NAME | "." MEMBER    // cancelled: a wait inside the call was stopped from outside; `error` does not cover it

// ---- 6. Relations, claims and terms (CANON K34) ----
k34_term    := NAME ":" term_kind "on" postfix "=" band_expr "source" "(" source_ref ")" "retire" ":" retire_level ["corrects" "#fit=" DIGITS "because" STRING]   // lithos 4.4 Correction
term_kind   := "delay" | "add_out" | "gain" | "param" | "dyn"
band_expr   := "band" "(" ("+-" NUMBER | "expr" "(" expr ")" | range) ")" | "derived" | "exact"
source_ref  := STRING | "proof" "(" path ")" | SUBJECT | path
retire_level := "proof" | "sim" | "twin" | "bench" "(" NAME ")" | "identify" "(" NAME ")" | "premise" "(" NAME ")" | "closed" "(" "derived" ")"

// ---- 7. Refusals: never match while accepting; tried only by the diagnostic parse (Refusals, below) ----
refusal     := refuse_provenance | refuse_foreign | refuse_reserved | refuse_head
refuse_provenance := "source" locator sep                  // R10201 syntax_unexpected (the retired trailing record entry, 3.A, N14-L347; the kernel retired-spelling code once N14-L358 allocates it); fix-it moves the clause after the record's "}"
refuse_underscore := /_+[A-Za-z0-9][A-Za-z0-9_]*/             // R10106 name_case_invalid
refuse_temporal_mix := ("implies" | "until") logic             // R10205 precedence_undefined_between_groups
refuse_foreign  := <FOREIGN_HEAD> ^/[ \t]+/ (NAME | STRING)      // R10204 keyword_foreign
refuse_reserved := <HEAD> ^/[ \t]+/ KW !^/[A-Za-z0-9_]/        // R10102 reserved_word_as_name; the span is the KW
refuse_head     := !<HEAD> NAME ^/[ \t]+/ NAME                // near<HEAD>: R10212 keyword_near_miss, else R10201 syntax_unexpected
refuse_clause   := !<CLAUSE> NAME                              // near<CLAUSE>: R10212 keyword_near_miss, else R10201 syntax_unexpected
refuse_compound := UNIT /[\/^]/                               // R10104 unit_compound_suffix
refuse_zero     := /0[0-9]+/                                   // R10101 lexical_invalid
refuse_elab_empty := "#(" ")"                                  // R10209 elab_list_empty
refuse_arg_order := "(" (parg ",")* narg ("," narg)* "," parg  // R10210 argument_positional_after_named
refuse_andor    := ("and" | "or") relational                   // R10205 precedence_undefined_between_groups
refuse_bitmix   := bitwise relop                               // R10205 precedence_undefined_between_groups
refuse_chain    := relop band                                  // R10206 comparison_chained
refuse_unit_parens := "(" ")"                                 // R10208 unit_type_parens
refuse_dot_number := "." /[0-9]+(?:\.[0-9]+)?(?![0-9]*n[0-9])/   // R10101 lexical_invalid
refuse_series_short := "series" ^/[ \t]+/ node_src ";"       // R10201 syntax_unexpected (a series line names two or more nodes)
```

## Refusals

A rule whose name starts with `refuse_` is a refusal production. While deciding acceptance it never matches, so the language of the grammar is the language with every refusal alternative removed. A refused string is diagnosed by a second parse with the same tables:

Context of the temporal layer (decision N14-L312). The `temporal` alternative of `implication` and the infix `until` are enabled only inside the body of a `require` or `expect` row and of a galena `property` block; elsewhere the five words are names and the parser does not try them as operators. The fence above carries no context predicate yet (neither `tools/grammar` engine has one), so it over-accepts a temporal reading outside those bodies; where the fence and this paragraph differ, this paragraph decides. `loop` and `derived` are names wherever their own form does not parse.

1. F is the farthest position at which a terminal or table word failed in the accepting parse (failures inside `!e` and `&e` do not count).
2. The second parse is the same PEG run, except that each refusal production reached outside `!e` and `&e` is tried; when it matches, its rule name, start and end are recorded and it still fails (a refusal never consumes).
3. A recorded refusal is a candidate when it starts at or before F and no entry that parsed starts after it and at or before F. Among the candidates whose span reaches F, or, when there is none, among the entry-start refusals (the alternatives of rule `refusal`), the one that starts last is the diagnostic; on a tie, the first recorded.
4. The note after the rule gives the code. A note `near<TABLE>` applies the near-miss test to the first word of the match: the word is `R10212 keyword_near_miss` naming the registered word when the registry's `near_miss` column lists it for a word of TABLE, or when a word of TABLE is within one edit (words of up to six letters) or two edits (longer words), counting insertion, deletion, substitution and adjacent transposition, case ignored; a word of one or two letters is never a near miss, as the written word or as the suggestion; on a tie every tied word is named (at most three; `Did you mean model or module?`), a word sharing the first two letters first; otherwise it is `R10201 syntax_unexpected` at that word.
5. With no candidate the diagnostic is `R10201 syntax_unexpected` at F, with at most five expected items: first the separators `;`, `,` and `}` the parse accepts there, then words, then lexical items by name (`a name`, `a number`, `a string`; never a regular expression), then other symbols. Error tokens come first, with or without a candidate (they replace steps 3 to 5): the lexer never fails (3.2, Encoding), and a byte outside the lexical table of 3.2 Encoding (invalid UTF-8 and a CR not before LF anywhere, inside a string too; outside a string, a byte that is neither printable ASCII nor TAB, LF or CR) and a string the 3.2 Strings row refuses (the token starts at its `"`) are error tokens; the first error token of a file is the diagnostic in place of steps 3 to 5 when it starts at or before F, or anywhere in a file the parse accepts (before any CST finding): `R10101 lexical_invalid` at its first byte. Step 6 does not apply to it: its markers name words and characters, never an error token.

6. Product spelling codes. A product registers stage-1 codes for its retired spellings (quartzite 2.6). Most are emitted by their own check on an accepted parse; a code whose input the shared PEG refuses is selected only through a row below. After steps 1 to 5 have selected a shared diagnostic at position P in a file of that product, the first row whose marker holds replaces the code; the position and the span are kept and the message is the product code's. In a file of any other product, and where no row holds, the shared diagnostic stands. A refused input that matches no row keeps the shared code; a conformance refuse case for a product stage-1 code is valid only when its input parses or matches a row here (decisions N14-S31, N14-S32).

| Product code | Marker |
|---|---|
| `Q10311 spelling_arrow_kind_word` | the word at P is `route`, `stream` or `vector`, it starts an item, and the item holds `->` before its `;` |
| `Q10302 spelling_chain_mark_question` | P lies inside or at the start of the characters `?>` |
| `Q10317 spelling_divmod_operator` | P lies inside or at the start of the characters `/%` |
| `Q10316 spelling_match_vs` | the word at P is `vs`, or is a `match` that starts an item; and in the statement holding P the word `vs` follows a `match` before the next `{` |
| `Q10208 type_outcome_union_unparenthesized` | the character at P is the bar of `A \| B` and the two tokens before `A` end a type with `!` |
| `Q10209 try_on_right_of_operator` | the word at P is `try` and the token before it is a binary operator |
| `Q10308 spelling_wrap_store_mode` | the word at P is `wrap` and the token before it ends a type |
| `Q10328 spelling_same_bits_operator` | P lies inside or at the start of the characters `==!` |
| `Q10324 spelling_outcome_bang_question` | the character at P is `?` and the token before it is a `!` that ends a type |
| `Q10339 spelling_bang_noreturn` | the character at P is a `!` and the next word is `noreturn` |
| `Q10318 spelling_inferred_set_lone_bang` | the token before P is a `!` that ends a type and the token at P is `{`, `;`, `,`, `)` or `=` |
| `Q10329 spelling_inferred_arg_dotdot` | P lies inside the characters `<..>` |
| `Q10315 spelling_body_within_for_budget` | the statement at P, or the one that ends just before P, starts with `atomic within` or `on_panic within` |
| `Q10301 spelling_outcome_none_member` | the word at P is `none` and the token before it is a `!` that ends a type, or `(` or `\|` inside the set of a `T!(..)` |
| `Q10333 spelling_waiver_remask_never` | the word at P is `remask` and the next word is `never` |
| `Q10350 numeric_priority` | the word at P is `priority`, the next token is `:` and the token after it starts with a digit, or is `-` followed by a token that starts with a digit |

In these markers a token ends a type when it is a word (a KW word included), `>`, `]` or `)` (the marker does not ask what the word denotes), and a `!` ends a type when it touches such a token with no space between, as quartzite 2.6 writes it; a word starts an item when the token before it is `;`, `{`, `}` or the start of the file, so a statement in a body counts. A comment is trivia, never a token, a line break is trivia too, and a string is one token: every marker reads the text as if each comment and the inside of each string were spaces, so a comment or a line break before or inside the refused statement, and the characters inside a string, change no code; a `"` that no `"` closes on its line opens a string that ends at the end of that line.

The parse stops at the first diagnostic of a file only in the specification checker; `regolith-syntax` resumes as `R10201 syntax_unexpected` states (CODES.md) and diagnoses each later entry the same way.

## Rules the grammar encodes

| Id | Rule | Refusal |
|---|---|---|
| X1 | one name token (`WORD`); the lexer never classifies it. After `.` and before `:` in an argument list any word is legal in any case | -- |
| X2 | a bare unit suffix is one symbol; a compound is `dec[unit_expr]`; `1` is a unit term, so `5[1]` is the dimensionless quantity 5, never an index of the literal `5` (`5[3]`, whose bracket holds no unit expression, is an index) | `R10104 unit_compound_suffix`, fix-it the bracket form |
| X3 | `<` tight after a word opens type arguments in any position; a comparison is written with spaces (CST check 12); a type argument has no top-level relational operator | `R10201 syntax_unexpected` |
| X4 | `-` or `+` tight before a numeric literal in prefix position is the literal's sign; unary `+` exists only there and before a hematite axis word | `R10201 syntax_unexpected` |
| X5 | `CODE` (`0402`): four or five digits with a leading zero; any other leading zero is refused | `R10101 lexical_invalid` |
| X6 | `DATE` only directly after `@` | `R10101 lexical_invalid` |
| X7 | precedence, loosest first: `orelse` and `catch` (one group; an expression has one handler), `try`, `within`, `\|>` `!>`, the temporal prefixes `always never eventually next` (each applies to the whole implication to its right), `implies` and `until` (one group; they do not mix or chain), `and` / `or`, comparison, band (`+/-`, `~`, `@` support), range, `++`, additive, multiplicative, unary, postfix. `and` and `or` never mix; comparisons do not chain; `implies` does not chain; a bitwise chain holds one operator kind and never stands beside arithmetic or a comparison without parentheses | `R10205 precedence_undefined_between_groups`, `R10206 comparison_chained` |
| X8 | binary operators take the same trivia on both sides (`5%` percent, `5 % 3` modulo, `5%3` refused; CST check 12); `#(` is one token and trivia may precede it; `!` is never a prefix operator; `&&` does not exist; `++` is concatenation only | `R10207 operator_whitespace_asymmetric` |
| X9 | a `[` tight after a type path (after its `<..>` if it has one) whose first token is a capitalized name or a lone `_` opens a state bracket; it holds state names and `|`, or `_`, then at most one `->` with its states, then `, on <outcome> -> <states>` exits, and nothing else; exits stand only in a bracket that has the arrow of the normal return (CST check 16). Every other `[` keeps its meaning: before an element type it is an array, a slice or a unit type; after a number it is a unit; after a value it is an index or a slice | `R10201 syntax_unexpected` |
| L1..L7 | the list rules of 3.3 (empty and absent lists, positional before named, trailing comma, spread first) | `R10209 elab_list_empty`, `R10210 argument_positional_after_named` (refusal productions; spread order is CST check 6) |
| W1 | every head, clause and statement-start word is a word of the product's tables, and a control, jump or expression form is one the product has (Forms by product, CST check 13); a near miss of a table word is named | `R10204 keyword_foreign`, `R10212 keyword_near_miss`, `R10102 reserved_word_as_name`, `R10201 syntax_unexpected` |
| T1..T3 | the terminator rule of 3.1 principle 6 | `R10211 terminator_mismatch` |

## Checks on the CST (not expressible in the PEG; run by the same pass)

`tools/grammar/cst_checks.py` runs checks 1, 3, 5, 6, 9, 10, 13 and 16, and the galena `params` clause of check 7, on every tagged block that parses and reports the finding with the smallest offset first, each located at its first character that is not trivia; checks 2, 4, 7, 11, 12 and 16 are stage 1 checks of `regolith-syntax` with the codes given here; each is a further `[[refuse]]` entry of its code's conformance case (lithos 11.11), written by the task that implements the check (until then the code's case covers its other triggers only).

1. Name case (X1): a declared value name matches `[a-z][a-z0-9_]*`; a declared type name matches `[A-Z][A-Za-z0-9]*` or is a registered lowercase builtin; a leading `_` is refused (`R10106 name_case_invalid`, fix-it the rename).
2. `CODE` position (X5): only the value of a cuprite `size` key or an operand of a comparison whose other side is `size` (`R10101 lexical_invalid`).
3. Terminators (T1..T3): an entry `head name ..` is a declaration and ends at its `}` or with `;`; every other `key: value` entry, a head-word key included (`derating: none;`), follows its body: in a body whose head is registered `body_kind` `rows`, `statements` or `code` it ends with `;`, the last entry before `}` included (an entry ending with `}` excepted); in a `record` body or one registered `-` it ends with `,` and the last may omit it, except a line whose key word has a key or clause row registered `body_kind` `rows`, which is a row and ends with `;` in any body (`body: .. on skeleton;` in a hematite part) (`R10211 terminator_mismatch`, fix-it the other character). In a `code` body a `key: value` entry is `R10201 syntax_unexpected` (fix-it `key = value;`) and an assignment without `;` is `R10201 syntax_unexpected` ("Add `;`"); a final expression stays the block's value. The body kind of an item is the `body_kind` of its head row: the `<HEAD2>` row when the item starts with a two-word head (`interrupt fn`), else the row of its one head word (`export "C" fn` reads the head after the string). It applies to the item's body only: a brace that is the argument of a clause (`over { v_in: .., i_load: .. }`) is a record. Inside a `code` body the body of a control form, of an `if` or `match` arm and of a block written `name { }` (`unsafe { }`, `on_panic { }`) is a `code` body too. In a `record` or `rows` body a statement `word relop value` is `R10201 syntax_unexpected` with the fix-it inserting `:` after the word (`dp: <= 200kdPa;`).
4. Clause arity: the registry column `arity` of a clause word (`0`, `1`, `call`, `block`) fixes how many of the following terms belong to it, and the CST groups the terms by it; a clause row whose `arity` is `-` takes the one term the PEG groups with it (`clause_arg`, `call_args` or `brace`).
5. Declaration lists: the parameter list of a head registered `params = declare` holds only `name: type` entries; a head registered `params = bind` holds only arguments, and its `( )` is written even when empty, on the callee of `inst u = m();` and on the name of `run t() ..` as an item and as an arrow node (`e -> run t() budget c;`) (L2; `R10201 syntax_unexpected`, fix-it `()`). No entry name of a `declare` list, `#( )` included, is one of the 19 reserved words (`R10102 reserved_word_as_name` at the name; `fn f(in: u8)`); in a `bind` list the same word is a legal key (`run t(in: x)`).
6. Spread: at most one per list, written first (L6; `R10210 argument_positional_after_named`). In an argument list and at the head of a body entry, `..x` is always a spread; `..=x` is always a range; an exclusive open-start range in those positions is written in parentheses, `f((..n))` (N14-L262). Elsewhere (`buf[..n]`, `age ..=1.5s`, a `within` operand) `..` opens a range. `#( )` entries are all named (L4). A `correlated { }` list holds two or more members (L7; `R10201 syntax_unexpected`, fix-it name the second member or delete the line).
7. Clauses of one head: each at most once, except `at`, which may appear twice when one names a posture (`wc`, `rss(k sigma)`, `q(p)`) and the other a grade (`proved`, `estimated`, `assumed`) (decision N14-S15, DECISIONS; `R10201 syntax_unexpected`), and `case`, which may repeat once per axis (`mode drive case pm.drive case trig_mux.ext { }`; two `case` clauses naming one axis are `R10201 syntax_unexpected`; 3.6, Case axes; decision N14-L349); a galena `params` clause not directly after `impl vendor <string>` is `R10201 syntax_unexpected` (galena 6.4).
8. `none`, `void`, `noreturn`, `undefined`, `auto` positions (3.2, Boolean and absent row). `()` in a type or value position is `R10208 unit_type_parens`, selected by the refusal production `refuse_unit_parens` (no CST check).
9. Wave lanes inside a wave string: `lane := signal ["<-" name] spaces wave_char+`, `wave_char := "_" | "~" | "/" | "\\" | "=" | "." | "x"`, lanes separated by `;`, equal length in cycles after escapes (`R10320 wave_lanes_ragged`).
10. Units: every unit word after a number, inside `[..]`, in a quantity type and in a string's format spec resolves in the unit table (`<UNIT>` row) or is a `unit` alias declared in the file; a bare SI prefix (`4k7`, `100k`) is `R10103 unit_bare_si_prefix`; any other unknown symbol is `R25313 unit_unknown`, with the table symbol, or prefix and symbol, that differs only in case as the fix-it (`10Kohm` -> `10kohm`, `10KHz` -> `10kHz`).
11. No struct literals (3.1 principle 3): a brace written directly after a capitalized path in an `=` tail or an argument is `R10201 syntax_unexpected`, fix-it `.{ .. }` with the type on the binding.
12. Operator trivia: a binary operator with trivia on one side only is `R10207 operator_whitespace_asymmetric`; a `<` tight on both sides after a word that does not open valid type arguments (`i<n`) is `R10201 syntax_unexpected`, a token left after valid type arguments (`a<b>c`) is `R10201 syntax_unexpected`, and so are two operands with no operator between them inside a group or after the `=` of an entry (`f(a b)`, `x = a b;`) ([N14-M238](../../DECISIONS.md#n14-m238)). The uneven forms (`i <n`, `i< n`) stay `R10207 operator_whitespace_asymmetric`.
13. Forms by product: a form that the table "Forms by product" (Restrictions by product, below) grants to other products only is `R10201 syntax_unexpected` at the form, naming the products that have it (`while` in a fluorite `system`, `#( )` on a hematite part).
14. Fact slot (decision N14-L354): a `<FACT>` word is legal only in the fact slot of a declaration kind its `std.facts` row admits (column `admits`), after the type and the optional `= reset`; anywhere else it is a name. Its row fixes its arguments (`args`: `0`, `1` or `call`, grouped as check 4 groups a clause), whether it may repeat (`repeat`), and its exclusive group (`group`: one word of a group per row, so `ro rw` is refused). A fact the row's declaration kind does not admit, a repeated `once` fact and a second word of one group are `R10201 syntax_unexpected` naming the row of `std.facts`; a word in a fact slot that is in no table is `R10212 keyword_near_miss` or `R10201 syntax_unexpected` by the near-miss test over `<FACT>`. A group marked `required` for the declaration kind (the `access` group on a `register` and a regmap entry) must appear, first in the slot. `lithos fmt` orders the remaining facts as `registry/facts.tsv` lists them.
15. Row kinds (decision N14-L346): in `require <w> <subject>: ..` (`row_item`) the word `<w>` is a row kind of `std.rows@n`, else `R10201 syntax_unexpected` at `<w>` (near-miss test over the row kinds). A `require` whose name is a row kind is that row in every product: the name is reserved, the subject is present exactly when the kind's `subject` column asks for one, and the claim has the kind's shape (a predicate, or a bound `<= x` / `a..=b` on the kind's quantity). A nameless `require` whose left operand is a bare row-kind word (`require duty_max <= x;`) and a row kind written as its own head (`drive_limit p: ..;`, `temp_assumed u1: ..;`, `dead_time margin ..;`, `part_temp lug: ..;`) are retired spellings (3.A), fix-it the `require <kind> [<subject>]: ..` form.
16. State bracket exits (rule X9): an exit, `, on <outcome> -> <states>`, in a state bracket with no arrow of the normal return (`Valve[Opening, on Stuck -> Fault]`) is `R10201 syntax_unexpected` at the `on`; the grammar parses it so that this check, not a bare parse failure, names the cause. An `on` that is no outcome, a state that is not capitalized, a second arrow and `<..>` after the bracket are `R10201 syntax_unexpected` at the offending token. What a state set or an exit means (a bracket with no arrow on a borrowed handle, `Valve[Closed, Open]`, `Valve[Closed][Open]`, `Flash<Locked>`) is not read at stage 1.

## CANON K34 forms (verbatim reference; the grammar above must derive each)

```text
relation_decl  := subject "refines" subject [ "within" "(" eps_ref ")" ] ";"
                | subject "encloses" subject [ "within" "(" eps_ref ")" ] ";"
                | "variant" ident "within" "(" eps_ref ")" ";"
progress_claim := "progress" ident ":" "on" observable "within" duration [ "when" expr ] ";"
unit_header    := unit_kw ident product_header* [ side_clause ] "{"
side_clause    := "side" ( "controller" | "plant" )
unmodelled_decl:= "unmodelled" ident "{" term ( "," term )* "}"
term           := ident ":" term_kind "on" observable "=" band_expr
                  "source" "(" source_ref ")" "retire" ":" retire_level
                  [ "corrects" "#fit=" digits "because" string ]
                | ident "=" term_path
term_kind      := "delay" | "add_out" | "gain" | "param" | "dyn"
band_expr      := "band" "(" quantity "..=" quantity ")" | "band" "(" field_path ")"
                | "band" "(" "+-" quantity_or_ratio ")" | "band" "(" "expr" "(" expr ")" ")"
                | "derived" | "exact"
retire_level   := "proof" | "sim" | "twin" | "bench" "(" ident ")" | "identify" "(" ident ")" | "premise" "(" premise_reason ")" | "closed" "(" "derived" ")"
```

In this reference `subject` is `path` or `SUBJECT`, `observable` and `term_path` and `field_path` are `postfix`, `duration` and `quantity` are `NUMBER`, `ident` is `NAME`, `unit_kw` is a `<HEAD>` word, `product_header` is the product's own lists and clauses between the name and `side` (galena `#(..)(..) on d`), and `eps_ref` is `NAME` or `derived`. `+-` is a token only inside `band( )`.

The shared grammar derives `progress_claim` as an item with head `progress` whose `on` clause argument is one `deadline` node: `on x within 5ms when c;` parses as the clause `on` with argument `x within 5ms`, then the clause `when`. Lowering (13.4) splits that node into the K34 parts: a clause argument of the shape `<postfix> within <NUMBER>` (the deadline of the `deadline` rule, whose `NUMBER` is a duration) lowers to `observable` = the postfix and `duration` = the number. Any other shape of the `on` argument of a `progress` claim (no `within`, a range or interval after `within`, `on (x within 1V..=2V)`, an expression other than a postfix before `within`) is `R10201 syntax_unexpected` at the argument; the containment meaning of `x within a..=b` (3.4) applies everywhere else.

## Specification checks

The handoff is checked by three programs under `tools/grammar/`; a change to this file, to `registry/keywords.tsv`, or to any fenced example runs all three.

| Program | Checks | Fails when |
|---|---|---|
| `check_grammar.py` | loads the `peg` block of this file; closure (every nonterminal defined, every production reachable from `file`, no left recursion); parses every fenced block tagged `quartzite`, `qzp`, `galena`, `cuprite`, `hematite` or `fluorite` in `handoff/`, with the tables of that product built from `registry/keywords.tsv`; runs the CST checks with the unit table `registry/units.tsv` (`--units strict`, the default); runs its built-in accept, refuse and coded refuse cases; applies the error-token rule of Refusals step 5 to every block and case (an error token is a refusal) and Refusals step 6 to every other refused block and case (`tools/grammar/step6.py` reads the marker table and holds one predicate per row) | the grammar is not closed; a tagged block does not parse or fails a CST check and is not in `tools/grammar/baseline.tsv`; an annotated block's first diagnostic differs from its `//~` code or line; a `//~` line names a product code that no step-6 row selects; a block carries two `//~` lines; a refuse case parses or a coded case gives another code; a step-6 row has no predicate or no coded refuse case, or a predicate has no row; a block listed in the baseline passes (the entry must be deleted); the baseline grows |
| `check_keywords.py` | every word in a head, clause or qualifier position of a parsed block, and every quoted terminal of a product grammar section, has a row in `registry/keywords.tsv`; every row has a meaning of its own and a guessability note; no word has two rows with the same product and position; every two-job word is in the homonym table of 3.A | a word is unregistered; a control word is registered as a head (`control_as_head`); a homonym is unlisted; a row's meaning is a group caption (`meaning_caption`) or a registered word has no GLOSSARY term (`glossary_missing`), both hard since the keyword-meaning pass (decision N14-S3); a caption is any meaning that reads "one of the ..", "a <product> clause word of the 2.4 .. row" or ends "see <product> 2.4"; with `--strict`, two words of one product share a meaning once a leading "`word`: " is dropped (`meaning_copied`), or a meaning names another product and not its own (`meaning_foreign`) |
| `gen_keywords.py --check`, `gen_keywords_tsv.py --check` | the generated section of keywords.md equals the generator's output from keywords.tsv; every word of the hand tables of keywords.md has a keywords.tsv row (the GLOSSARY keyword rows join this check when keywords.tsv carries a meaning per word, decision N14-S3) | the generated section was edited by hand; a hand-table word is unregistered |

`registry/keywords.tsv` columns: `product` (kernel, quartzite, galena, cuprite, hematite, fluorite), `word`, `class` (G, K, R, P, C, F, T, std), `position` (head, head2, lead, clause, callee, qualifier, key, type, value, operator, literal, control, global; `control` is a control, jump or expression word and is never a head: a terminal of the peg block, a word that also has a `lead` row, or a word its product section gives a block form `word { }` (`unsafe { }`, `on_panic { }`)), `introducer` (the head or clause after which a C word is a keyword, `|`-separated when there are several; `<head> member` is a line inside that head's body, `<key>:` a registered key, `arrow` a chain node; `-` on a clause row is a general clause accepted after any entry (`source`, `at`, `from`, `over`, `on`) or a word no parsed fence uses yet; filled from the parsed corpus), `arity` (clause words: `0`, `1`, `call`, `block`), `body_kind` (head and head2 rows: `record`, `statements`, `code`, `rows`, `set`, `-`; `-` is read as `record` by CST check 3; a row with introducer `qzp` shadows the program row of the same word in profile files; a key or clause row takes only `rows` or `-`, and `rows` there makes a line led by that word a row that ends with `;` in any body: the hematite `body: .. on skeleton;` line, cuprite `pcb_intent` and `cal`, 3.1 rule T3), `params` (head and head2 rows: `declare`, `bind`, `-`; `-` is no list check), `meaning` (one sentence about this word alone), `guess` (`guessable`, `weak`, `fail`; with the misreading), `near_miss` (words blind readers wrote for this meaning, `|`-separated; the near-miss test of Refusals reads it), `section` (the defining section), `tier`, `naming` (heads: `named`, `nameless`, `either`; other rows `-`). `registry/units.tsv` columns: `symbol`, `kind`, `prefixes` (`si`, `si,binary`, `none`), `section`. `registry/facts.tsv` (shipped as `std.facts@n`) columns: `word`, `args` (`0`, `1`, `call`, with the argument types), `admits` (the declaration kinds whose fact slot takes the word, `|`-separated), `group` (an exclusive group name or `-`), `repeat` (`once`, `many`), `meaning`, `section`, `tier`. `registry/row_kinds.tsv` (shipped as `std.rows@n`) columns: `kind`, `owner` (the products that may write the row), `subject` (`none`, `part`, `port`, `name`), `claim` (`predicate` or `bound(<quantity>)`), `prover`, `section`. Neither file exists yet (decisions N14-L346, N14-L354): until they do, the checker reads the fact words from the keywords.tsv rows of position `clause` whose introducer is a tabular head, and check 15 is not run.

With `--corpus`, `check_grammar.py` also runs every conformance source. It implements none of `R10105 literal_prefix_case_confusable`, `R10107 line_end_or_tab_noncanonical`, `R10202 directive_unknown`, `R10203 directive_target_invalid` and `R10207 operator_whitespace_asymmetric`: the refuse file of such a case must parse and pass the CST checks there, the count prints on a `NOT_EMITTED` line, and `regolith-syntax` holds the diagnostic (decision N14-L442).

A fence that is not source is tagged `text` (grammar templates with `[x]` and `a | b` notation, signatures, report excerpts). A line annotated `//~ <code> <slug>` with a stage 1 code (`R101nn`, `R102nn`, `R103nn`) that a production of this file, the error-token rule of Refusals step 5 or a CST check run by `cst_checks.py` emits, or a product code that a row of Refusals step 6 selects, (a fence that shows another stage 1 code is tagged `text`) states the block's first diagnostic: that code, on that line; a block carries at most one such line, and a source that shows several refused lines is split into one block per refused line or tagged `text`. A line whose `"` no `"` closes carries no `//~` (the annotation would be inside the string): such an example is tagged `text`. Every other block must parse and pass the CST checks (3.2, Comments).

## Restrictions by product (summary)

The shared PEG derives every form for every product. A form that the second table below grants to other products only is refused in a file of a product without it: `R10201 syntax_unexpected` at stage 1, naming the products that have it (CST check 13, run after the parse). Kernel forms (items, records, `require` rows with the temporal operators and `implies` / `until`, `forall` over a test, `within` as a deadline, the query in both spellings: `select n = ..;` and `(select x in s where p)`, 3.6) are forms of every product (decision N14-S30: a grant follows the defining table of 3.3, never the fence corpus).

| Product | Restriction of the shared grammar |
|---|---|
| quartzite | profile files (`.qzp`, `.qzf`, fences tagged `qzp`) add the heads registered with introducer `qzp` (`bus`, `channel`, `erratum`), which stay names in `.qz` files; `:=` is the register-field store; relations: only `variant .. within(..)` and `progress`; no `side` clause in v0 (CANON K18); `$` placeholder and `try`/`orelse`/`catch`; the record update `x with { k: v }`, set patterns in a `match` on a `flags` value, the timed blocks `within d { }` and `after d { }`, the `commit { } at e;` group and `(await e within d) catch ..`; its P words have the fixed jobs quartzite 2.4 lists and only `KW` is reserved in every position (quartzite 2.4); `if`, `match`, `for`, `while`, `loop`, `return`, `break`, `continue` are statements and expressions |
| galena | the only product with `elab` (`#( )`); `crossing module`; `T at d`; `pipe` stage index `x @ k`; temporal operators in property blocks; `side controller \| plant` on modules with a model; `regmap` and `memmap` bodies are rows in the shared register row order, `name [@ off]: Type access [= reset] <facts>;` (3.6) |
| cuprite | set bodies with `as` and `active_low`; `<->` in `system`; `side plant` on `plant`; `CODE` after `size` (the exported obligation rows are the shared `require <row_kind>` form of every product, 3.6) |
| hematite | ISO class word after `+/-`; datum relations; `body: .. on skeleton;` (a row); typed mates with `paths:`; axis words `+x -x +y -y +z -z`; `+/- auto` is v0.5 |
| fluorite | `demand` bodies are rows; the element chain of `flownet`; `thermal` nets; `net@node` |

Forms by product (`tools/grammar/cst_checks.py` holds the same table; a product section may use a form only if its row names the product):

| Form | Products |
|---|---|
| `if`, `match` (statement and expression) | quartzite, galena |
| `for .. in .. { }` | quartzite, galena, cuprite (the v0.5 indexed family) |
| `while`, `loop`, `return`, `break`, `continue`, the timed block `within d { }` / `after d { }`, `$`, `try`, `await`, the record update `with { }`, a set pattern, the `commit { } at e;` group, the `migrate(from: n) { }` clause of a storage layout | quartzite |
| `orelse`, `catch` | quartzite, galena |
| a lambda | quartzite, galena |
| `#( )` | galena |
| the register store `:=` and the compound assignments (`+=`, `+%=`, ..) | quartzite, galena |
| the saturating float division `/\|` (quartzite 9) and the element-wise `.*` and `./` (quartzite 14) | quartzite |
| an assignment statement `place = value;` | quartzite, galena, cuprite |
| the state bracket `T[S]`, `T[S -> S, on E -> S]` (rule X9) | quartzite |

Up: [3. One syntax](README.md) | Prev: [3.A Retired spellings](3_a_retired_spellings.md) | Next: [Keyword registry](keywords.md)
