#!/usr/bin/env python3
"""Random lines of C: what they do in C, and what the line of the fix does that spellings.py offers for them.

Usage: python3 -I spellings_c.py N [--seed S] [--with other.tsv]     exit 1 when an offered line is accepted and does something else
The C side is computed here, as C11 says for an `int` of 32 bits: `a b c n` are of that type, `d e` are `uint32_t` and often near
their greatest value, `u` is a `uint8_t`; a number may end with `u`. A line whose value C leaves open is not counted. The other
side is run by spellings_run.py. Also compared: a declaration with a narrow type, a loop with a counter, a chain of casts.
"""
import collections, random, sys
from fractions import Fraction as F
import os
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import spellings as sp, spellings_run as qeval


CAST = {'uint8_t': 'u8', 'uint16_t': 'u16', 'int8_t': 'i8', 'int16_t': 'i16', 'int': 'i32', 'uint32_t': 'u32'}
P = {'?:': 1, '||': 2, '&&': 3, '|': 4, '^': 5, '&': 6, '==': 7, '!=': 7, '<': 8, '<=': 8, '>': 8, '>=': 8, '<<': 9, '>>': 9, '+': 10, '-': 10, '*': 11, '/': 11, '%': 11, 'un': 12}


def E(r, d):                                           # a number
    k = r.random()
    if d <= 0 or k < .3: return ('v', r.choice('abcnabcndeu')) if r.random() < .7 else ('k', r.choice([r.randint(0, 9)] * 9 + [U(r.randint(0, 9))]))
    if k < .62: return (r.choice(['+', '-', '*', '%', '/', '+', '-', '*']), E(r, d - 1), E(r, d - 1))
    if k < .72: return (r.choice(['&', '|', '^', '<<', '>>']), E(r, d - 1), E(r, 0))
    if k < .86: return ('cast', r.choice(list(CAST)), E(r, d - 1))
    if k < .91: return ('neg', E(r, d - 1))
    if k < .93: return ('~', E(r, d - 1))
    return ('?:', B(r, d - 1), E(r, d - 1), E(r, d - 1))


def B(r, d):                                           # a truth value
    k = r.random()
    if d <= 0 or k < .25: return ('v', r.choice('pq'))
    if k < .5: return (r.choice(['==', '!=', '<', '<=', '>', '>=']), E(r, d - 1), E(r, d - 1))
    if k < .7: return (r.choice(['&&', '||']), B(r, d - 1), B(r, d - 1))
    if k < .92: return ('!', B(r, d - 1))
    return ('==', B(r, d - 1), B(r, d - 1))


def show(e, r, need=0):
    k = e[0]
    if k == 'v': s, p = e[1], 99
    elif k == 'k': s, p = '%d%s' % (e[1], 'u' * isinstance(e[1], U)), 99
    elif k == 'cast': s, p = '(%s)%s' % (e[1], show(e[2], r, 12)), 12
    elif k == 'neg':
        t = show(e[1], r, 12); s, p = '-' + ('(%s)' % t if t[0] == '-' else t), 12
    elif k == '~': s, p = '~' + show(e[1], r, 12), 12
    elif k == '!': s, p = '!' + show(e[1], r, 12), 12
    elif k == '?:': s, p = '%s ? %s : %s' % (show(e[1], r, 2), show(e[2], r, 1), show(e[3], r, 1)), 1
    else: p = P[k]; s = '%s %s %s' % (show(e[1], r, p), k, show(e[2], r, p + 1))
    return '(%s)' % s if p < need or (p < 90 and r.random() < .06) else s


class Skip(Exception): pass
class U(int): """a value of the type `unsigned int`"""


def both(a, b):
    """the two sides of an operator as C makes them one type"""
    return (U(int(a) % 2**32), U(int(b) % 2**32), True) if isinstance(a, U) or isinstance(b, U) else (int(a), int(b), False)


def val(e, v):
    k = e[0]
    if k == 'v': return v[e[1]]
    if k == 'k': return e[1]
    if k == 'cast': x = qeval.wrap(int(val(e[2], v)), CAST[e[1]]); return U(x) if e[1] == 'uint32_t' else x
    if k == '!': return not val(e[1], v)
    if k == '?:':
        c, x, y = val(e[1], v), val(e[2], v), val(e[3], v); un = isinstance(x, U) or isinstance(y, U); x = x if c else y
        return U(int(x) % 2**32) if un else x
    if k == '&&': return bool(val(e[1], v) and val(e[2], v))
    if k == '||': return bool(val(e[1], v) or val(e[2], v))
    a = val(e[1], v)
    if k in ('neg', '~'): x = -int(a) if k == 'neg' else ~int(a); return U(x % 2**32) if isinstance(a, U) else x
    b = val(e[2], v); un = isinstance(a, U)
    if k in ('<<', '>>'):
        if not 0 <= b < 20 or k == '<<' and a < 0: raise Skip
        x = int(a) << int(b) if k == '<<' else int(a) >> int(b)
    else:
        a, b, un = both(a, b); a, b = int(a), int(b)
        if k in ('/', '%') and b == 0: raise Skip
        x = {'+': lambda: a + b, '-': lambda: a - b, '*': lambda: a * b, '&': lambda: a & b, '|': lambda: a | b, '^': lambda: a ^ b,
             '/': lambda: abs(a) // abs(b) * (1 if (a >= 0) == (b > 0) else -1), '%': lambda: abs(a) % abs(b) * (1 if a >= 0 else -1),
             '==': lambda: a == b, '!=': lambda: a != b, '<': lambda: a < b, '<=': lambda: a <= b, '>': lambda: a > b, '>=': lambda: a >= b}[k]()
        if isinstance(x, bool): return x
    if un: return U(x % 2**32)
    if abs(x) > 2**31 - 1: raise Skip
    return x


def S(r):
    k = r.random()
    if k < .3: return ('n =', E(r, 2))
    if k < .55: return (r.choice(['n /=', 'n %=', 'n |=', 'n &=', 'n ^=', 'n <<=', 'n >>=', 'n /=', 'n %=']), E(r, 2))
    if k < .6: return (r.choice(['n++', 'n--', '++n', '--n']),)
    if k < .75: return ('p =', B(r, 2))
    if k < .9: return ('if', B(r, 2), S(r), r.random() < .5)
    if k < .93: return ('ifset', E(r, 1))
    if k < .97: return ('for', r.choice(['int', 'uint8_t', 'byte']), r.randint(-2, 3), r.choice(['<', '<=']), r.choice([r.randint(0, 6), 'b']), ('n =', ('+', ('v', 'n'), ('*', ('v', 'i'), E(r, 0)))))
    return ('decl', r.choice(list(CAST)), E(r, 2))


def text(s, r):
    if s[0] == 'if':
        t = text(s[2], r)
        return 'if (%s) { %s }' % (show(s[1], r), t) if s[3] or s[2][0] in ('if', 'ifset') else 'if (%s) %s' % (show(s[1], r), t)
    if s[0] == 'ifset': return 'if (n = %s) { m = 1; }' % show(s[1], r)
    if s[0] == 'for': return 'for (%s i = %s; i %s %s; i++) { %s }' % (*s[1:5], text(s[5], r))
    if s[0] == 'decl': return '%s m = %s;' % (s[1], show(s[2], r))
    if len(s) == 1: return s[0] + ';'
    return '%s %s;' % (s[0], show(s[1], r))


def do(s, v):
    if s[0] == 'if':
        if val(s[1], v): do(s[2], v)
    elif s[0] == 'ifset':
        v['n'] = val(s[1], v)
        if v['n']: v['m'] = 1
    elif s[0] == 'for':
        v['i'] = s[2]
        if s[2] < 0 and s[1] != 'int': raise Skip
        while v['i'] < (v['b'] if s[4] == 'b' else s[4]) + (s[3] == '<='): do(s[5], v); v['i'] += 1
        del v['i']
    elif s[0] == 'decl': v['m'] = qeval.wrap(val(s[2], v), CAST[s[1]])
    elif s[0] in ('n =', 'p ='): v[s[0][0]] = val(s[1], v)
    elif len(s) == 1: v['n'] += 1 if '+' in s[0] else -1
    else: v['n'] = val((s[0][2:-1], ('k', v['n']), s[1]), v)
    for k in 'nm':                                                 # both are an `int`
        if isinstance(v[k], U): v[k] = qeval.wrap(int(v[k]), 'i32')


def main():
    a = sys.argv[1:]; opt = lambda k, d: a[a.index(k) + 1] if k in a else d
    r = random.Random(int(opt('--seed', 1))); rows = sp.table(opt('--with', os.path.join(HERE, 'spellings.tsv'))); c = collections.Counter(); bad = 0
    stops = lambda start, t: (lambda ok, far: None if ok else far)(*qeval.reads(start, t))
    for _ in range(int(a[0])):
        s = S(r); t = text(s, r); far = stops('statement', t)
        if not sp.answer(rows, t, far): c['no row: read as it is' if far is None else 'no row: refused'] += 1; continue
        new = sp.offered(rows, stops, 'statement', t)
        if new is None: c['an example'] += 1; continue
        same = other = refused = 0
        for _ in range(12):
            v = {**{k: r.randint(-9, 9) for k in 'abc'}, 'n': r.choice([r.randint(0, 60), r.randint(-99, 60)]), 'm': 0, **{k: U(r.choice([r.randint(0, 9), 2**32 - r.randint(1, 9), r.randint(0, 300)])) for k in 'de'}, 'u': r.randint(0, 255), 'p': r.random() < .5, 'q': r.random() < .5}; w = dict(v)
            try: do(s, w)
            except Skip: continue
            try: got = qeval.run(new, {k: F(int(x)) if not isinstance(x, bool) else x for k, x in v.items()})[0]
            except qeval.TypeRefused: refused += 1; continue
            except qeval.NoValue: c['no value here'] += 1; continue
            if any(not isinstance(got[k], bool) and abs(got[k]) > 2**31 - 1 for k in 'nm'): refused += 1; continue      # no `i32` holds it
            if all(got[k] == w[k] for k in 'nmp'): same += 1
            else: other += 1; seen = v, w, got
        c['DOES SOMETHING ELSE' if other else 'the same' if same else 'refused by a type' if refused else 'no value'] += 1
        if other:
            bad += 1
            if bad < 6: print('C      %s\noffered %s\nwith %s: C %s, offered %s' % (t, new, *({k: str(x if isinstance(x, bool) else int(x)) for k, x in z.items()} for z in seen)))
    print(', '.join('%s %d' % x for x in sorted(c.items())))
    return bad > 0


if __name__ == '__main__': sys.exit(main())
