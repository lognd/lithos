# 2. The grammar

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page says which texts are programs, boards and fact files. First come the rules that a reader keeps in mind, then the grammar as a whole. All other pages speak about texts that it accepts.

## 2.1 What you write and what you read

```quartzite
let tim2 = board.tim2.claim(at: 1kHz);
let led = tim2.ch(1).pwm(out: board.led);
const steps: [4]pct<u16> = [0%, 5%, 25%, 100%];

task fade(led: Pwm) {
    static i: int<0..=3> = 0;
    led.duty(steps[i]) commit at tim2.update;
    if i == 3 { i = 0; } else { i += 1; }
}

run fade(led) every 100ms budget 20us;
```

The commonest mistake is a missing `;`:

```text
R10215 semicolon_missing: `i += 1` has no `;`
  --> fade.qz:8:39
8 |     if i == 3 { i = 0; } else { i += 1 }
  |                                       ^
  = fix: i += 1;
```

## 2.2 Words

- The name of a value has small letters, digits and `_`, and begins with a letter. A type, an error or a state that a program declares begins with a capital letter and has no `_`. `let myVar = 1;` is `R10106 name_case_invalid`, `let my_var = 1;` accepted.
- These words are reserved. As a name they are `R10102 reserved_word_as_name`: `let match = 3;`.

| Reserved | Because |
|---|---|
| `let var static retained if match for while loop return break continue defer errdefer lock within` | a statement begins with it |
| `try await not none true false` | a value begins with it |
| `and or in implies orelse catch as else` | it stands between two values or two parts of one |
| `shared mut auto` | it stands in front of a type or for a part of one |

- Every word may be the name of a field, of an argument in a call, of a choice of an enum and of a thing on a board: `x.match`, `f(match: 3)`, `enum Mode { manual, auto }` and `net in: ..` are accepted. So a header without a body may give a parameter such a name, `fn f(for: s<u16>);`; in front of a body it is `R10102`. A unit may not be named with a reserved word, `unit in = 2.54cm;` is `R10102`.
- No other word is reserved. `on`, `every`, `mode`, `event`, `count` begin items and clauses and are good names all the same, and so is `error`: an error is always `error.Name`, with a capital letter.
- **The words of later versions are free too: a later form begins with its word followed by something that cannot follow a name there**, `hold x { .. }`, `flags F: u8 { .. }`. So no program changes its meaning when such a form comes. Until then the form is `R10213 form_of_later_version`; a name like `let hold = 3;` is accepted, now and later.

## 2.3 Numbers and texts

- A unit touches its number: `500ms`. A unit of several parts stands in brackets, `0.8[V/A]`; `0.8V/A` is `R10104 unit_without_brackets`.
- A number has a digit on both sides of its point and no zero in front of another digit; between two digits a `_` may stand: `0.5`, `115_200`, `2.5e-3`. `.5` and `007` are `R10101 lexical_invalid`. A pattern of bits is written `0x1F` or `0b0101`.
- `'s'` is one byte. Behind a `\` stand `n r t 0 \` and `x1B` with two digits of 16, in `' '` also `'`, in a text also `" { }`. `\0` is the byte 0 and has no digit behind it: `"\033[2J"` is `R10214`, written here `"\x1B[2J"`. In a text the braces hold a name and how to print it, `"{v:.2} at {t.x:ms}"`, and nothing else.
- A file has the characters of ASCII from the blank to `~`, in notes too. **A line ends with LF or with CR LF.** A CR alone, every other control character but the tab, and every other byte are `R10101`. A tab counts as a blank and is reported, `R10107 line_end_or_tab_noncanonical`; it refuses nothing.
- A day that does not exist, `2027-02-31`, is `R10101` too.

## 2.4 Blanks

Blanks, line ends and notes (from `//` to the end of the line) may stand between any two words or signs. Beside the units they matter in two places; where a line has to end or to go on, 2.5 says it:

- An operator between two values, `..` among them, has them on both sides or on neither: `a + b` and `a+b` are accepted, `a +b` and `a== b` are `R10207 blanks_uneven`. The comparisons `<` and `>` need them on both sides, because a `<` that touches the word in front of it opens a type: `x < y`, `mV<u16>`. A store follows the same rule: `n -= 1`, `n=-1`; `n -=1` and `n =-1` are refused.
- A sign touches its value, `-x`. The `[` of a state and the `!` of an error set touch their type: `Pin[Output]`, `u8!Crc`.

## 2.5 Ends and orders

- An item, a statement or a line of a board ends with the `}` of its block or with a `;`, never with both. Behind a value the `;` stands in any case: `let a = if c { 1 } else { 2 };`.
- **What `return` gives begins on its line,** behind `catch return` and `orelse return` too. In `go() catch return`, with the `;` lost and `fire();` on the next line, `fire()` would else be what is given back: it would run when `go` has failed, and only then. So the text is `R10215`, as is every other program of these pages when one `;` is taken away.
- A `source ..` behind a number stands on the line on which the number ends; at the beginning of a line it is the source of the rows below it (16.3). Behind the `}` of a part or of a `facet` it ends with a `;`.
- The entries of a list in brackets are parted by a `,`, and the last one may have one too: arguments, values, fields, choices, arms, names, pins of a net. A form with a fixed number of parts, such as `step(0V -> 1V, at: 2ms)`, has none at its end. A `;` for a `,`, a `,` for a `;` and a `;` behind a block are `R10211 terminator_mismatch`.
- The parts of a line stand in the order of the grammar, each once: `run t() every 5ms budget 1ms;` is accepted, `run t() budget 1ms every 5ms;` is `R10201 syntax_unexpected`.
- In a call the arguments with a name stand behind those without: `clamp(x, lo: 0, 3)` is `R10210 argument_positional_after_named`. A `$` behind `|>` counts as one without.

## 2.6 Which operator goes first

The loosest first. Of two operators of one level the left one goes first.

| Operators | |
|---|---|
| `orelse` `catch` | one for each value |
| `within`, with `try` and `await` in front | `try f() within 5ms` is `try (f() within 5ms)` |
| `\|>` `!>` | |
| `and` `or` | both in one value only with brackets |
| `not` | one for each value; `not a == b` is `not (a == b)`, `a == not b` is `a == (not b)` |
| `==` `!=` `<` `<=` `>` `>=` `in` | one for each value |
| `&` `\|` `^` `<<` `>>` | several of one kind; beside another operator only with brackets |
| `+/-`, then `..` `..=`, then `++` | |
| `+` `-` `+\|` `-\|` `+%` `-%` | |
| `*` `/` `%` `/_` `/^` `/~` `*\|` | |
| `-x` `~x` `&x` `&mut x` | one for each value |
| `x.f` `x(..)` `x[..]` | before every sign: `-x.f()` is `-(x.f())` |

`a and b or c` and `flags & mask == mask` are `R10205 brackets_missing`; `(flags & mask) == mask` is accepted. `0 < x < 5` is `R10206 comparison_chained`. `-2.5.to(i8, .floor)` is `R10205` too, for it can be meant in two ways, -2 and -3: the message shows `(-2.5).to(..)` and `-(2.5.to(..))`, and has no fix.

## 2.7 What a refused text is told

One code, at one place. Beside those above:

| Code | Said of |
|---|---|
| `R10215 semicolon_missing`, `R10216 bracket_unclosed` | the place at which the `;` or the closing bracket is missing |
| `R10212 word_misspelt` | `taks blink()`, `evry 5ms`: a word that is one or two letters off |
| `R10214 other_language_word` | a form of C, C++, Python or Rust, `a && b`, `let mut x`, or a function of Arduino that is not here, `delay(5)`; the message says what it is here |
| `R10201 syntax_unexpected` | everything else, with what may stand there |

Where the page of a form names a code for a part that is missing, that code stands in place of R10201: `T10103 duration_missing` for a test without its length (17.2), `Q10211 waiver_expires_missing` for a waiver without an end (18.6). A text that is right and too large, such as one with 65 brackets inside each other, is `R10217 limit_exceeded` (22b.5).

## 2.8 How to read the grammar

`a := b` says what `a` is. `"x"` stands for itself, `/../` for what the regular expression reads. `[a]` is `a` or nothing, `a*` any number, `a+` at least one, `a | b` one of the two. `!a` and `&a` read nothing: here `a` must not, or must, stand. Between two parts blanks may stand, but not in front of `^a` and not in a rule whose name has capitals only. A word ends where no letter, digit or `_` follows.

The four kinds of files begin at `program`, `board`, `part_file` and `fact_file`. **Each part takes as much as it can, and of two alternatives the first one that fits counts.** Only `error.Name`, units (`5%-x`, `0.8[V/A]`, `unit k = 1;`) and the key of an entry need this; everywhere else there is one reading.

The grammar gives the shape of an entry, not its name: which entries `policy`, `runtime`, `budget`, `fuses`, a record of a board and a fact file have stands in tables on their pages. An entry that no table has is refused with the ones that there are, in a program as `Q20318 fact_unknown`.

```peg
// 1. A program (.qz)
program      := (attribute* item)* EOF
attribute    := "#[" ("allow" "(" NAME "," reason ")" | "place" "(" NAME ")") "]"
reason       := TEXT "," "expires" ":" DATE
assumed      := "assumed" "(" reason ")"
item         := use | policy | runtime | budget | fuses | let | ["pub"] (const | layout | enum | errors | unit | fn | task) | shared
              | event | run | arrow | watchdog | mode | require | foreign | probe | test | bringup
use          := "use" (netlist | path "." "{" REF ("," REF)* [","] "}") ";"
netlist      := "cuprite" ":" NAME "@" MEMBER "." "board_netlist" "as" NAME
path         := REF ("." WORD)*
policy       := "policy" "{" (".." path | policy_row) ("," policy_row)* [","] "}"
policy_row   := WORD ("." WORD)* ":" ("..=" sum | chain) [assumed]
runtime      := "runtime" settings
budget       := "budget" settings
fuses        := "fuses" settings
settings     := "{" (".." path | setting) ("," setting)* [","] "}"
setting      := WORD ":" expr
const        := "const" NAME [":" type] "=" expr ";"
layout       := "layout" TYPE [type_params] [":" NAME] "{" field ("," field)* [","] "}"
field        := ("_" | LABEL) ":" type
enum         := "enum" TYPE [":" NAME] "{" choice ("," choice)* [","] "}"
choice       := LABEL ["=" COUNT]
errors       := "error" TYPE "=" TYPE ("|" TYPE)* ";"
unit         := "unit" REF "=" (NUMBER !/[*\/^]/ | UNITS) ";"
fn           := "fn" NAME [type_params] (params ["->" type | "inside" "interrupt"] block | heads ["->" type | "inside" "interrupt"] ["waits" ["to" "its" "end"]] ";")
type_params  := ^"<" TYPE ("," TYPE)* [","] ">"
params       := "(" [param ("," param)* [","]] ")"
param        := ("const" NAME | NAME) ":" type | TYPE
heads        := "(" [head ("," head)* [","]] ")"
head         := ("const" LABEL | LABEL) ":" type | TYPE
task         := "task" NAME params block
shared       := "shared" NAME ":" ("queue" type_args | !"queue" type (["sat"] "=" expr | "age" "..=" sum)) ";"
event        := "event" NAME ";"
run          := "run" path args ("background" | "every" sum ["deadline" sum] ["budget" sum] [on_error]) ";"
arrow        := path "->" (NAME ":" "ring" type_args | "run" path args pace [on_error] | path args pace | NAME) ";"
pace         := ["every" ">=" sum] ["deadline" sum] ["budget" sum]
on_error     := "on" "." "error" "->" ("panic" | "ignore" ["(" in_a_row ")"] | "count" "(" NAME ["," in_a_row] ")")
in_a_row     := "consecutive" ":" sum "," "then" ":" "panic"
watchdog     := "watchdog" path "every" sum "startup" sum ["window" sum] "{" ("watch" NAME ["within" sum [assumed]] ";")+ "}"
mode         := "mode" NAME ["entry"] "{" mode_row* "}"
mode_row     := ("stops" | "arms") name_list ";" | "idle" ":" expr ";" | "on" "." NAME "->" NAME ";"
name_list    := "[" NAME ("," NAME)* [","] "]"
require      := "require" NAME ":" logic ["implies" logic] ";"
foreign      := "extern" "\"C\"" "lib" TEXT ("," TEXT)* "{" ("fn" NAME heads ["->" type] "budget" sum "stack" sum assumed ";")+ "}"

// 2. Tests (.qz, in the directory tests)
probe        := "probe" NAME ":" path ["(" ")"] ";"
test         := "test" NAME ["skip" assumed] "{" "duration" sum ";" (drive | fault | expect)* "}"
drive        := "drive" path ":" stimulus ("," stimulus)* ";"
stimulus     := "step" "(" sum "->" sum "," "at" ":" sum ")" | "ramp" "(" sum "->" sum "," "over" ":" sum ")"
              | "pulse" "(" sum "," "at" ":" sum "," "for" ":" sum ")" | "trace" "(" TEXT ")" | "text" "(" TEXT "," sum "," "at" ":" sum ")" | "true" | "false" | edge
fault        := "fault" path ":" NAME ["at" sum] ["for" sum] ";"
expect       := "expect" NAME ":" (sight [when] | "holds" "(" path ")" | path "matches" "table" "(" TEXT ")"
              | !("count" | "high" | "text" | "holds") path args (&EVEN "==" | "in") band) ";"
sight        := "count" "(" NAME ")" "in" range | "high" "(" path ")" "in" range | "text" "(" path "," sum ")" &EVEN "==" TEXT | path ("in" range | &EVEN /[=<>]=/ sum)
when         := "after" sum | "during" range | "within" sum ["after" NAME]
bringup      := "test" "bringup" NAME "{" ("step" NAME ("observe" TEXT | "measure" TEXT "in" range) ";")+ "}"

// 3. Statements
block        := "{" statement* "}"
statement    := let | var | static | store | if | match | for | while | loop | leave | cleanup | lock | limited | require | action
let          := "let" (NAME | "(" (NAME | "_") ("," (NAME | "_"))+ [","] ")") [":" type] "=" expr ";"
var          := "var" NAME [":" type [store_mode]] "=" expr ";"
static       := attribute* ("static" | "retained") NAME ":" type [store_mode] "=" (chain on_entry | expr) ";"
store_mode   := "sat" | "debounce" "(" sum ["," "." WORD] ")" | "hyst" "(" "on" ":" comparison "," "off" ":" comparison ["," "trip_within" ":" sum] ")"
on_entry     := "on" "[" moment ("," moment)* [","] "]" "->" "init"
moment       := "mode" "." NAME "." "entry" | "." NAME
store        := (NAME ("." WORD | "[" index "]")* &EVEN STORE | "_" &EVEN "=") expr ";"
STORE        := /(?:[-+*]\|?|[-+]%)?=/
if           := "if" logic block ("else" "if" logic block)* ["else" block]
match        := "match" logic "{" arm ("," arm)* [","] "}"
arm          := cases "=>" (block | way_out | expr)
cases        := case ("|" case)*
case         := "_" | "none" | error | "error" "(" NAME ")" | "ok" ["(" NAME ")"] | "." WORD | literal [RANGE literal]
edge         := literal | path
literal      := [/-(?=[0-9])/] NUMBER | CHAR
for          := "for" (NAME | "_") "in" range block
while        := "while" logic ("bound" sum block ["orelse" block] | block)
loop         := "loop" ("bound" sum block ["orelse" block] | block)
leave        := ("return" [^HERE expr] | "break" | "continue") ";"
cleanup      := ("defer" | "errdefer") (block | action)
lock         := "lock" (NAME | "(" NAME ("," NAME)+ [","] ")") ["budget" sum] block
limited      := "within" sum block ["catch" block]
action       := (postfix "commit" "at" path | handled) ";"

// 4. Values, the loosest level first
expr         := if_value | match_value | handled
if_value     := "if" logic branch "else" (if_value | branch)
branch       := "{" (leave | expr) "}"
match_value  := "match" logic "{" value_arm ("," value_arm)* [","] "}"
value_arm    := cases "=>" (way_out | expr)
way_out      := "return" [^HERE attempt] | "break" | "continue"
handled      := attempt [("orelse" | "catch") (block | way_out | attempt)]
attempt      := ["try"] ["await"] chain ["within" sum]
chain        := logic (&EVEN PIPE stage)*
PIPE         := /\|>|!>/
stage        := path ["(" (plain_arg ",")* "$" ("," plain_arg)* ("," named_arg)* [","] ")"]
logic        := condition [("and" condition)+ | ("or" condition)+]
condition    := ["not"] comparison
comparison   := bits | band [&EVEN COMPARE operand | "in" band]
operand      := ["not"] band
COMPARE      := /==|!=|<=|>=|(?<=\s)[<>](?=\s|\/\/)/
bits         := unary ((&EVEN AND unary)+ | (&EVEN OR unary)+ | (&EVEN "^" unary)+ | (&EVEN "<<" unary)+ | (&EVEN ">>" unary)+)
AND          := /&(?!&)/
OR           := /\|(?![>|])/
band         := range [&EVEN "+/-" sum]
range        := joined [RANGE joined]
RANGE        := /(?<=\s)\.\.=?(?=\s|\/\/)|(?<!\s)\.\.=?(?!\s|\/\/)/
joined       := sum (&EVEN "++" sum)*
sum          := product (&EVEN ADD product)*
ADD          := /[+-][|%]?(?![=>+|%]|\/-)/
product      := unary (&EVEN MUL unary)*
MUL          := /\*\|?(?!=)|\/[_^~]?|%/
unary        := !("-" NUMBER "." WORD) [PREFIX] postfix
PREFIX       := /-(?![\s>\/-])|~(?![\s\/])|&mut(?![A-Za-z0-9_])|&(?![&\s\/])/
postfix      := primary ("." WORD | args | "[" index "]")*
args         := "(" [(plain_arg ("," plain_arg)* ("," named_arg)* | named_arg ("," named_arg)*) [","]] ")"
plain_arg    := !(WORD ":") expr
named_arg    := WORD ":" expr
index        := bits | sum [":" sum | RANGE sum | ".."] | /\.\.=?/ sum
primary      := NUMBER | STRING | CHAR | FRAME | "true" | "false" | "none" | error | "." WORD | (REF | "[" UNITS "]") type_args | list | "(" expr ")" | REF
error        := "error" "." TYPE
list         := "[" [expr ("," expr)* [","]] "]"

// 5. Types
type         := ("&" ["mut"] ("[" "]" base | ["?"] base) | ["shared"] ["?"] base) ["+/-" ("auto" | NUMBER)] [^"!" ("auto" | path | "(" path ("|" path)+ ")")]
base         := "[" UNITS "]" type_args | "[" sum "]" ["?"] base | "[" UNITS "]" &/[,;){}>=]/ | path [type_args] [states]
type_args    := ^"<" type_arg ("," type_arg)* [","] ">"
type_arg     := WORD ":" edge | "auto" | type &/[,>]/ | edge RANGE edge | literal
states       := ^"[" state_set ["->" exit_set ("," on_exit)* [","]] "]"
state_set    := "_" | TYPE ("|" TYPE)*
exit_set     := "same" | state_set
on_exit      := "on" way ("|" way)* "->" exit_set
way          := "error" | "none" | "cancelled" | TYPE

// 6. A board (.cup)
board        := (import | board_block | module | board_test)* EOF
import       := "use" path ["as" NAME] ";"
board_block  := "board" NAME "rev" MEMBER "{" (board_row | row)* "}"
module       := "module" NAME params "{" row* "}"
board_test   := "test" NAME "expects" NAME "{" board_block "}"
board_row    := "boundary" record | "derating" ":" "none" ";" | drawing | identity | power_mode | "mech" record | "refdes" record | "plant" LABEL record
drawing      := "layout" ":" ("none" | "kicad_pcb" details) [source] ";"
identity     := "identity" ":" ("none" ["(" "because" ":" TEXT ")"] | "strap" details) ";"
power_mode   := "power_mode" (LABEL [details])+ (record | ";")
row          := part | connector | port | ref | bond | rail | net | parasitic | unused | boot | inst | sense_chain | limit | testpoint
part         := "part" LABEL ["[" COUNT "]"] ":" path (record [source ";"] | ";")
connector    := "connector" LABEL ":" path [details] record
port         := "port" LABEL ":" TYPE ("." WORD)* ["on" path [details]] ("{" [("pins" record | entry) ("," ("pins" record | entry))* [","]] "}" | ";")
ref          := "ref" LABEL ":" ("ground" members | "chassis" ";")
bond         := "bond" thing "->" thing "at" thing ";"
rail         := "rail" LABEL "from" (thing | "[" things "]") (members | "{" "}") ["leak_allowed" ":" amount (source | assumed) ";"]
net          := "net" LABEL ":" ("push_pull" | "open_drain" | "analog" | "strap" | "inherited") ["arbitrated_by" thing] members ["safe" "(" "off" ":" ("low" | "high") ")" ";"]
members      := "{" member ("," member)* [","] "}"
things       := thing ("," thing)* [","]
member       := thing ["as" path ("or" path)* ["pull" "(" ("up" | "down") ")"]] ["active_low"]
parasitic    := "parasitic" thing record
unused       := "unused" ("{" things "}" ":" "nc" | LABEL ":" ("analog" | "pull_up" | "pull_down" | "drive_low")) ";"
boot         := "boot" thing record
inst         := "inst" LABEL "=" path details [source] ";"
sense_chain  := "sense_chain" LABEL ":" TYPE "{" ("stage" LABEL "=" thing [details] ";")+ ["in_modes" "[" LABEL ("," LABEL)* [","] "]" ";"] ["plant" LABEL ";"] "}"
limit        := "require" LABEL ":" ("off" "(" things ")" "within" share | share &EVEN /[<>]=/ share ["over" "power_mode" ["." WORD]]) [source] ";"
testpoint    := "testpoint" LABEL ":" "Probe" record

// 7. Facts: records, part files (.cupp), fact files (.qzp, .qzf)
part_file    := facet* EOF
facet        := "facet" NAME record [source ";"]
record       := "{" [entry ("," entry)* [","]] "}"
entry        := (thing [details] | MEMBER) ":" datum
datum        := (record | curve | MEMBER "<->" MEMBER | SIZE | /[<>]=/ share | amount ["by" share | "values" bracket | "->" "." WORD])
                ["~" ("uniform" | "norm" "(" NUMBER ")")] [("exact" | "limit" | "typical" | "measured" | "fitted" | "written") [^HERE source] | ^HERE source | assumed]
curve        := "pwl" "(" NAME "->" NAME "," bracket ")"
source       := "source" (TEXT | thing details)
amount       := share [RANGE share] [&EVEN "+/-" share]
share        := portion (&EVEN ADD portion)*
portion      := atom (&EVEN MUL atom)*
atom         := [/-(?=[0-9])/] NUMBER ["." "tol" "(" "-" NUMBER "," "+" NUMBER ")"] | TEXT | "." WORD | bracket | thing [details]
thing        := WORD [part_of] ("." MEMBER [part_of])*
part_of      := "[" COUNT [RANGE COUNT] "]"
details      := "(" [(detail ("," detail)* ("," named_detail)* | named_detail ("," named_detail)*) [","]] ")"
detail       := !(WORD ":") datum
named_detail := WORD ":" datum
bracket      := "[" [datum ("," datum)* [","]] "]"
fact_file    := fact* EOF
fact         := layout | enum | unit | "source" TEXT ";" | region | peripheral | register | sequence | ("addrspace" | "part") NAME record | fact_row | table
region       := "region" NAME ":" WORD part_of "{" [WORD [details] ("," WORD [details])* [","]] "}"
peripheral   := "peripheral" NAME ":" WORD "@" HEX "{" fact_row* "}"
register     := "register" WORD "@" HEX ":" (WORD "{" bitfield ("," bitfield)* [","] "}" | WORD access) ["=" ("unknown" | COUNT)] ";"
bitfield     := "_" ":" WORD | WORD ":" WORD access
access       := "rw" | "ro" | "wo" | "w1c" | "w0c" | "w1s" | "rc"
sequence     := "sequence" NAME "(" [NAME ("," NAME)* [","]] ")" ["->" WORD] "{" step* "}"
step         := path &EVEN STORE expr ";" | "await" comparison "within" sum ";" | "wait" sum ";" | "return" path ";" | "window" sum "{" step+ "}"
fact_row     := WORD ":" datum ";"
table        := WORD "{" [cell ("," cell)* [","]] "}"
cell         := "map" "{" MEMBER "=>" WORD ("," MEMBER "=>" WORD)* [","] "}" | entry

// 8. Characters and words
HERE         := /(?=[ \t]*(?!\/\/)\S)/
EOF          := !/[\s\S]/
WORD         := /[A-Za-z][A-Za-z0-9_]*/
LABEL        := /[a-z][a-z0-9_]*(?![A-Za-z0-9_])/
NAME         := !RESERVED LABEL
TYPE         := /[A-Z][A-Za-z0-9]*(?![A-Za-z0-9_])/
REF          := !RESERVED WORD
MEMBER       := /[A-Za-z0-9][A-Za-z0-9_]*/
RESERVED     := "and" | "as" | "auto" | "await" | "break" | "catch" | "continue" | "defer" | "else" | "errdefer" | "false"
              | "for" | "if" | "implies" | "in" | "let" | "lock" | "loop" | "match" | "mut" | "none" | "not" | "or" | "orelse"
              | "retained" | "return" | "shared" | "static" | "true" | "try" | "var" | "while" | "within"
NUMBER       := (HEX | BITS | DECIMAL ["[" UNITS "]" | UNIT !/\^|\/[A-Za-z(]/]) !/[A-Za-z0-9_]/
DECIMAL      := /(?:0(?![0-9_xX]|[bB][0-9])|[1-9][0-9]*(?:_[0-9]+)*)(?:\.[0-9]+(?:_[0-9]+)*)?(?:e[+-]?[0-9]+)?/
COUNT        := (HEX | BITS | /0|[1-9][0-9]*(?:_[0-9]+)*/) !/[A-Za-z0-9_]|\.[0-9]/
HEX          := /0x[0-9A-Fa-f]+(?:_[0-9A-Fa-f]+)*/
BITS         := /0b[01]+(?:_[01]+)*/
UNIT         := /%|[A-Za-z][A-Za-z0-9_]*/
UNITS        := FACTOR (/[*\/]/ FACTOR)*
FACTOR       := ("(" UNITS ")" | "1" | UNIT) [/\^-?[0-9]+|\^\([0-9]+\/[0-9]+\)/]
SIZE         := /0[0-9]{3,4}(?![A-Za-z0-9_.])/
FRAME        := /\.[5-9][neo][12](?![A-Za-z0-9_])/
DATE         := /(?:[0-9]{4}-(?:0[1-9]|1[0-2])(?!-)|[0-9]{4}-(?:(?:0[1-9]|1[0-2])-(?:0[1-9]|1[0-9]|2[0-8])|(?:0[13-9]|1[0-2])-(?:29|30)|(?:0[13578]|1[02])-31)|(?:[0-9]{2}(?:0[48]|[2468][048]|[13579][26])|(?:[02468][048]|[13579][26])00)-02-29)(?![A-Za-z0-9_])/
CHAR         := /'(?:[ -&(-\[\]-~]|\\(?:['\\nrt]|0(?![0-9])|x[0-9A-Fa-f]{2}))'/
TEXT         := "\"" CHARS+ "\""
STRING       := "\"" (CHARS | HOLE)* "\""
CHARS        := /[ !#-\[\]-z|~]+|\\(?:["\\nrt{}]|0(?![0-9])|x[0-9A-Fa-f]{2})/
HOLE         := "{" NAME (/\./ WORD)* [":" (/\.[0-9]+/ ["[" UNITS "]" | UNIT] | "[" UNITS "]" | UNIT)] "}"
EVEN         := /(?<=\s)(?:(?!\/\/)[-+*\/%&|^<>=!~_])+(?=\s|\/\/)|(?<!\s)(?:(?!\/\/)[-+*\/%&|^<>=!~_])+(?![-\s+*\/%&|^<>=!~_])/
```

## 2.9 What this rests on

- Every name in the grammar is defined and is reached from one of the four beginnings, and no rule begins with itself.
- No alternative hides another one but for the places of 2.8: 127,000 texts were made from the rules without a look at the order of the alternatives. Each was read to its end, and in the parts from which it was made; two with `error.Name` were read as 2.8 says and not as they were made. Another 7,900 were thrown away, because a condition (`!`, `&`) did not hold or two words had grown together; of these nothing is known.
- `ref/grammar_values.py` reads values, types and statements. It was written by hand from the sections 2.2 to 2.6 by the author of the grammar, who knew it. It gave the same verdict and the same grouping on 64,000 texts. Somebody else's reader, written from this page alone, found the faults that this version repairs.
- `ref/grammar_cases.txt` has 1,478 lines, accepted and refused ones, and values with their grouping. `ref/grammar_small.py` makes each of the 1,034 small changes of a rule, such as an alternative less: a line sees each one, but for three that change nothing. At least five lines tell each of 86 wrong versions (`ref/grammar_wrong.py`).
- `ref/grammar_semicolons.py` takes each of the 811 semicolons of the 146 programs, boards and fact files of these pages away, one at a time. Every text is then refused.
- Page 2a has one line of each form.

Not claimed: that an accepted text is a right program; that a message names the mistake that you made, for a text can be repaired in many ways; that random texts find every pair of alternatives that hide each other.
