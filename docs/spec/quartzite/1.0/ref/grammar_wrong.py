#!/usr/bin/env python3
"""Wrong versions of the grammar of 02_grammar.md: at least five lines of grammar_cases.txt have to tell each of them.

Usage: python3 -I grammar_wrong.py [--page 02_grammar.md] [--cases grammar_cases.txt]
       python3 -I grammar_wrong.py --find N     N random texts for each version that fewer than five lines tell; prints up to
                                                five short ones that it reads otherwise, as lines for the cases file

A version is the fence with one text exchanged. Each has one mistake that somebody who writes a parser from the page can make.
"""
import argparse, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import grammar_random as g

# what is wrong; the production from which texts are made; the old and the new text of the fence
WRONG = [
    ('`else` cannot follow an `if`', 'if', '("else" "if" logic block)* ["else" block]', '("else" "if" logic block)*'),
    ('a name is read before its type arguments', 'primary', '| (REF | "[" UNITS "]") type_args | list | "(" expr ")" | REF', '| REF | (REF | "[" UNITS "]") type_args | list | "(" expr ")"'),
    ('a list is read before a unit type', 'primary', '| (REF | "[" UNITS "]") type_args | list |', '| list | (REF | "[" UNITS "]") type_args |'),
    ('an index is a sum first', 'postfix', 'index        := bits | sum [":" sum | RANGE sum | ".."]', 'index        := sum [":" sum | RANGE sum | ".."] | bits'),
    ('uneven blanks at a sum', 'sum', '(&EVEN ADD product)*', '(ADD product)*'),
    ('uneven blanks at a product', 'product', '(&EVEN MUL unary)*', '(MUL unary)*'),
    ('uneven blanks at a comparison', 'comparison', '&EVEN COMPARE operand', 'COMPARE operand'),
    ('uneven blanks at a range', 'range', '(?<=\\s)\\.\\.=?(?=\\s|\\/\\/)|(?<!\\s)\\.\\.=?(?!\\s|\\/\\/)', '\\.\\.=?'),
    ('`<` and `>` need no blanks', 'comparison', '(?<=\\s)[<>](?=\\s|\\/\\/)', '[<>]'),
    ('several comparisons in a row', 'comparison', '[&EVEN COMPARE operand | "in" band]', '(&EVEN COMPARE operand | "in" band)*'),
    ('`and` beside `or`', 'logic', '[("and" condition)+ | ("or" condition)+]', '(("and" | "or") condition)*'),
    ('`&` beside `|`', 'bits', '((&EVEN AND unary)+ | (&EVEN OR unary)+', '((&EVEN AND unary | &EVEN OR unary)+'),
    ('a bit operator beside a sum', 'comparison', 'bits         := unary (', 'bits         := sum ('),
    ('several `not` in a row', 'logic', 'condition    := ["not"] comparison', 'condition    := "not" condition | comparison'),
    ('a tolerance goes before a sum', 'band', 'band         := range [&EVEN "+/-" sum]', 'band         := range [&EVEN "+/-" product]'),
    ('two handlers', 'handled', 'attempt [("orelse" | "catch") (block | way_out | attempt)]', 'attempt (("orelse" | "catch") (block | way_out | attempt))*'),
    ('`await` before `try`', 'attempt', '["try"] ["await"]', '["await"] ["try"]'),
    ('a limit in front of a chain', 'attempt', 'chain ["within" sum]', 'logic ["within" sum] (&EVEN PIPE stage)*'),
    ('a step without its place for the value', 'chain', '["(" (plain_arg ",")* "$" ("," plain_arg)* ("," named_arg)* [","] ")"]', '[args | "(" (plain_arg ",")* "$" ("," plain_arg)* ("," named_arg)* [","] ")"]'),
    ('the place for the value may stand behind a name', 'chain', '"(" (plain_arg ",")* "$" ("," plain_arg)* ("," named_arg)* [","] ")"', '"(" ((named_arg | plain_arg) ",")* "$" ("," (named_arg | plain_arg))* [","] ")"'),
    ('a value with two signs', 'unary', '[PREFIX] postfix', 'PREFIX* postfix'),
    ('a sign apart from its value', 'unary', '-(?![\\s>\\/-])', '-(?![>\\/-])'),
    ('arguments in any order', 'postfix', '"(" [(plain_arg ("," plain_arg)* ("," named_arg)* | named_arg ("," named_arg)*) [","]] ")"', '"(" [(named_arg | plain_arg) ("," (named_arg | plain_arg))* [","]] ")"'),
    ('no comma behind the last argument', 'postfix', '| named_arg ("," named_arg)*) [","]] ")"', '| named_arg ("," named_arg)*)] ")"'),
    ('nothing behind an index', 'postfix', '("." WORD | args | "[" index "]")*', '("." WORD | args)* ["[" index "]"]'),
    ('a member that is a reserved word', 'postfix', 'primary ("." WORD |', 'primary ("." REF |'),
    ('an `if` as a statement that gives a value', 'statement', '| handled) ";"', '| expr) ";"'),
    ('a branch with statements in front of its value', 'if_value', 'branch       := "{" (leave | expr) "}"', 'branch       := "{" statement* [expr] "}"'),
    ('a block with a last value', 'fn', 'block        := "{" statement* "}"', 'block        := "{" statement* [expr] "}"'),
    ('a reserved word as a name', 'let', 'NAME         := !RESERVED ', 'NAME         := '),
    ('a type with `_`', 'type', '[A-Z][A-Za-z0-9]*(?![A-Za-z0-9_])', '[A-Z][A-Za-z0-9_]*'),
    ('a `let` without a value', 'let', '[":" type] "=" expr ";"\nvar', '[":" type] ["=" expr] ";"\nvar'),
    ('a store to a call', 'store', 'store        := (NAME ("' + '." WORD | "[" index "]")* &EVEN STORE', 'store        := (postfix &EVEN STORE'),
    ('a loop without a limit has an `orelse`', 'while', '["orelse" block] | block)\nloop', '["orelse" block] | block ["orelse" block])\nloop'),
    ('`;` between arms', 'match', '"{" arm ("," arm)* [","] "}"', '"{" arm (("," | ";") arm)* [","] "}"'),
    ('a value of a pattern hides its range', 'cases', '"." WORD | literal [RANGE literal]\n', '"." WORD | literal | literal RANGE literal\n'),
    ('a run line without a start', 'run', '("background" | "every" sum', '("background" | ["every" sum]'),
    ('a budget before the period', 'arrow', '["every" ">=" sum] ["deadline" sum] ["budget" sum]\n', '["budget" sum] ["every" ">=" sum] ["deadline" sum]\n'),
    ('an event hides a handler', 'arrow', '| "run" path args pace [on_error] | path args pace | NAME) ";"', '| NAME | "run" path args pace [on_error] | path args pace) ";"'),
    ('a watchdog that watches nothing', 'watchdog', '["within" sum [assumed]] ";")+ "}"', '["within" sum [assumed]] ";")* "}"'),
    ('a queue with a first value', 'shared', '("queue" type_args | !"queue" type (["sat"] "=" expr | "age" "..=" sum))', '(type (["sat"] "=" expr | "age" "..=" sum) | "queue" type_args)'),
    ('a spread anywhere', 'settings', '"{" (".." path | setting) ("," setting)*', '"{" (".." path | setting) ("," (".." path | setting))*'),
    ('fields without a comma', 'layout', '"{" field ("," field)* [","] "}"', '"{" field ([","] field)* [","] "}"'),
    ('a unit that begins with a number', 'unit', '(NUMBER !/[*\\/^]/ | UNITS)', '(NUMBER | UNITS)'),
    ('a parameter named `const`', 'params', '("const" NAME | NAME) ":" type', '["const"] NAME ":" type'),
    ('a reserved word names a parameter in front of a body', 'params', '("const" NAME | NAME) ":" type', '("const" LABEL | LABEL) ":" type'),
    ('a reserved word names no parameter of a header without a body', 'heads', '("const" LABEL | LABEL) ":" type', '("const" NAME | NAME) ":" type'),
    ('a type argument hides a range', 'type', 'type &/[,>]/ | edge RANGE edge', 'type | edge RANGE edge'),
    ('`auto` hides a label', 'type', 'WORD ":" edge | "auto" | type', '"auto" | WORD ":" edge | type'),
    ('a unit type in front of a word', 'type', '"[" UNITS "]" &/[,;){}>=]/', '"[" UNITS "]"'),
    ('a slice without a loan', 'type', '| ["shared"] ["?"] base)', '| ["shared"] ["?"] base | "[" "]" base)'),
    ('ways out without an arrow', 'type', '["->" exit_set ("," on_exit)* [","]]', '["->" exit_set] ("," on_exit)* [","]'),
    ('a value inside a value that may be missing', 'type', '| ["shared"] ["?"] base)', '| ["shared"] "?"* base)'),
    ('a number runs into a word', 'comparison', 'UNIT !/\\^|\\/[A-Za-z(]/]) !/[A-Za-z0-9_]/', 'UNIT !/\\^|\\/[A-Za-z(]/])'),
    ('a unit of two parts without brackets', 'sum', 'UNIT !/\\^|\\/[A-Za-z(]/]', 'UNIT]'),
    ('a number with a zero in front', 'sum', '(?:0(?![0-9_xX]|[bB][0-9])|[1-9][0-9]*(?:_[0-9]+)*)', '[0-9]+(?:_[0-9]+)*'),
    ('two characters in one', 'primary', "|x[0-9A-Fa-f]{2}))'/", "|x[0-9A-Fa-f]{2}))+'/"),
    ('a thirteenth month', 'attribute', '(?:[0-9]{4}-(?:0[1-9]|1[0-2])(?!-)|', '(?:[0-9]{4}-(?:0[1-9]|1[0-9])(?!-)|'),
    ('a hole in a text that has none', 'drawing', 'TEXT         := "\\"" CHARS+ "\\""', 'TEXT         := "\\"" (CHARS | HOLE)+ "\\""'),
    ('an event as the state of a mode', 'static', '"mode" "." NAME "." "entry" | "." NAME', '"." NAME | "mode" "." NAME'),
    ('a net without a kind', 'net', '("push_pull" | "open_drain" | "analog" | "strap" | "inherited") ["arb', '["push_pull" | "open_drain" | "analog" | "strap" | "inherited"] ["arb'),
    ('marks without a `;`', 'rail', '(source | assumed) ";"]', '(source | assumed)] [";"]'),
    ('a range that is open at one end has even blanks', 'postfix', 'RANGE sum | ".."] | /\\.\\.=?/ sum', 'RANGE [sum]] | RANGE sum'),
    ('a reserved word is no choice of an enum', 'enum', 'choice       := LABEL', 'choice       := NAME'),
    ('a reserved word is no name of a net', 'net', '"net" LABEL', '"net" NAME'),
    ('any word answers an error', 'run', '("panic" | "ignore" ["(" in_a_row ")"] | "count" "(" NAME ["," in_a_row] ")")\nin_a_row     := ', 'NAME [args] | in_a_row\nin_a_row     := '),
    ('a test with the name of a program', 'test', '"test" NAME ["skip" assumed]', '"test" NAME ["for" NAME ["runs" "[" "sim" "]"]] ["skip" assumed]'),
    ('a number with a unit where something is counted', 'enum', 'COUNT        := (HEX | BITS | /0|[1-9][0-9]*(?:_[0-9]+)*/) !/[A-Za-z0-9_]|\\.[0-9]/', 'COUNT        := NUMBER'),
    ('a block without an entry', 'runtime', 'settings     := "{" (".." path | setting) ("," setting)* [","] "}"', 'settings     := "{" [(".." path | setting) ("," setting)* [","]] "}"'),
    ('a constant is a chain', 'const', 'const        := "const" NAME [":" type] "=" expr', 'const        := "const" NAME [":" type] "=" chain'),
    ('a first value hides what a mode does to it', 'static', '(chain on_entry | expr) ";"', '(expr | chain on_entry) ";"'),
    ('one use of a pin only', 'net', '["as" path ("or" path)*', '["as" path'),
    ('a thing that begins with a digit', 'part', 'thing        := WORD [part_of]', 'thing        := MEMBER [part_of]'),
    ('a waiver behind the kind of a number', 'datum', '[("exact" | "limit" | "typical" | "measured" | "fitted" | "written") [^HERE source] | ^HERE source | assumed]', '["exact" | "limit" | "typical" | "measured" | "fitted" | "written"] [source | assumed]'),
    ('a kind behind the source', 'record', '[("exact" | "limit" | "typical" | "measured" | "fitted" | "written") [^HERE source] | ^HERE source | assumed]', '[source [("exact" | "limit" | "typical" | "measured" | "fitted" | "written")] | ("exact" | "limit" | "typical" | "measured" | "fitted" | "written") | assumed]'),
    ('a register without the way of access', 'register', '| WORD access)', '| WORD [access])'),
    ('a window with nothing in it', 'sequence', '| "window" sum "{" step+ "}"', '| "window" sum "{" step* "}"'),
    ('what `return` gives may stand on the next line', 'statement', '("return" [^HERE expr] |', '("return" [expr] |'),
    ('behind `catch return` the value may stand on the next line', 'statement', '"return" [^HERE attempt]', '"return" [attempt]'),
    ('a source may stand on the next line', 'fact_row', '[^HERE source] | ^HERE source |', '[source] | source |'),
    ('a sign in front of a number with a member', 'unary', '!("-" NUMBER "." WORD) ', ''),
    ('a store has uneven blanks', 'store', '"]")* &EVEN STORE', '"]")* STORE'),
    ('`\\0` in front of a digit', 'expr', '(?:["\\\\nrt{}]|0(?![0-9])|x', '(?:["\\\\nrt0{}]|x'),
    ('a unit with a reserved word as its name', 'unit', '"unit" REF', '"unit" WORD'),
    ('a day that no month has', 'attribute', '(?:0[1-9]|1[0-2])-(?:0[1-9]|1[0-9]|2[0-8])|', '(?:0[1-9]|1[0-2])-(?:0[1-9]|[12][0-9]|3[01])|'),
    ('a source behind a record has no end', 'facet', '"facet" NAME record [source ";"]', '"facet" NAME record [source]'),
]


def verdict(parser, start, text):
    end, _ = parser.reads(start, text)
    return end is not None and g.TRIVIA.match(text, end).end() == len(text)


def cases(path):
    start = None
    for line in open(path, encoding='utf-8'):
        m = re.match(r'\[(\w+): \w+\]$', line)
        if m: start = m.group(1); coded = ': bytes]' in line
        elif line[:2] in ('+ ', '- '): yield start, line[0] == '+', line[2:].rstrip('\n').encode().decode('unicode_escape') if coded else line[2:].rstrip('\n')


def main():
    a = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    a.add_argument('--page', default=os.path.join(HERE, '..', '02_grammar.md')); a.add_argument('--cases', default=os.path.join(HERE, 'grammar_cases.txt'))
    a.add_argument('--find', type=int); a.add_argument('--seed', type=int, default=1)
    o = a.parse_args()
    page = open(o.page, encoding='utf-8').read(); right = g.Parser(g.load(page)); lines = list(cases(o.cases)); missed = 0
    for name, start, old, new in WRONG:
        if page.count(old) != 1: missed += 1; print('%-52s the text to exchange is there %d times' % (name, page.count(old))); continue
        wrong = g.Parser(g.load(page.replace(old, new)))
        by = sum(verdict(wrong, s, t) != want for s, want, t in lines)
        if by < 5: missed += 1
        if not o.find: print('%-52s %3d lines%s' % (name, by, '' if by >= 5 else '   TOO FEW')); continue
        if by >= 5: continue
        rng = random.Random(o.seed); found = {}
        writers = [g.Writer(p.rules, p, rng, 12) for p in (right, wrong)]
        for k in range(o.find):
            try: text = writers[k % 2].text(start)[0]
            except SystemExit: continue
            if k % 3 == 2: text = g.edited(text, rng)
            text = re.sub(r'\s+', ' ', text).strip()
            if not text or '//' in text: continue
            is_right = verdict(right, start, text)
            if is_right != verdict(wrong, start, text): found[text] = is_right
        best = sorted(found, key=lambda t: (len(t), t))
        print('# %s: %d of %d texts' % (name, len(found), o.find))
        for t in best[:5 - by]: print('%s: %s' % (start, '+ ' if found[t] else '- ') + t)
    print('%d wrong versions, %d told by fewer than five lines' % (len(WRONG), missed))
    return missed > 0


if __name__ == '__main__': sys.exit(main())
