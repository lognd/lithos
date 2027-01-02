#!/usr/bin/env python3
"""Makes every small change of every rule of 02_grammar.md, one at a time, and asks which of them no line of grammar_cases.txt sees.

Usage: python3 -I grammar_small.py [PART PARTS]      exit 1 when one is seen by no line and does not stand in SAME

A change: an alternative is taken out; `[a]` is never or always there; `a*` and `a+` are made one more or one fewer; a condition
`!a` or `&a` goes; `^a` may have blanks in front. SAME has those that change no verdict and no group, each with its reason.
"""
import os, re, signal, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g
NOTHING = ('seq', [])
SAME = {
    'EOF: without the condition `!/[\\s\\S]/`': 'the lines are read to their end in any case',
    'COUNT: without the condition `!/[A-Za-z0-9_]|\\.[0-9]/`': 'behind a count neither a word nor a point can stand',
    'primary: without `error`': '`error.Crc` is then read as a member, in the same group (2.8)'}


class Stuck(Exception): pass


def stuck(*_): raise Stuck


def shown(e):
    k, v = e
    if k in ('lit', 'ref'): return '"%s"' % v if k == 'lit' else v
    if k == 're': return '/%s/' % v.pattern
    if k in ('seq', 'alt'): return (' ' if k == 'seq' else ' | ').join('(' + shown(x) + ')' if x[0] == 'alt' else shown(x) for x in v)
    if k == 'opt': return '[' + shown(v) + ']'
    s = '(' + shown(v) + ')' if v[0] in ('seq', 'alt') else shown(v)
    return {'star': s + '*', 'plus': s + '+', 'not': '!' + s, 'and': '&' + s, 'tight': '^' + s}[k]


def changes(e):
    """(what is changed, the new expression)"""
    k, v = e
    if k in ('seq', 'alt'):
        if k == 'alt': yield from (('without `%s`' % shown(x), ('alt', v[:i] + v[i + 1:])) for i, x in enumerate(v))
        for i, x in enumerate(v): yield from ((how, (k, v[:i] + [y] + v[i + 1:])) for how, y in changes(x))
        return
    if k in ('lit', 're', 'ref'): return
    if k == 'opt': yield 'never `%s`' % shown(v), NOTHING; yield 'always `%s`' % shown(v), v
    elif k == 'star': yield 'at most one `%s`' % shown(v), ('opt', v); yield 'at least one `%s`' % shown(v), ('plus', v); yield 'none of `%s`' % shown(v), NOTHING
    elif k == 'plus': yield 'also none of `%s`' % shown(v), ('star', v); yield 'one `%s`' % shown(v), v
    elif k == 'tight': yield 'blanks in front of `%s`' % shown(v), v
    else: yield 'without the condition `%s`' % shown(e), NOTHING
    if k not in ('not', 'and'): yield from ((how, (k, y)) for how, y in changes(v))


def lines():
    start = want = None
    for line in open(os.path.join(HERE, 'grammar_cases.txt'), encoding='utf-8'):
        line = line.rstrip('\n'); m = re.match(r'\[(\w+): (\w+)\]$', line)
        if m: start, want = m.groups()
        elif line and line[0] in '+-=':
            text, _, group = line[2:].partition(' ==> ') if line[0] == '=' else (line[2:], '', '')
            yield start, want, line[0] != '-', text.encode().decode('unicode_escape') if want == 'bytes' else text, re.sub(r'\s', '', group)


def sees(rules, cases, order):
    """whether a line is read otherwise; a line that saw the last change of this rule is asked first"""
    p = g.Parser(rules)
    for c in order:
        start, want, yes, text, group = cases[c]
        try:
            end, _ = p.reads(start, text); ok = end is not None and g.TRIVIA.match(text, end).end() == len(text)
            if ok != yes or yes and want not in p.seen | {'bytes'} or group and re.sub(r'\s', '', p.brackets(p.tree(start, 0))) != group: return True
        except (RecursionError, StopIteration) as x:
            if yes: return True
    return False


def main():
    part, parts = map(int, sys.argv[1:3]) if len(sys.argv) > 2 else (0, 1)
    base = g.load(open(os.path.join(HERE, '..', '02_grammar.md'), encoding='utf-8').read()); cases = list(lines()); signal.signal(signal.SIGALRM, stuck)
    near = {}                                                        # the lines that reach a rule
    p = g.Parser(base)
    for i, (start, want, yes, text, group) in enumerate(cases):
        p.reads(start, text)
        for name in {k[0] for k in p.memo}: near.setdefault(name, []).append(i)
    todo = [(n, how, e) for n, r in base.items() for how, e in changes(r)]; new = []; same = 0
    for n, how, e in todo[part::parts]:
        signal.alarm(20)
        try: found = sees({**base, n: e}, cases, near.get(n, []))
        except Stuck: found = True
        signal.alarm(0)
        if not found:
            if n + ': ' + how in SAME: same += 1
            else: new.append(n + ': ' + how); print(new[-1], flush=True)
    print('%d small changes, %d looked at; %d change nothing and are listed; %d are seen by no line' % (len(todo), len(todo[part::parts]), same, len(new)))
    return bool(new)


if __name__ == '__main__': sys.exit(main())
