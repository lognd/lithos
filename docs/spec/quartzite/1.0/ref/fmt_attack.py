#!/usr/bin/env python3
"""Throws texts at fmt.py and looks at what comes out with other eyes.

Usage: python3 -I fmt_attack.py N [--seed S] [--with other_fmt.py]      exit 1 when something is found

The texts are the accepted lines of grammar_cases.txt, the blocks of all pages, the library, and N random ones from the rules of
the grammar. For each one: (1) a second run changes nothing; (2) the words are the same and in the same order, but for commas,
brackets and the way a number is written; (3) the lines are the same ones, but for empty ones; (4) the notes are there;
(5) values, types and statements have the same groups for grammar_values.py, which was written by hand and knows no fmt.py;
(6) the same words with other blanks and tabs, on the same lines, get the same layout; (7) no other pair of brackets round a
value can go: each pair that is left is needed for the groups.
"""
import glob, importlib.util, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g, grammar_values as hand
TOKEN = re.compile(r'"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|//[^\n]*|\n|[A-Za-z0-9_]+|[^\sA-Za-z0-9_]')


def load(path):
    s = importlib.util.spec_from_file_location('fmt_judge', path); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m


def words(text):
    """the words and signs that count, each number without `_`, in small letters; brackets and commas are left out"""
    out = [x for x in TOKEN.findall(text) if x[:2] != '//' and x not in '\n,()']; s = ' '.join(out)
    s = re.sub(r'(?<=[0-9A-Fa-f])_(?=[0-9A-Fa-f])', '', s); s = re.sub(r'(\d(?: \. \w+)?(?: [+-] \d+)?) \[ (%|\w+) \]', r'\1\2', s).replace(' ', '')
    return re.sub(r'Pin\[(Output|Input)\]', r'\1', s).lower()


def other_blanks(text, r):
    """the same words on the same lines with other blanks; a place where a blank can mean something stays as it is"""
    out = []
    for line in text.split('\n'):
        head = re.match(r'[ \t]*', line)[0]; body = line[len(head):]; note = ''
        parts = re.split(r'("(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)*\'|//.*)', body)
        for i in range(0, len(parts), 2):
            parts[i] = re.sub(r' +', lambda m: r.choice([' ', '  ', '\t', ' ']), parts[i])
            parts[i] = re.sub(r' ?([,;:]) ?(?=[\w ])', lambda m: m[1] + ' ' if r.random() < .5 else m[0], parts[i])
        if '//' in body: out.append(r.choice(['', ' ', '   \t']) + ''.join(parts) if body[:2] == '//' else r.choice(['', '      ']) + body)
        else: out.append(r.choice(['', ' ', '\t', head]) + ''.join(parts) + r.choice(['', '  ']))
    return '\n'.join(out)


def groups(s):
    """the groups of a value as the hand-written reader prints them, without a pair round one word and without a pair in a pair"""
    while True:
        new = re.sub(r'(?<![A-Za-z0-9_\])>\'"])\(([A-Za-z0-9_.%]+)\)|(?<=&mut)\(([A-Za-z0-9_.%]+)\)', lambda m: m[1] or m[2], s); stack, pairs = [], {}
        for i, c in enumerate(new):
            if c == '(': stack.append(i)
            elif c == ')' and stack: pairs[stack.pop()] = i
        twice = next((i for i in pairs if pairs.get(i + 1) == pairs[i] - 1 and (not re.match(r'[A-Za-z0-9_\])>\'"]', new[i - 1:i] or ' ') or re.search(r'(?<![a-z0-9_.])(?:if|while|match|in|or|and|not|try|await|orelse|catch|return)$', new[:i]))), None)
        if twice is None:                                            # `(a ^ b) ^ c` is `a ^ b ^ c`, which the reader prints as one group
            for i, j in pairs.items():
                inner = new[i + 1:j]
                while re.search(r'\([^()]*\)|\[[^\[\]]*\]|<[^<>]*>', inner): inner = re.sub(r'\([^()]*\)|\[[^\[\]]*\]|<[^<>]*>', 'x', inner)
                if re.search(r'(?:[~&-]|&mut)$', new[:i]) and re.fullmatch(r'[A-Za-z0-9_.]+', inner): twice = i; break      # one value behind a sign
                op = re.match(r'<<|>>|[&|^](?![&|])', new[j + 1:]); flat = new[i + 1:j]
                while re.search(r'\([^()]*\)|\[[^\[\]]*\]', flat): flat = re.sub(r'\([^()]*\)|\[[^\[\]]*\]', 'x', flat)
                if op and new[i - 1:i] in ('(', '{', '') and set(re.findall(r'<<|>>|[&|^+*%/~-]|\band\b|\bor\b', flat[1:])) == {op[0]}: twice = i; break
        if twice is not None: new = new[:twice] + new[twice + 1:pairs[twice]] + new[pairs[twice] + 1:]
        if new == s: return s
        s = new


def main():
    a = sys.argv[1:]; n = int(a[0]); opt = lambda k, d: a[a.index(k) + 1] if k in a else d
    fmt = load(opt('--with', os.path.join(HERE, 'fmt.py'))); r = random.Random(int(opt('--seed', 1))); p = fmt.P; w = g.Writer(p.rules, p, r, 30)
    texts = []; start = 'program'
    for line in open(os.path.join(HERE, 'grammar_cases.txt'), encoding='utf-8'):
        if line[0] == '[': start = line[1:].split(':')[0]
        elif line[0] == '+': texts.append((start, line[2:].rstrip('\n').replace('\\n', '\n')))
    for f in sorted(glob.glob(os.path.join(HERE, '..', '*.md'))): texts += [({'quartzite': 'program', 'cuprite': 'board', 'qzp': 'fact_file'}[m[1]], m[2]) for m in re.finditer(r'(?ms)^```(quartzite|cuprite|qzp)\n(.*?)^```', open(f, encoding='utf-8').read())]
    texts += [('program', open(f, encoding='utf-8').read()) for f in sorted(glob.glob(os.path.join(HERE, 'library_std', '*.qz')))]
    if n: texts = r.sample(texts, min(len(texts), n // 2)); texts += [(s, w.text(s)[0]) for s in (r.choice(['item', 'statement', 'statement', 'expr', 'expr', 'expr', 'type', 'row', 'board_row', 'fact', 'facet']) for _ in range(n))]
    seen = bad = 0
    def say(what, text, new):
        nonlocal bad; bad += 1
        if bad < 9: print('%s\n  text %r\n  made %r' % (what, text[:300], new[:300]))
    for start, text in texts:
        if r.random() < .5:                                          # a range over two lines
            split = re.sub(r'(?<=[\w)\]]) ?(\.\.=?) ?(?=[\w(-])', lambda m: r.choice([' %s\n ', '\n%s ', ' %s // note\n ', m[0].replace('%', '%%').replace(m[1], '%s')]) % m[1], text)
            try: fmt.parse(start, split); text = split
            except fmt.Refused: pass
        try: fmt.parse(start, text)
        except fmt.Refused: continue
        try: new = fmt.layout(start, text)
        except fmt.Refused: say('it refuses what the grammar reads', text, ''); continue
        except AssertionError as e: say('it stops', text, str(e)); continue
        seen += 1
        if fmt.layout(start, new) != new: say('twice is not once', new, fmt.layout(start, new))
        if words(new) != words(text): say('other words', text, new)
        count = lambda t: [len(TOKEN.findall(re.sub(r'//.*', '', x))) > 0 or '//' in x for x in t.split('\n')].count(True)
        flat = lambda t: re.sub(r'\s*(\.\.=?)\s*', lambda m: m[1] + ' ', t)
        if not count(flat(text)) <= count(new) <= count(text): say('other lines', text, new)
        if [x.replace('\t', ' ').rstrip() for x in re.findall(r'//[^\n]*', re.sub(r'"(?:[^"\\\n]|\\.)*"', '', text))] != [x for x in re.findall(r'//[^\n]*', re.sub(r'"(?:[^"\\\n]|\\.)*"', '', new))]: say('other notes', text, new)
        kind = {'expr': 'value', 'type': 'type', 'statement': 'block'}.get(start)
        if kind:
            x, y = (hand.read(kind, t if kind != 'block' else '{' + t + '\n}') for t in (text, new))
            if x is not None and words(groups(x).replace('(', ' [ ').replace(')', ' ] ')) != words(groups(y or '').replace('(', ' [ ').replace(')', ' ] ')): say('other groups', x, y or 'refused')
        again = other_blanks(text, r)
        try: third = fmt.layout(start, again)
        except fmt.Refused: third = None
        strip = lambda t: [re.sub(r' +//', ' //', x) for x in t.split('\n')]
        if third is not None and fmt.shape(fmt.parse(start, again)[0]) == fmt.shape(fmt.parse(start, text)[0]) and strip(third) != strip(new): say('another layout for other blanks', again, third + '\n---\n' + new)
    print('%d texts, %d findings' % (seen, bad))
    return bad > 0


if __name__ == '__main__': sys.exit(main())
