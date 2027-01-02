#!/usr/bin/env python3
"""A small machine for statements and values, on the tree of the grammar of 02_grammar.md: exact numbers and truth values, no
range of a type. `TypeRefused` where page 3 refuses a line whatever its values are. `spellings_c.py` uses it.

Usage: python3 -I spellings_run.py 'n = n + 1;' n=3      what the names are behind the line
"""
import os, re, sys
from fractions import Fraction as F
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import grammar_random as g
P = g.Parser(g.load(open(os.path.join(HERE, '..', '02_grammar.md'), encoding='utf-8').read()))


def reads(start, text):
    end, far = P.reads(start, text)
    return (end is not None and g.TRIVIA.match(text, end).end() == len(text)), far


class Node:
    def __init__(self, t, text):
        self.name, self.a, self.b, kids = t
        self.a = g.TRIVIA.match(text, self.a).end() if self.a < len(text) else self.a
        self.text = text[self.a:self.b] if self.b is not None else ''
        self.kids = [Node(k, text) for k in kids if k[2] is not None]

    def find(self, *names):
        for k in self.kids:
            if k.name in names: yield k
            else: yield from k.find(*names)

    def words(self): return [k.text for k in self.kids if not k.name]


def tree(start, text):
    ok, far = reads(start, text)
    if not ok: return None
    return Node(P.tree(start, 0), text)


class TypeRefused(Exception): pass
class NoValue(Exception): pass


BITS = {'u8': (0, 255), 'u16': (0, 65535), 'u32': (0, 2**32 - 1), 'i8': (-128, 127), 'i16': (-32768, 32767), 'i32': (-2**31, 2**31 - 1), 'u64': (0, 2**64 - 1), 'i64': (-2**63, 2**63 - 1)}


def wrap(v, t):
    lo, hi = BITS[t]; return (v - lo) % (hi - lo + 1) + lo


def num(v):
    if isinstance(v, bool): raise TypeRefused('a truth value as a number')
    return v


def tru(v):
    if not isinstance(v, bool): raise TypeRefused('a number as a truth value')
    return v


def whole(v):
    v = num(v)
    if F(v).denominator != 1: raise TypeRefused('R25009')
    return int(v)


class Machine:
    def __init__(self, env, calls=None): self.env, self.calls, self.log = dict(env), calls or {}, []

    # ---- values ----
    def value(self, n):
        k = n.kids; m = getattr(self, 'v_' + n.name, None)
        if m: return m(n)
        if len(k) == 1 and k[0].name: return self.value(k[0])
        raise NoValue(n.name + ': ' + n.text)

    def fold(self, n, op):
        k = n.kids; v = self.value(k[0]); i = 1
        while i < len(k):
            v = op(k[i].text, v, k[i + 1]); i += 2
        return v

    def v_expr(self, n): return self.value(n.kids[0])
    def v_handled(self, n):
        if len(n.kids) != 1: raise NoValue('orelse')
        return self.value(n.kids[0])
    v_attempt = v_handled
    v_chain = v_handled

    def v_logic(self, n):
        k = n.kids
        if len(k) == 1: return self.value(k[0])
        v = tru(self.value(k[0]))
        for i in range(1, len(k), 2):
            w = k[i].text
            if w == 'and': v = v and tru(self.value(k[i + 1]))
            else: v = v or tru(self.value(k[i + 1]))
        return v

    def v_condition(self, n):
        k = n.kids
        if k[0].text == 'not' and not k[0].name: return not tru(self.value(k[1]))
        return self.value(k[0])

    v_operand = v_condition

    def v_comparison(self, n):
        k = n.kids
        if len(k) == 1: return self.value(k[0])
        a, op, b = self.value(k[0]), k[1].text, self.value(k[2])
        if isinstance(a, bool) != isinstance(b, bool): raise TypeRefused('R25301')
        if isinstance(a, bool) and op not in ('==', '!='): raise TypeRefused('R25301')
        return {'==': a == b, '!=': a != b, '<': a < b, '<=': a <= b, '>': a > b, '>=': a >= b}[op]

    def v_bits(self, n):
        def op(o, a, right):
            b = self.value(right)
            if isinstance(a, bool) or isinstance(b, bool): raise TypeRefused('Q25208')
            a, b = whole(a), whole(b)
            if o == '<<':
                if b < 0: raise NoValue('shift')
                return a << b
            if o == '>>':
                if b < 0: raise NoValue('shift')
                return a >> b
            if a < 0 or b < 0: raise NoValue('a negative operand of a bit operator')
            return {'&': a & b, '|': a | b, '^': a ^ b}[o]
        if len(n.kids) == 1: return self.value(n.kids[0])
        return self.fold(n, op)

    v_band = v_range = v_joined = lambda self, n: self.value(n.kids[0]) if len(n.kids) == 1 else (_ for _ in ()).throw(NoValue(n.name))

    def v_sum(self, n):
        def op(o, a, right):
            b = num(self.value(right)); a = num(a)
            if o == '+': return a + b
            if o == '-': return a - b
            raise NoValue(o)
        if len(n.kids) == 1: return self.value(n.kids[0])
        return self.fold(n, op)

    def v_product(self, n):
        def op(o, a, right):
            b = num(self.value(right)); a = num(a)
            if o == '*': return a * b
            if b == 0: raise NoValue('division by zero')
            if o == '/': return F(a) / b
            if o == '/_': return (F(a) / b).__floor__()
            if o == '%':
                if b < 0: raise NoValue('divisor below zero')
                return a - b * (F(a) / b).__floor__()
            raise NoValue(o)
        if len(n.kids) == 1: return self.value(n.kids[0])
        return self.fold(n, op)

    def v_unary(self, n):
        k = n.kids
        if len(k) == 1: return self.value(k[0])
        v = self.value(k[1])
        if k[0].text == '-': return -num(v)
        if k[0].text == '~':
            if isinstance(v, bool): raise TypeRefused('Q25208')
            return ~whole(v) & 255
        raise NoValue(k[0].text)

    def v_postfix(self, n):
        k = n.kids; base = k[0]
        if len(k) >= 2 and k[1].name == 'args' and base.text in self.calls:
            self.log.append(base.text); return self.calls[base.text]
        v = self.value(base); i = 1
        while i < len(k):
            if k[i].text == '.' and k[i + 1].text == 'to':
                a = [re.sub(r'\s', '', x.text) for x in k[i + 2].find('plain_arg')]
                if a[0] not in BITS: raise NoValue(a[0])
                v = whole(v); v = wrap(v, a[0]) if '.wrap' in a[1:] else v; i += 3
            elif k[i].text == '.':
                v = self.env[(base.text, k[i + 1].text)]; i += 2
            else: raise NoValue(n.text)
        return v

    def v_primary(self, n):
        t = n.text
        if t.startswith('('): return self.value([k for k in n.kids if k.name == 'expr'][0])
        if t in ('true', 'false'): return t == 'true'
        if re.match(r'0x', t): return int(t.replace('_', ''), 16)
        if re.match(r'\d', t):
            if not re.fullmatch(r'[\d_.]+', t): raise NoValue(t)
            return F(t.replace('_', ''))
        if t in self.env: return self.env[t]
        if any((t, x[1]) in self.env for x in self.env if isinstance(x, tuple)): return None
        raise NoValue(t)

    def v_if_value(self, n):
        k = [x for x in n.kids if x.name]
        return self.value(k[1]) if tru(self.value(k[0])) else self.value(k[2])

    def v_branch(self, n): return self.value([k for k in n.kids if k.name == 'expr'][0])

    # ---- statements ----
    def run(self, n):
        for k in n.kids:
            if k.name == 'statement': self.statement(k.kids[0])
            elif k.name in ('block',): self.run(k)

    def statement(self, n):
        w = n.words()
        if n.name in ('let', 'var', 'static'):
            e = [k for k in n.kids if k.name == 'expr'][0]; self.env[w[1]] = self.value(e)
            of = [k.text for k in n.kids if k.name == 'type']
            if of and of[0] in BITS and not BITS[of[0]][0] <= num(self.env[w[1]]) <= BITS[of[0]][1]: raise TypeRefused('R25001')
        elif n.name == 'store':
            e = self.value([k for k in n.kids if k.name == 'expr'][0]); op = [x for x in w if x.endswith('=')][0]; x = w[0]
            old = self.env[x]
            if op == '=':
                if isinstance(old, bool) != isinstance(e, bool): raise TypeRefused('R25301')
                self.env[x] = e
            else:
                a, b = num(old), num(e)
                v = {'+': a + b, '-': a - b, '*': a * b}[op[0]]
                self.env[x] = wrap(int(v), self.env.get('type of ' + x, 'i32')) if '%' in op else v
            if not isinstance(self.env[x], bool): whole(self.env[x])
        elif n.name == 'if':
            ks = [k for k in n.kids if k.name]; i = 0
            while i < len(ks):
                if ks[i].name == 'logic':
                    if tru(self.value(ks[i])): self.run(ks[i + 1]); return
                    i += 2
                else: self.run(ks[i]); return
        elif n.name == 'for':
            e = [k for k in n.kids if k.name == 'range'][0]; op = [k.text for k in e.kids if not k.name or k.name == 'RANGE']; a, b = (int(num(self.value(k))) for k in e.kids if k.name not in ('', 'RANGE') and k.text not in op)
            for x in range(a, b + (op[0] == '..=')): self.env[n.words()[1]] = x; self.run([k for k in n.kids if k.name == 'block'][0])
            self.env.pop(n.words()[1], None)
        elif n.name == 'action':
            t = n.text.rstrip(';').strip(); self.log.append(re.sub(r'\s+', '', t))
        else: raise NoValue(n.name)


def run(text, env, calls=None):
    t = tree('block', '{' + text + '}')
    if t is None: return None
    m = Machine(env, calls); m.run(t)
    return {k: v for k, v in m.env.items() if not isinstance(k, tuple)}, m.log


if __name__ == '__main__':
    print(run(sys.argv[1], {k: {'true': True, 'false': False}.get(v) if v in ('true', 'false') else F(v) for k, v in (x.split('=') for x in sys.argv[2:])}))
