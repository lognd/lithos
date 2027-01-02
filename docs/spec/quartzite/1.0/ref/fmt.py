#!/usr/bin/env python3
"""The layout of 01_programs.md, 1.8: what `lithos fmt` makes of a file.

Usage: python3 -I fmt.py FILE ..                 prints each file in its layout (.qz .cup .cupp .qzp .qzf)
       python3 -I fmt.py --check fmt.txt         compares the texts with those in the file
       python3 -I fmt.py --pages                 the lines of the blocks on all pages that it would change

It reads a text with the grammar of 02_grammar.md, so it knows of each sign to which form it belongs, and writes the words
again with their blanks. Then it reads its own text and compares: the same words in the same groups, the same notes. If that
fails it stops with `defect of the tool` and changes nothing.
"""
import glob, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g


class Reader(g.Parser):
    def walk(self, e, i, lexical, kids):
        end = super().walk(e, i, lexical, kids)
        if e[0] == 'ref' and e[1].isupper() and end is not None and e[1] not in ('NAME', 'REF', 'LABEL', 'WORD', 'TYPE', 'MEMBER'): kids[-1] = (e[1], *kids[-1][1:])
        return end


P = Reader(g.load(open(os.path.join(HERE, '..', '02_grammar.md'), encoding='utf-8').read()))
START = {'.qz': 'program', '.cup': 'board', '.cupp': 'part_file', '.qzp': 'fact_file', '.qzf': 'fact_file'}
# a word behind which a value, a list or a name begins; a `.`, `(` or `-` behind it keeps its blank
OPENING = set('on return in and or not orelse catch else if match while for try await implies from as as_ let lock to over by at then'.split())


class Refused(Exception): pass


class Leaf:
    def __init__(self, text, rule, a, b): self.text, self.rule, self.a, self.b = text, rule, a, b


def parse(start, text):
    """(the tree with leaves, the leaves in order); a tree is (rule, [tree or Leaf, ..])"""
    end, far = P.reads(start, text)
    if end is None or g.TRIVIA.match(text, end).end() != len(text): raise Refused(far)
    leaves = []
    def build(t, rule):
        name, a, b, kids = t
        a = g.TRIVIA.match(text, a).end() if a < len(text) else a
        if not name or name.isupper():
            l = Leaf(text[a:b], rule if not name else name, a, b)
            if l.text: leaves.append(l)
            return l
        return (name, [build(k, name) for k in kids if k[2] is not None])
    return build(P.tree(start, 0), ''), leaves


# ---- what a text means, as far as blanks, brackets and commas could change it ----
def number(t):
    m = re.fullmatch(r'(0x[0-9A-Fa-f_]+|0b[01_]+|[0-9_]+(?:\.[0-9_]+)?(?:e[+-]?\d+)?)(.*)', t, re.S)
    unit = re.sub(r'\s', '', m[2]); unit = unit[1:-1] if unit[:1] == '[' else unit
    return m[1].replace('_', '').upper(), unit


def shape(t):
    """The tree without the brackets, commas and levels that say nothing; what stands in a row is grouped from the left"""
    if isinstance(t, Leaf): return number(t.text) if t.rule in ('NUMBER', 'COUNT', 'HEX') else re.sub(r'\s+', ' ', t.text)
    name, kids = t
    if name == 'primary' and isinstance(kids[0], Leaf) and kids[0].text == '(': return shape(kids[1])
    if name == 'base' and isinstance(kids[0], tuple) and len(kids) == 2 and kids[1][0] == 'states':
        words = [l.text for k in kids for l in flat(k)]
        if words in (['Pin', '[', 'Output', ']'], ['Pin', '[', 'Input', ']']): return words[2]
    kids = [k for i, k in enumerate(kids) if not (isinstance(k, Leaf) and k.text == ',' and (i + 1 == len(kids) or isinstance(kids[i + 1], Leaf) and kids[i + 1].text in ')]}>'))]
    s = [shape(k) for k in kids]; s = [x for x in s if x != '']
    if len(s) == 1: return s[0]
    if name in ('sum', 'product', 'joined', 'bits', 'logic') and len(s) > 3 or name == 'chain' and len(s) > 3:
        left = s[0]
        for i in range(1, len(s), 2): left = (name, left, *s[i:i + 2])
        return left
    return (name, *s)


def flat(t): return [t] if isinstance(t, Leaf) else [l for k in t[1] for l in flat(k)]


def notes(text, leaves):
    """[(number of the leaf in front of it, its text)]"""
    out, at = [], 0
    for i, l in enumerate(leaves + [Leaf('', '', len(text), len(text))]):
        out += [(i, m[0].replace('\t', ' ').rstrip()) for m in re.finditer(r'//[^\n]*', text[at:l.a])]; at = l.b
    return out


# ---- blanks ----
def value_ends(l): return l.text in (')', ']', '}', '>') or l.rule in ('NUMBER', 'STRING', 'TEXT', 'CHAR', 'COUNT', 'FRAME', 'DECIMAL', 'SIZE') or bool(re.fullmatch(r'\w+', l.text)) and l.text not in OPENING


def tight(l, r):
    """whether no blank stands between two words of a line"""
    a, b = l.text, r.text
    if b in (',', ';', ')', ']') or a in ('(', '['): return True
    if a == '#' or a == '#[' or r.rule == 'attribute' and b == '[': return True
    if b == '{': return a == '.'
    if a == '{' or b == '}': return 'use' in (l.rule, r.rule)
    if b == ':': return True
    if a == ':': return l.rule in ('index', 'netlist')
    if a == '@' or b == '@': return 'netlist' in (l.rule, r.rule)
    if b in ('..', '..=') or b and r.rule == 'RANGE': return r.rule not in ('shared', 'policy', 'policy_row', 'settings')
    if a in ('..', '..=') or l.rule == 'RANGE': return True
    if a == '.': return True
    if l.rule == 'PREFIX': return a != '&mut'
    if b == '.': return value_ends(l)
    if a == '?' or a == '!' or b == '!': return True
    if a == '&' and l.rule == 'type': return True
    if a == '-' and l.rule in ('literal', 'atom'): return True
    if '<' in (a, b) and (l if a == '<' else r).rule in ('type_args', 'type_params'): return True
    if b == '>' and r.rule in ('type_args', 'type_params'): return True
    if b == '(': return r.rule not in ('primary', 'let', 'lock')
    if a == ']' and l.rule in ('base', 'type'): return b[:1] not in ('+', '{')
    if b == '[': return r.rule in ('postfix', 'store', 'states', 'part_of', 'part')
    return False


# ---- words ----
def word(l):
    t = l.text
    if l.rule in ('NUMBER', 'COUNT', 'HEX'):
        m = re.fullmatch(r'(0x[0-9A-Fa-f_]+|0b[01_]+|[0-9_]+)(.*)', t, re.S); n, rest = m.groups()
        if n[:2] == '0x': n = '0x' + n[2:].upper()
        elif n[:2] != '0b':
            n = n.replace('_', '')
            if len(n) > 4: n = re.sub(r'(?<=\d)(?=(?:\d{3})+$)', '_', n)
        rest = re.sub(r'\s', '', rest); m = re.fullmatch(r'((?:\.[0-9_]+)?(?:e[+-]?\d+)?)\[(%|[A-Za-z]\w*)\]', rest)
        if m and not (re.match(r'e\d', m[2]) or n == '0' and not m[1] and m[2][0] in 'xb'): rest = m[1] + m[2]
        return n + rest
    return t


def bare(start, text):
    """The text without the brackets that change nothing and with the short names of a pin"""
    again = True
    while again:
        again = False; tree, leaves = parse(start, text); want = shape(tree)
        def brackets(t):
            if isinstance(t, Leaf): return
            if t[0] == 'primary' and isinstance(t[1][0], Leaf) and t[1][0].text == '(' and '\n' not in text[t[1][0].a:t[1][-1].b] and not (isinstance(shape(t), tuple) and len(shape(t)) == 2 and isinstance(shape(t)[0], str) and re.match(r'\d', shape(t)[0]) and re.search(r'-\s*$', text[:t[1][0].a])): yield t[1][0], t[1][-1]
            for k in t[1]: yield from brackets(k)
        def pins(t):
            if isinstance(t, Leaf): return
            if t[0] == 'base' and isinstance(shape(t), str) and len(flat(t)) == 4: yield flat(t)
            for k in t[1]: yield from pins(k)
        tries = [text[:o.a] + ' ' * (text[o.a - 1:o.a] not in ('', ' ', '(', '[')and re.match(r'\w', text[o.a - 1]) is not None) + text[o.b:c.a].strip() + ' ' * (re.match(r'\w', text[c.b:]) is not None) + text[c.b:] for o, c in brackets(tree)]
        tries += [text[:f[0].a] + f[2].text + text[f[3].b:] for f in pins(tree)]
        for new in tries:
            try: same = shape(parse(start, new)[0]) == want
            except Refused: continue
            if same: text = new; again = True; break
    return text


def on_one_line(start, text):
    """the text with each range on one line, if no note stands in it"""
    while True:
        leaves = parse(start, text)[1]
        for a, b, c in zip(leaves, leaves[1:], leaves[2:]):
            if b.rule == 'RANGE' and '\n' in text[a.b:c.a] and not text[a.b:b.a].strip() and not text[b.b:c.a].strip(): text = text[:a.b] + b.text + text[c.a:]; break
        else: return text


def layout(start, text):
    text = text.replace('\r\n', '\n').replace('\t', ' '); before, old = parse(start, text); kept = notes(text, old)
    text = bare(start, on_one_line(start, text)); tree, leaves = parse(start, text); said = notes(text, leaves)
    line_of = lambda at: text.count('\n', 0, at)
    # the last comma of a list: there when the bracket that closes it stands on a line of its own, else not
    lists = set()
    def look(t):
        if isinstance(t, Leaf): return
        k = t[1]
        if k and isinstance(k[-1], Leaf) and k[-1].text in (')', ']', '}', '>'): lists.add(k[-1])
        for i, x in enumerate(k):
            if isinstance(x, Leaf) and x.text in (')', ']', '}'): lists.add(x)
            look(x)
    look(tree); drop, add = set(), set()
    for i, l in enumerate(leaves):
        if i and l.text in (')', ']', '}', '>') and l in lists:
            own = line_of(l.a) != line_of(leaves[i - 1].b - 1)
            if leaves[i - 1].text == ',' and not own:
                drop.add(leaves[i - 1])
                if line_of(l.a) != line_of(leaves[i - 2].b - 1): add.add(leaves[i - 2])
            elif own and leaves[i - 1].text not in (',', ';', '(', '[', '{'):
                try: same = shape(parse(start, text[:leaves[i - 1].b] + ',' + text[leaves[i - 1].b:])[0]) == shape(tree)
                except Refused: same = False
                if same: add.add(leaves[i - 1])
    lines = [[] for _ in range(text.count('\n') + 1)]
    for l in leaves:
        if l not in drop: lines[line_of(l.a)].append(l)
    out, stack, last, k = [], [], None, 0                            # stack: for each open bracket the indent of its line
    for n, row in enumerate(lines):
        raw = text.split('\n')[n]; end = row[-1].b if row else None
        start_of = sum(len(x) + 1 for x in text.split('\n')[:n])
        tail = raw[end - start_of:] if row else raw
        note = next((m for m in [re.search(r'//.*', tail)] if m), None)
        if not row and not note: out.append(''); continue
        opens = lambda l: l.text in ('(', '[', '{') or l.text == '<' and l.rule in ('type_args', 'type_params')
        closes = lambda l: l.text in (')', ']', '}') or l.text == '>' and l.rule in ('type_args', 'type_params')
        closing = bool(row) and closes(row[0])
        depth = stack[-1][0] if closing and stack else stack[-1][0] + 1 if stack else 0
        going_on = row and last is not None and not closing and not opens(last) and last.text not in ('}', ';', ',') and last not in add and last.rule != 'attribute' and not (last.text == ')' and last.rule == 'attribute')
        indent = depth + bool(going_on); s = ''
        for i, l in enumerate(row):
            # a range with a note in it goes over two lines; there `..` has a blank on both sides
            apart = lambda x: x.rule == 'RANGE' and (row[0] is x or row[-1] is x)
            if i: s += '' if tight(row[i - 1], l) and not apart(l) and not apart(row[i - 1]) else ' '
            s += word(l) + (',' if l in add else '')
            if opens(l): stack.append((indent, l))
            elif closes(l) and stack: stack.pop()
            last = l
        if note and s:
            free = len(tail[:note.start()]); s += ' ' * max(1, free) + note[0].rstrip()
        elif note: s = note[0].rstrip()
        out.append('    ' * indent + s)
    new = re.sub(r'\n{3,}', '\n\n', '\n'.join(out)).strip('\n') + '\n' * bool(leaves or said)
    after, words = parse(start, new)
    if shape(after) != shape(before) or [x for _, x in notes(new, words)] != [x for _, x in kept]: raise AssertionError('defect of the tool:\n' + new)
    return new


def texts(path):
    """(start, text, wanted) of fmt.txt: `[program]`, the text, a line `---->`, the wanted text, an empty line and `====`"""
    for part in open(path, encoding='utf-8', newline='').read().split('\n====\n'):
        part = re.sub(r'(?m)^#(?!\[).*\n', '', part).strip('\n')
        if part: m = re.match(r'\[(\w+)\]\n(.*?)\n---->\n(.*)$', part, re.S); yield m[1], m[2].replace('<tab>', '\t').replace('<cr>', '\r').replace('<bl>', ' ') + '\n', m[3] + '\n'


def main():
    a = sys.argv[1:]; bad = n = 0
    if a[0] == '--check':
        for start, text, want in texts(a[1]):
            n += 1
            try: got = layout(start, text)
            except Refused: got = 'refused\n'
            if got != want: bad += 1; print('---- wanted\n%s---- got\n%s' % (want, got))
            elif want != 'refused\n' and layout(start, got) != got: bad += 1; print('changes again:\n' + got)
        print('%d texts, %d wrong' % (n, bad)); return bad > 0
    if a[0] == '--pages':
        for f in sorted(glob.glob(os.path.join(HERE, '..', '*.md')) + glob.glob(os.path.join(HERE, '..', '..', 'cuprite', '*.md'))):
            for m in re.finditer(r'(?ms)^```(quartzite|cuprite|qzp|cupp)\n(.*?)^```', open(f, encoding='utf-8').read()):
                n += 1; start = {'quartzite': 'program', 'cuprite': 'board', 'cupp': 'part_file', 'qzp': 'fact_file'}[m[1]]
                if start == 'board' and re.match(r'\s*(//.*\s+)*facet', m[2]): start = 'part_file'
                try: new = layout(start, m[2])
                except Refused: print(os.path.basename(f), 'is not read'); continue
                for x, y in zip(m[2].split('\n'), new.split('\n')):
                    if x != y: bad += 1; print('%s\n  - %s\n  + %s' % (os.path.basename(f), x, y))
        print('%d blocks, %d lines changed' % (n, bad)); return 0
    for f in a: print(layout(START[os.path.splitext(f)[1]], open(f, encoding='utf-8', newline='').read()), end='')


if __name__ == '__main__': sys.exit(main())
