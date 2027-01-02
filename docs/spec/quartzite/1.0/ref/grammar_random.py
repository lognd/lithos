#!/usr/bin/env python3
"""Random programs, boards and fact files from the productions of 02_grammar.md, and the verdict of the grammar on any text.

Usage (python3 -I grammar_random.py [--page 02_grammar.md] ..):
  --write N [--start program]     N random texts that the grammar accepts, separated by a line `// ----`
  --edited N [--start program]    N texts with one token changed; the first line of each is `// accepted` or `// refused`
  --productions N [--only fn]     N texts for each production (or for one), made without a look at the order of alternatives;
                                  prints each text that is not read to the end, or not in the parts from which it was made
  --verdict FILE ..               one line for each file: accepted, or refused with line and column
  --check grammar_cases.txt       the cases beside this file
Options: --seed N, --size N (tokens a text has room for, 60 if not given).

Start rules: program (.qz), board (.cup), part_file (.cupp), fact_file (.qzp, .qzf). Any production can be a start.

The cases file has heads `[start: production]`, below them lines `+ text` that the start rule reads to the end through that
production, lines `- text` that it refuses, and lines `= text ==> text`, a value and the same with all its brackets. `#` begins a
note. Under `[start: bytes]` a sign may be written `\\x0D`.

How a text is made: of a choice any alternative is taken; of `[e]`, `e*` and `e+` any number; `!e` and `&e` are written down
with their place and tested when the text is finished, and a text in which one of them does not hold is thrown away. What is
left is a text that the productions promise. If it is read otherwise than it was made, one alternative hides another."""
import argparse, os, random, re, sys
try: import re._parser as sre
except ImportError: import sre_parse as sre
sys.setrecursionlimit(100000)
TRIVIA = re.compile(r'(?:[ \t\r\n]+|//[^\n]*)*')
FOREIGN = re.compile(r'\r(?!\n)|[^\t\n\r -~]')           # no sign of a file: R10101
TOKEN = re.compile(r'\s*(?:(?P<note>//[^\n]*)|(?P<lit>"(?:[^"\\]|\\.)*")|(?P<re>/(?:[^/\\\n]|\\.)+/)|(?P<name>\w+)|(?P<op>[\[\]()*+!&^|]))')


# ---- the page: name -> expression ----
def load(page):
    """Expressions: ('lit', s) ('re', compiled) ('ref', name) ('seq' | 'alt', [..]) ('opt' | 'star' | 'plus' | 'not' | 'and' | 'tight', e)"""
    fence = re.search(r'```peg\n(.*?)\n```', page, re.S).group(1)
    rules = {}
    for m in re.finditer(r'^(\w+)\s*:=(.*(?:\n[ \t]+.*)*)', fence, re.M):
        toks, i, body = [], 0, m.group(2)
        while body[i:].strip():
            t = TOKEN.match(body, i)
            if not t: raise SystemExit('%s: cannot read %r' % (m.group(1), body[i:i + 20]))
            if t.lastgroup != 'note': toks.append((t.lastgroup, t.group(t.lastgroup)))
            i = t.end()
        if m.group(1) in rules: raise SystemExit('two rules ' + m.group(1))
        rules[m.group(1)] = choice(toks)
        if toks: raise SystemExit('%s: text left: %r' % (m.group(1), toks[:3]))
    return rules


def choice(toks):
    alts = [sequence(toks)]
    while toks and toks[0] == ('op', '|'): toks.pop(0); alts.append(sequence(toks))
    return alts[0] if len(alts) == 1 else ('alt', alts)


def sequence(toks):
    out = []
    while toks and toks[0] not in (('op', '|'), ('op', ')'), ('op', ']')):
        k, v = toks.pop(0)
        if (k, v) in (('op', '!'), ('op', '&'), ('op', '^')):
            kind = {'!': 'not', '&': 'and', '^': 'tight'}[v]; e = (kind, atom(toks, *toks.pop(0)))
        else: e = atom(toks, k, v)
        while toks and toks[0] in (('op', '*'), ('op', '+')): e = ({'*': 'star', '+': 'plus'}[toks.pop(0)[1]], e)
        out.append(e)
    return out[0] if len(out) == 1 else ('seq', out)


def atom(toks, k, v):
    if k == 'lit': return ('lit', re.sub(r'\\(.)', r'\1', v[1:-1]))
    if k == 're': return ('re', re.compile(v[1:-1]))
    if k == 'name': return ('ref', v)
    e = choice(toks); toks.pop(0)
    return e if v == '(' else ('opt', e)


# ---- the verdict: a parser with a memory, straight from the notation ----
class Parser:
    def __init__(self, rules):
        self.rules, self.parts = rules, {}
        self.code = {n: self.make(e, n.isupper()) for n, e in rules.items()}

    def part(self, e):
        if id(e) not in self.parts: self.parts[id(e)] = self.make(e, False)
        return self.parts[id(e)]

    def reads(self, start, text):
        """(end or None, farthest place at which a terminal was expected)"""
        self.t, self.memo, self.far, self.quiet, self.seen = text, {}, 0, 0, set(); m = FOREIGN.search(text)
        if m: return None, m.start()
        return self.call(start, 0), self.far

    def call(self, name, i):
        key = (name, i)
        if key not in self.memo:
            self.memo[key] = None
            self.memo[key] = self.code[name](i)
        r = self.memo[key]
        if r is not None: self.seen.add(name)
        return r

    def fail(self, i):
        if not self.quiet and i > self.far: self.far = i

    def make(self, e, lexical):
        """A function from a place to the place behind the match, or None."""
        k, v = e
        skip = (lambda i: i) if lexical else (lambda i: TRIVIA.match(self.t, i).end())
        if k == 'lit':
            word = v[-1].isalnum() or v[-1] == '_'
            def f(i):
                i = skip(i); j = i + len(v)
                if self.t.startswith(v, i) and not (word and re.match('[A-Za-z0-9_]', self.t[j:j + 1])): return j
                self.fail(i)
            return f
        if k == 're':
            def f(i):
                i = skip(i); m = v.match(self.t, i)
                if m: return m.end()
                self.fail(i)
            return f
        if k == 'ref':
            if v.isupper() and not lexical: return lambda i: self.call(v, skip(i))
            return lambda i: self.call(v, i)
        if k == 'tight': return self.make(v, True)
        if k in ('seq', 'alt'):
            parts = [self.make(x, lexical) for x in v]
            if k == 'seq':
                def f(i):
                    for p in parts:
                        i = p(i)
                        if i is None: return None
                    return i
                return f
            def f(i):
                for p in parts:
                    j = p(i)
                    if j is not None: return j
            return f
        p = self.make(v, lexical)
        if k == 'opt':
            def f(i):
                j = p(i)
                return i if j is None else j
            return f
        if k in ('star', 'plus'):
            def f(i):
                j = p(i)
                if j is None: return i if k == 'star' else None
                while j is not None and j != i: i, j = j, p(j)
                return i
            return f
        def f(i):
            self.quiet += 1; j = p(i); self.quiet -= 1
            return i if (j is None) == (k == 'not') else None
        return f

    def tree(self, name, i):
        """(production, begin, end, parts) of the text that `reads` has accepted; a part without a production is a word or a sign"""
        kids = []
        return name, i, self.walk(self.rules[name], i, name.isupper(), kids), kids

    def walk(self, e, i, lexical, kids):
        k, v = e
        if (id(e), lexical) not in self.parts: self.parts[id(e), lexical] = self.make(e, lexical)
        end = self.parts[id(e), lexical](i)
        if end is None or k in ('not', 'and'): return end
        if k == 'ref' and not v.isupper(): kids.append(self.tree(v, i))
        elif k in ('lit', 're', 'ref'): kids.append(('', i, end, []))
        elif k == 'tight': self.walk(v, i, True, kids)
        elif k == 'seq':
            for x in v: i = self.walk(x, i, lexical, kids)
        elif k == 'alt': next(x for x in v if self.walk(x, i, lexical, kids) is not None)
        else:
            j = i
            while j is not None and (j == i or k != 'opt'): i, j = j, self.walk(v, j, lexical, kids)
        return end

    def brackets(self, node):
        """The words of the text, and brackets round each operation of a value"""
        name, i, j, kids = node
        if not kids: return TRIVIA.sub('', self.t[i:j], 1) if not name else ''
        parts = [s for s in map(self.brackets, kids) if s]
        return '(' + ' '.join(parts) + ')' if name in VALUE and len(parts) > 1 else ' '.join(parts)


VALUE = 'handled attempt chain logic condition comparison operand bits band range joined sum product unary'.split()


# ---- the writer ----
POOL = {'NAME': 'a b n led pwm btn count_1'.split(), 'LABEL': 'a in led loop x auto b2'.split(), 'TYPE': 'A Mode Crc Pin Timeout Locked Dq'.split(),
        'WORD': 'x for in u8 EN center mV if kHz to'.split(), 'REF': 'a b x led u8 i16 mV count_1 fixed degC std'.split(),
        'MEMBER': 'a 1 pa5 b2 gnd 12'.split(), 'UNIT': 'ms V mV % kHz degC us A m s'.split()}


def sample(tree, rng):
    """A random text for a parsed regular expression; what looks around itself is left to the test behind it."""
    out = []
    for op, av in tree:
        op = str(op)
        if op == 'LITERAL': out.append(chr(av))
        elif op == 'IN':
            sets = []
            if str(av[0][0]) == 'NEGATE': out.append(rng.choice('ab xyz09.,;!#')); continue
            for o, a in av: sets += [chr(a)] if str(o) == 'LITERAL' else [chr(c) for c in range(a[0], a[1] + 1)] if str(o) == 'RANGE' else [' ']
            out.append(rng.choice(sets))
        elif op == 'BRANCH': out.append(sample(rng.choice(av[1]), rng))
        elif op == 'SUBPATTERN': out.append(sample(av[3], rng))
        elif op in ('MAX_REPEAT', 'MIN_REPEAT'):
            lo, hi, sub = av
            for _ in range(rng.randint(lo, min(int(hi), lo + 2))): out.append(sample(sub, rng))
        elif op == 'NOT_LITERAL' or op == 'ANY': out.append(rng.choice('ab 0'))
        elif op not in ('ASSERT', 'ASSERT_NOT', 'AT'): raise SystemExit('regular expression: ' + op)
    return ''.join(out)


class Writer:
    def __init__(self, rules, parser, rng, size):
        self.rules, self.p, self.rng, self.size = rules, parser, rng, size
        self.words = []                                              # every word of the page: a name may be one unless it is reserved
        def words(e):
            if e[0] == 'lit' and re.match(r'[a-z]\w*$', e[1]): self.words.append(e[1])
            elif e[0] in ('seq', 'alt'): [words(x) for x in e[1]]
            elif e[0] not in ('lit', 're', 'ref'): words(e[1])
        for e in rules.values(): words(e)
        self.least = {n: 10 ** 9 for n in rules}                     # fewest nested productions below each one
        changed = True
        while changed:
            changed = False
            for n, e in rules.items():
                d = 1 + self.depth(e)
                if d < self.least[n]: self.least[n] = d; changed = True

    def depth(self, e):
        k, v = e
        if k == 'ref': return self.least[v]
        if k == 'seq': return max([self.depth(x) for x in v], default=0)
        if k == 'alt': return min(self.depth(x) for x in v)
        if k in ('plus', 'tight'): return self.depth(v)
        return 0

    def token(self, name):
        """A text that the lexical rule reads whole."""
        for _ in range(200):
            s = self.rng.choice(self.words if name in ('NAME', 'LABEL', 'REF', 'WORD', 'MEMBER') and self.rng.random() < .5 else POOL[name]) \
                if name in POOL else self.lexical(self.rules[name])
            if s and self.p.reads(name, s)[0] == len(s): return s
        raise SystemExit('no text for ' + name)

    def lexical(self, e):
        k, v = e
        if k == 'lit': return v
        if k == 're': return sample(sre.parse(v.pattern), self.rng)
        if k == 'ref': return self.rng.choice(POOL[v]) if v in POOL else self.lexical(self.rules[v])
        if k == 'seq': return ''.join(self.lexical(x) for x in v)
        if k == 'alt': return self.lexical(self.rng.choice(v))
        if k == 'opt': return self.lexical(v) if self.rng.random() < .4 else ''
        if k in ('star', 'plus'): return ''.join(self.lexical(v) for _ in range(self.rng.randint(k == 'plus', 2)))
        return '' if k in ('not', 'and') else self.lexical(v)

    def expand(self, e, out, tight=False):
        """Puts (kind, text, tight) and ('!' or '&', expression, None) into out."""
        k, v = e
        rng, full = self.rng, len(out) > self.room
        if k == 'lit': out.append(('word' if v[0].isalpha() else 'sign', v, tight))
        elif k == 're': out.append(('glued', sample(sre.parse(v.pattern), rng), tight))
        elif k == 'ref':
            if v.isupper(): out.append((v, '' if v in ('EOF', 'HERE') else self.token(v), tight))
            else:
                a = sum(x[2] is not None for x in out); self.level += 1; self.expand(self.rules[v], out); self.level -= 1
                self.made.append((v, a, sum(x[2] is not None for x in out)))
        elif k == 'tight': self.expand(v, out, True)
        elif k == 'seq':
            for x in v: self.expand(x, out)
        elif k == 'alt':
            if full or self.level > 40:
                least = min(self.depth(x) for x in v); v = [x for x in v if self.depth(x) == least]
            self.expand(rng.choice(v), out)
        elif k == 'opt':
            if rng.random() < (.12 if full or self.level > 30 else .5): self.expand(v, out)
        elif k in ('star', 'plus'):
            n = k == 'plus'
            while not full and self.level <= 30 and n < 4 and rng.random() < .55: n += 1
            for _ in range(n): self.expand(v, out)
        else: out.append(({'not': '!', 'and': '&'}[k], v, None))

    def text(self, start, e=None):
        """(text, whether every `!e` and `&e` holds and every token is read as it was meant)"""
        out = []; self.made = []; self.level = 0; self.room = self.rng.randint(1, self.size)
        self.expand(e or ('ref', start), out)
        return self.join(out)

    def join(self, out):
        text, last, tests, wide = '', None, [], self.rng.random() < .25
        self.ends = [0]
        for kind, s, tight in out:
            if kind in '!&': tests.append((kind, s, len(text))); continue
            if last and not tight: text += self.gap(last, (kind, s), wide)
            tests.append((kind, s, len(text))); text += s; last = (kind, s) if s else last; self.ends.append(len(text))
        self.p.reads('EOF', text)
        for kind, s, i in tests:
            if kind in '!&':
                if (self.p.part(s)(i) is None) != (kind == '!'): return text, False
            elif kind.isupper() and kind != 'EOF':
                if self.p.call(kind, i) != i + len(s): return text, False
            elif kind == 'word' and re.match(r'\w', text[i + len(s):i + len(s) + 1]): return text, False
        return text, True

    def other(self):
        """The first production of the last text that the parser did not read where the text was made with it."""
        for rule, a, b in self.made:
            if self.p.memo.get((rule, self.ends[a])) != self.ends[b]: return rule, self.ends[a], self.ends[b]

    def gap(self, a, b, wide):
        if a[0] in ('PREFIX', 'glued'): return ' ' if a[1] == '&mut' else ''
        if wide: return self.rng.choice([' ', ' ', '  ', '\n', ' // a note\n'])
        if a[1] in ('(', '[', '.', '..', '<', '#[') or b[1] in (')', ']', ',', ';', '.', '>'): return ''
        if a[0] == 'RANGE' or b[0] == 'RANGE': return ''
        if b[1] in ('(', '[') and a[0] != 'word': return ''
        if a[1] in ';{}' or b[1] == '}': return '\n'
        return ' '


PIECE = re.compile(r'"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|\w+|//[^\n]*|\.\.=?|[-+*/|%^~<>=!&]+|\S')


def edited(text, rng):
    p = [m for m in PIECE.finditer(text) if not m.group().startswith('//')]
    if not p: return text
    m, o = rng.choice(p), rng.choice(p)
    new = rng.choice(['', m.group() + ' ' + m.group(), o.group(), m.group() + ' ' + o.group(), rng.choice('; , : { } ( ) [ ] = -> . within on let 5ms x'.split())])
    return text[:m.start()] + new + text[m.end():]


def place(text, i): return '%d:%d' % (text.count('\n', 0, i) + 1, i - (text.rfind('\n', 0, i) + 1) + 1)


def check(path, rules, parser):
    """The cases: every line has the verdict of its sign, and every production that a head names is there with both signs."""
    start = want = None; bad = lines = 0; signs = {}
    for n, line in enumerate(open(path, encoding='utf-8'), 1):
        line = line.rstrip('\n')
        m = re.match(r'\[(\w+): (\w+)\]$', line)
        if m: start, want = m.groups(); signs.setdefault((start, want), set()); continue
        if not line or line.startswith('#'): continue
        sign, text = line[0], line[2:]; lines += 1; groups = None
        if sign == '=': sign = '+'; text, groups = text.split(' ==> ')
        if want == 'bytes': text = text.encode().decode('unicode_escape')
        end, far = parser.reads(start, text)
        ok = end is not None and TRIVIA.match(text, end).end() == len(text)
        if sign == '+' and ok and want not in parser.seen | {'bytes'}: ok = None
        if (sign == '+') != (ok is True): bad += 1; print('%s:%d: %s, wanted %s: %s' % (path, n, {True: 'accepted', False: 'refused at ' + place(text, far), None: 'read, but not by ' + want}[ok], sign, line[2:]))
        elif groups and re.sub(r'\s', '', parser.brackets(parser.tree(start, 0))) != re.sub(r'\s', '', groups): bad += 1; print('%s:%d: read as %s' % (path, n, parser.brackets(parser.tree(start, 0))))
        signs[(start, want)].add(sign)
    for k, s in signs.items():
        if s != {'+', '-'}: bad += 1; print('%s: %s has no line %s' % (path, k[1], ({'+', '-'} - s).pop()))
    print('%d lines, %d productions, %d wrong' % (lines, len(signs), bad))
    return bad


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    a = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    for o in ('--write', '--edited', '--productions'): a.add_argument(o, type=int)
    a.add_argument('--start', default='program'); a.add_argument('--seed', type=int, default=1); a.add_argument('--size', type=int, default=60)
    a.add_argument('--page', default=os.path.join(here, '..', '02_grammar.md')); a.add_argument('--check')
    a.add_argument('--verdict', nargs='+'); a.add_argument('--only')
    o = a.parse_args()
    rules = load(open(o.page, encoding='utf-8').read()); parser = Parser(rules)
    rng = random.Random(o.seed); w = Writer(rules, parser, rng, o.size)
    if o.check: return 1 if check(o.check, rules, parser) else 0
    if o.verdict:
        for f in o.verdict:
            t = open(f, 'rb').read().decode('latin-1'); start = {'.cup': 'board', '.cupp': 'part_file', '.qzp': 'fact_file', '.qzf': 'fact_file'}.get(os.path.splitext(f)[1], 'program')
            end, far = parser.reads(start, t)
            print(f + ': ' + ('accepted' if end == len(t) else 'refused at ' + place(t, far)))
    if o.productions:
        made = lost = 0; bad = {}
        for n in rules:
            if n.isupper() or (o.only and n != o.only): continue
            for _ in range(o.productions):
                t, holds = w.text(n); made += 1
                if not holds: lost += 1; continue
                end, far = parser.reads(n, t)
                if end is None or TRIVIA.match(t, end).end() != len(t): bad.setdefault((n, 'not read to the end'), []).append((len(t), t, far)); continue
                o2 = w.other()
                if o2: bad.setdefault((n, 'read another way than made: ' + o2[0]), []).append((len(t), t, o2[1]))
        for (n, how), l in bad.items():
            size, t, far = min(l); print('%s: %d texts %s, the shortest at %s:\n    %s' % (n, len(l), how, place(t, far), t.replace('\n', '\n    ')))
        print('%d texts, %d thrown away, %d not read as they were made' % (made, lost, sum(map(len, bad.values()))))
        return 1 if bad else 0
    n = 0
    while n < (o.write or o.edited or 0):
        t, holds = w.text(o.start)
        if not holds or parser.reads(o.start, t)[0] != len(t) or not t.strip(): continue
        n += 1
        if o.write: print(t.rstrip() + '\n// ----')
        else: t = edited(t, rng); print('// ' + ('accepted' if parser.reads(o.start, t)[0] == len(t) else 'refused') + '\n' + t.rstrip() + '\n// ----')
    return 0


if __name__ == '__main__': sys.exit(main())
