#!/usr/bin/env python3
"""Reads spellings.tsv, the table of forms of other languages behind R10214, and answers a text with it.

Usage: python3 -I spellings.py --answer 'if a && b { f(); }' [--stands-as statement]    the message and its fix, or an example
       python3 -I spellings.py --check [FILE ..]     tests every row, and accepted texts, those of grammar_cases.txt and the
                                                     programs in the given files (.qz, .md), against all rows
       [--page 02_grammar.md] for another page

Columns: language; asked_by; place; spelling; message; fix; stands_as; wrong; reads_as; right.
- `asked_by`: `grammar` when the grammar refuses the text, `names` when it reads the text and a name, a type or a unit in it is
  unknown, `types` when a truth value has to stand there or a task gives back a value.
- `place`: `start` when the first word begins an item or a statement, else `any`.
- `spelling` is a row of words and signs. In it `$n` is a name, `$T` a type word, `$F` one of another language, `$x $y $c` are
  values, `$p` a name with calls and members behind it, `$q` a number, `$u $w` units, `$b` anything whose brackets are closed,
  `$P` a list of parameters as C writes it, `$o=` one of `|= &= ^= <<= >>=`, `$a` one number, text or value in brackets, `$W` a
  whole type with its width in its name, `$C` a type of which every compiler makes the same. Six signs look and take nothing:
  `<<` a value begins here, `>>` a value ends here, `<-` no sign stands in front, `>-` no word follows, `>|` the line ends,
  `>!` what follows binds looser than a `not`, `>;` the statement ends.
  Between two strokes, `/../`, it is a regular expression for one word, number, text or note.
- `message` is the sentence behind the code, `fix` what takes the place of these words: `$T` becomes the type of this language,
  `$n` is written in small letters, `$0` is the first value of `$T`, `\\1` a group; `($x)` loses its brackets when `$x` is one
  value. A row without a fix shows `right` as an example.
- `wrong` is a text that `stands_as` an item, a statement ..; `right` is read by the production `reads_as`.
The first row that fits is the answer. A row of the grammar fits when the place at which the grammar stops lies among its words.

A fix does exactly what the line did where it comes from. So it is offered only when every row that is met has one and the
grammar reads what is left, and never in a line in which C may count in another way (`unsure`): with `-`, `/`, `%` or `~`, with a
type or a number that is unsigned and as wide as an `int`, with a comparison of something computed or a shift by it, or of two names, one of
which may have a sign and the other not. `spellings_c.py` compares the values.
"""
import argparse, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g
TYPES = {'int': 'i32', 'unsigned': 'u32', 'long': 'i32', 'short': 'i16', 'char': 'u8', 'byte': 'u8', 'word': 'u16', 'float': 'f32', 'double': 'f32', 'boolean': 'bool', 'size_t': 'u32'}
UNSURE = ('unsigned', 'char', 'double', 'size_t')        # of these the width, the sign or the digits differ
TYPES.update({'%sint%d_t' % (u, n): ('u' if u else 'i') + str(n) for u in ('', 'u') for n in (8, 16, 32, 64)})
OWN = {t: t for t in 'bool u8 u16 u32 u64 i8 i16 i32 i64 f32'.split()}
TOKEN = re.compile(r'''\s*(?:(?P<note>//[^\n]*|/\*.*?\*/)|(?P<text>"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')|(?P<number>\d(?:[eE][+-]\d|\w|\.(?=\w))*)|(?P<word>[A-Za-z_]\w*)|(?P<sign><<=|>>=|\.\.=|\*\*|&&|\|\||\+\+|--|->|=>|::|[-+*/|&^%<>=!]=|<<|>>|\.\.|\S))''', re.S)
UNIT = re.compile(r'[numkMG]?(?:s|V|A|ohm|Hz|W|F|H|m|g|N|J|B|K)|degC|min|rad|deg|KiB|MiB|rpm|baud|%')
OPEN = {'(': ')', '[': ']', '{': '}'}


def tokens(text):
    out, i = [], 0
    while text[i:].strip():
        m = TOKEN.match(text, i); out.append((m.group(m.lastgroup), m.start(m.lastgroup), m.end(), m.lastgroup)); i = m.end()
    return out


def closed(toks, i, j, stop):
    """Whether the brackets of toks[i:j] are closed and none of `stop` stands outside of them"""
    stack = []
    for s, *_ in toks[i:j]:
        if s in OPEN: stack.append(OPEN[s])
        elif s in OPEN.values():
            if not stack or stack.pop() != s: return False
        elif not stack and s in stop: return False
    return not stack


LOOKS = ('<<', '>>', '<-', '>-', '>|', '>!', '>;')
WHOLE = re.compile(r'u?int(8|16|32|64)_t|[ui](8|16|32|64)')
NOT_IN_A_VALUE = {';', ',', '=', '?', ':', '{', '}', '=>', 'let', 'var', 'return', 'if', 'else', 'for', 'while', 'case', 'const', 'static'}


def fit(pattern, toks, i, got):
    """The end of the pattern at toks[i], and what its parts stand for; None when it does not fit"""
    if not pattern: return i, got
    p, rest = pattern[0], pattern[1:]
    if p in LOOKS:
        before = toks[i - 1][0] if i else ''; after = toks[i][0] if i < len(toks) else ';'
        ok = {'<<': before in ('=', '(', ',', '[', 'return', ':', '=>'), '>>': after in (';', ',', ')', ']'), '<-': before not in ('-', '!', '~', '*', '&', '.'),
              '>!': after in (';', ')', ',', ']', '&&', '||', 'and', 'or', '?', ':', '{', '}', '=>'), '>;': after in (';', '}') or i < len(toks) and toks[i][3] == 'word',
              '>-': i >= len(toks) or toks[i][3] != 'word', '>|': i >= len(toks) or '\n' in got['text'][toks[i - 1][2]:toks[i][1]]}[p]
        return fit(rest, toks, i, got) if ok else None
    if p[0] != '$' or p in ('$o=', '$n', '$T', '$C', '$W', '$F', '$q', '$u', '$w'):
        if i >= len(toks): return None
        s, a, b, kind = toks[i]
        if p == '$n': ok = kind == 'word' and s not in TYPES and got.get('$n', (s,))[0] == s
        elif p == '$T': ok = s in TYPES or s in OWN
        elif p == '$C': ok = s in TYPES and s not in UNSURE or s in OWN
        elif p == '$W': ok = bool(WHOLE.fullmatch(s))
        elif p == '$F': ok = s in TYPES and toks[i + 1:i + 2] and toks[i + 1][0] != '<'
        elif p == '$q': ok = kind == 'number'
        elif p in ('$u', '$w'): ok = bool(UNIT.fullmatch(s)) and not (s == '%' and toks[i + 1:i + 2] and toks[i + 1][3] in ('word', 'number'))
        elif p == '$o=': ok = s in ('|=', '&=', '^=', '<<=', '>>=')
        else: ok = s == p
        return fit(rest, toks, i + 1, {**got, p: (s, a, b)} if p[0] == '$' else got) if ok else None
    if p == '$P':
        if i >= len(toks) or toks[i][0] != '(': return None
        j = next((j for j in range(i + 1, len(toks) + 1) if closed(toks, i, j, set())), None)
        inner = [t[0] for t in toks[i + 1:j - 1]] if j else None
        if inner is None or inner != ['void'] and len(inner) % 3 != (2 if inner else 0): return None
        if inner not in ([], ['void']) and any(inner[k] not in {**TYPES, **OWN} for k in range(0, len(inner), 3)): return None
        got = {**got, p: (', '.join('%s: %s' % (inner[k + 1], {**OWN, **TYPES}[inner[k]]) for k in range(0, len(inner), 3)) if inner != ['void'] else '', toks[i][1], toks[j - 1][2])}
        return fit(rest, toks, j, got)
    if p == '$a':
        j = i + 2 if toks[i:i + 1] and toks[i][0] == '-' else i + 1
        if toks[j - 1:j] and toks[j - 1][0] == '(': j = next((k for k in range(j + 1, len(toks) + 1) if closed(toks, j - 1, k, set())), len(toks) + 9)
        elif not toks[j - 1:j] or toks[j - 1][3] not in ('number', 'text'): return None
        return fit(rest, toks, j, {**got, p: (None, toks[i][1], toks[j - 1][2])}) if j <= len(toks) else None
    if p == '$p':
        if i >= len(toks) or toks[i][3] != 'word': return None
        j = i + 1; ends = [j]
        while j < len(toks) and (toks[j][0] == '.' or toks[j][0] in '(['):
            j = j + 2 if toks[j][0] == '.' else next((k for k in range(j + 1, len(toks) + 1) if closed(toks, j, k, set())), len(toks) + 9)
            if j <= len(toks): ends.append(j)
        ends.reverse()
    else: ends = [j for j in range(i if p == '$b' else i + 1, len(toks) + 1) if closed(toks, i, j, set() if p == '$b' else NOT_IN_A_VALUE)]
    if p == '$y': ends.reverse()
    for j in ends:
        r = fit(rest, toks, j, {**got, p: (None, toks[i][1] if i < len(toks) else 0, toks[j - 1][2] if j > i else toks[i][1])})
        if r: return r


def one_value(v):
    """a word, number or text with its calls and members, or something in brackets: nothing can come between its parts"""
    t = tokens(v)
    if not t or t[0][3] not in ('word', 'number', 'text') or t[0][0] in ('not', 'try', 'await', 'if', 'match'): return False
    i = 1
    while i < len(t):
        if t[i][0] == '.': i += 2
        elif t[i][0] in '([': i = next((k for k in range(i + 1, len(t) + 1) if closed(t, i, k, set())), len(t) + 9)
        else: return False
    return i == len(t)


def small(name): return re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', name).lower()


class Row:
    def __init__(self, line): self.language, self.asked_by, self.place, self.spelling, self.message, self.fix, self.stands_as, self.wrong, self.reads_as, self.right = line.rstrip('\n').split('\t')

    def find(self, text, toks, far=None):
        """(begin, end, the text with the fix or None) of the first place at which the row fits"""
        for i, (s, a, b, kind) in enumerate(toks):
            if i and toks[i - 1][0] == '.' and self.spelling[0] not in './$': continue        # a member is no name
            if self.place == 'start' and i and toks[i - 1][0] not in ('{', '}', ';', ')', ']'): continue
            if self.spelling[0] == '/' and len(self.spelling) > 2:
                at_end = self.spelling.endswith(' >|')
                m = re.fullmatch(self.spelling[1:-4 if at_end else -1], s)
                if not m or at_end and not fit(['>|'], toks, i + 1, {'text': text}): continue
                j, new = i + 1, m.expand(self.fix) if self.fix else None
            else:
                r = fit(self.spelling.split(), toks, i, {'text': text})
                if not r: continue
                j, got = r; new = self.fix or None
                for k, (word, x, y) in ((k, v) for k, v in got.items() if k != 'text'):
                    if not new: break
                    v = text[x:y]
                    if k == '$n': v = small(v)
                    if k in ('$T', '$F', '$C', '$W'): k = '$T'; v = {**OWN, **TYPES}[v]; new = new.replace('$0', 'false' if v == 'bool' else '0')
                    if k == '$P': v = word
                    if k == '$o=': k, v = '$o', v[:-1]
                    if one_value(v): new = re.sub(r'(?<![\w$])\(%s\)' % re.escape(k), lambda m: k, new)
                    new = new.replace(k, v)
            begin, end = a, toks[j - 1][2]
            last = toks[j][1] if kind == 'note' and j < len(toks) else end + 1
            if far is not None and not begin <= far <= last: continue
            if new and re.match(r'\w', text[end:end + 1]) and re.search(r'\w$', new): new += ' '
            if new and re.match(r'\w', new) and re.search(r'\w$', text[:begin]): new = ' ' + new
            return begin, end, new if new is None else text[:begin] + new + text[end:]


def table(path): return [Row(l) for l in open(path, encoding='utf-8').readlines()[1:] if l.strip()]


def answer(rows, text, far):
    """The row and its find; `far` is the place at which the grammar stops, or None when it reads the text"""
    toks = tokens(text)
    for r in rows:
        if (r.asked_by == 'grammar') == (far is not None):
            f = r.find(text, toks, far)
            if f: return r, f


def repaired(rows, stops, start, text):
    """The text after every fix of the table: what a fix leaves is answered again, until no row fits or one has no fix"""
    for _ in range(20):
        r = answer(rows, text, stops(start, text))
        if not r or not r[1][2]: return text, r and r[0]
        text = r[1][2]
    return text, None


def unsure(t):
    """whether C may count in another way in these tokens"""
    words = [s for s, *_ in t]; operand = lambda i: 0 <= i < len(t) and (t[i][3] in ('word', 'number', 'text') or words[i] in '()[]')
    between = lambda i: operand(i - 1) and words[i - 1] not in '([' and operand(i + 1) and words[i + 1] not in ')]'
    compared = [i for i, s in enumerate(words) if s in ('==', '!=', '<', '>', '<=', '>=') and between(i) and not (s == '<' and words[i - 1] in ('Option', 'Result')) and words[i - 1] not in TYPES]
    if any(s == '-' or s in ('/', '/=', '%', '%=', '~') and operand(i + 1) for i, s in enumerate(words)): return True
    if any(s in ('unsigned', 'size_t', 'uint32_t', 'uint64_t') or re.fullmatch(r'(0x[0-9A-Fa-f]+|\d+)([uU][lL]*|[lL]+[uU])', s) for s in words): return True
    if compared and any(s in ('+', '*', '<<', '>>') and between(i) for i, s in enumerate(words)): return True
    if any(s in ('<<', '>>', '<<=', '>>=') for s in words) and any(s in ('+', '*', '+=', '*=') for s in words): return True
    plain = lambda i: t[i][3] == 'number' or words[i] in ('true', 'false', 'none', 'TRUE', 'FALSE', 'True', 'False', 'NULL', 'None', 'nullptr', '!', 'not')
    return any(not plain(i - 1) and not plain(i + 1) for i in compared)


def offered(rows, stops, start, text):
    """The fix that is shown, or None"""
    if unsure(tokens(text)): return None
    new, open_row = repaired(rows, stops, start, text)
    return new if new != text and open_row is None and stops(start, new) is None and not answer(rows, new, None) else None


def main():
    a = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    a.add_argument('--answer'); a.add_argument('--stands-as', default='statement'); a.add_argument('--check', dest='texts', nargs='*', default=[]); a.add_argument('--table', default=os.path.join(HERE, 'spellings.tsv')); a.add_argument('--page', default=os.path.join(HERE, '..', '02_grammar.md'))
    o = a.parse_args(); rows = table(o.table)
    p = g.Parser(g.load(open(o.page, encoding='utf-8').read())); bad = 0
    def stops(start, text): end, far = p.reads(start, text); return None if end is not None and g.TRIVIA.match(text, end).end() == len(text) else far
    if o.answer:
        far = stops(o.stands_as, o.answer); r = answer(rows, o.answer, far); whole = offered(rows, stops, o.stands_as, o.answer); said = r and r[0].message.replace('$F', next((s for s, *_ in tokens(o.answer) if s in TYPES), '')).replace('$T', next((TYPES[s] for s, *_ in tokens(o.answer) if s in TYPES), ''))
        print('R10214 other_language_word: %s\n  = %s' % (said, 'fix: ' + whole if whole else 'note: ' + r[0].right) if r else 'no row'); return 0
    def complain(r, why): nonlocal bad; bad += 1; print('%s | %s: %s' % (r.spelling, r.wrong, why))
    for r in rows:
        if stops(r.reads_as, r.right) is not None: complain(r, '`right` is not read as %s: %s' % (r.reads_as, r.right))
        far = stops(r.stands_as, r.wrong)
        if (far is None) == (r.asked_by == 'grammar'): complain(r, 'the grammar %s the text, and the row is asked by %s' % ('reads' if far is None else 'refuses', r.asked_by)); continue
        got = answer(rows, r.wrong, far)
        if not got: complain(r, 'no row fits' + (' where the grammar stops, at %d' % far if far is not None else '')); continue
        if got[0] is not r: complain(r, 'answered by the row of ' + got[0].spelling); continue
        if r.fix and got[1][2] != r.right: complain(r, 'the fix gives ' + got[1][2])
        if r.fix and r.asked_by != 'types' and offered(rows, stops, r.stands_as, r.wrong) != r.right: complain(r, 'the fix is not offered')
        if len(r.message) > 120: complain(r, 'the message has %d characters' % len(r.message))
        if answer(rows, r.right, None): complain(r, '`right` meets the row of ' + answer(rows, r.right, None)[0].spelling)
    lines = 0
    for line in open(os.path.join(HERE, 'spellings.txt'), encoding='utf-8'):
        if line[0] in '#\n': continue
        lines += 1; start, line = line.split(': ', 1); wrong, right = (x.strip() for x in line.split(' ==> '))
        wrong = wrong.replace('<new line>', '\n'); got = offered(rows, stops, start, wrong) or ('an example' if answer(rows, wrong, stops(start, wrong)) else 'no row')
        if got.replace('\n', '<new line>') != right or right not in ('an example', 'no row') and stops(start, got) is not None: bad += 1; print('%s\n   gives  %s\n   wanted %s' % (wrong, got, right))
    n = alarm = 0                                                     # accepted texts: no row that asks for names may meet them
    for start, text in accepted(o.texts):
        if stops(start, text) is not None: continue
        n += 1; got = answer([r for r in rows if r.asked_by == 'names'], text, None)
        if got: alarm += 1; print('an accepted text meets the row of %s: %s' % (got[0].spelling, text[max(0, got[1][0] - 30):got[1][1] + 10].replace('\n', ' ')))
    print('%d rows, %d with a fix, and %d lines, %d faults; %d accepted texts, %d meet a row' % (len(rows), sum(bool(r.fix) for r in rows), lines, bad, n, alarm))
    return bad + alarm > 0


def accepted(paths):
    """(start, text) of the lines `+` of the cases and of the programs in the given files"""
    start = 'program'
    for line in open(os.path.join(HERE, 'grammar_cases.txt'), encoding='utf-8'):
        if line[0] == '[': start = line[1:].split(':')[0]
        elif line[:2] in ('+ ', '= ') and start in ('program', 'item', 'statement', 'expr', 'type'): yield start, line[2:].rstrip('\n').split(' ==> ')[0]
    for f in paths:
        t = open(f, encoding='utf-8').read()
        if f.endswith('.qz'): yield 'program', t
        for b in re.finditer(r'(?ms)^```quartzite\n(.*?)^```', t): yield 'program', b.group(1); yield 'block', '{' + b.group(1) + '}'


if __name__ == '__main__': sys.exit(main())
