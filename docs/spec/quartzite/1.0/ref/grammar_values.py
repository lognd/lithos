#!/usr/bin/env python3
"""A second reader for values, types and statements, written by hand from the words of sections 2.2 to 2.6 of 02_grammar.md.

It takes nothing from the fence: it has its own signs, its own list of reserved words and one function for each level.

Usage: python3 -I grammar_values.py --compare N [--seed S] [--size T]   N random texts, half of them with one token or one blank
                                                changed: this reader and the grammar have to give the same verdict and the same
                                                brackets round each operation
       python3 -I grammar_values.py --value TEXT  the value with brackets round each operation, or `refused`
       [--page 02_grammar.md] for another page
"""
import argparse, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
RESERVED = '''let var static retained if match for while loop return break continue defer errdefer lock within try await not
none true false and or in implies orelse catch as else shared mut auto'''.split()
SIGNS = sorted('+|= -|= *|= +%= -%= |> !> +/- ..= .. -> => == != <= >= << >> ++ +| -| +% -% *| /_ /^ /~ += -= *='.split(), key=len, reverse=True)
STORES = '= += -= *= +|= -|= *|= +%= -%='.split()
LEVEL = {'sum': '+ - +| -| +% -%'.split(), 'product': '* / % /_ /^ /~ *|'.split()}


class Refused(Exception): pass


class Reader:
    def __init__(self, text): self.t, self.i = text, 0

    # -- signs, words, numbers --
    def skip(self):
        while True:
            while self.i < len(self.t) and self.t[self.i] in ' \t\r\n': self.i += 1
            if not self.t.startswith('//', self.i): return
            while self.i < len(self.t) and self.t[self.i] != '\n': self.i += 1

    def blank_at(self, i): return i > 0 and i <= len(self.t) and (self.t[i:i + 1] in (' ', '\t', '\r', '\n') or self.t.startswith('//', i))

    def sign(self):
        """The longest sign that stands here, read as nothing"""
        self.skip()
        return next((s for s in SIGNS if self.t.startswith(s, self.i)), self.t[self.i:self.i + 1])

    def word(self):
        self.skip(); j = self.i
        if not self.t[j:j + 1].isalpha() or not self.t[j].isascii(): return ''
        while j < len(self.t) and (self.t[j].isalnum() and self.t[j].isascii() or self.t[j] == '_'): j += 1
        return self.t[self.i:j]

    def take(self, s, touching=False):
        """The word or the single sign s, or a refusal"""
        if touching and self.i < len(self.t) and self.t[self.i] in ' \t\r\n/': raise Refused
        if s[0].isalpha():
            if self.word() != s: raise Refused
        else:
            self.skip()
            if not self.t.startswith(s, self.i) or s == '_' and re.match('[A-Za-z0-9_]', self.t[self.i + 1:self.i + 2]): raise Refused
        self.i += len(s); return s

    def if_there(self, s, touching=False):
        i = self.i
        try: return self.take(s, touching)
        except Refused: self.i = i; return ''

    def attempt_of(self, f, *a):
        i = self.i
        try: return f(*a)
        except Refused: self.i = i; return None

    def any_word(self):
        w = self.word()
        if not w: raise Refused
        self.i += len(w); return w

    def name(self, small=False):
        w = self.any_word()
        if w in RESERVED or small and not re.fullmatch('[a-z][a-z0-9_]*', w): raise Refused
        return w

    def big(self):
        w = self.any_word()
        if not re.fullmatch('[A-Z][A-Za-z0-9]*', w): raise Refused
        return w

    def between(self, signs):
        """An operator between two values: blanks on both sides or on neither"""
        i = self.i; s = self.sign(); k = self.i + len(s); before = self.t[self.i - 1:self.i] in (' ', '\t', '\r', '\n')
        if s not in signs or not s: self.i = i; return ''
        if before != self.blank_at(k): self.i = i; return ''
        if s in '<>' and not before: self.i = i; return ''
        self.i = k; return s

    def units(self):
        """What may stand in the brackets of a unit; no blanks"""
        out = ''
        while True:
            if self.t.startswith('(', self.i): self.i += 1; out += '(' + self.units(); out += self.near(')')
            elif self.t.startswith('%', self.i): out += self.near('%')
            elif self.t[self.i:self.i + 1] == '1' and self.t[self.i + 1:self.i + 2] != '': out += self.near('1')
            else:
                m = re.compile('[A-Za-z][A-Za-z0-9_]*').match(self.t, self.i)
                if not m: raise Refused
                self.i = m.end(); out += m.group()
            m = re.compile(r'\^-?[0-9]+|\^\([0-9]+/[0-9]+\)').match(self.t, self.i)
            if m: self.i = m.end(); out += m.group()
            if self.t[self.i:self.i + 1] not in ('*', '/') or self.t.startswith('//', self.i): return out
            out += self.t[self.i]; self.i += 1

    def near(self, s):
        if not self.t.startswith(s, self.i): raise Refused
        self.i += len(s); return s

    def in_brackets(self): return self.near('[') + self.units() + self.near(']')

    def unit_type(self):
        s = self.take('['); self.skip(); return s + self.units() + self.take(']')

    def digits(self, of='0123456789'):
        j = self.i
        while self.t[j:j + 1] and self.t[j] in of or j > self.i and self.t[j:j + 1] == '_' and self.t[j - 1] != '_' and self.t[j + 1:j + 2] and self.t[j + 1] in of: j += 1
        if j == self.i: raise Refused
        s = self.t[self.i:j]; self.i = j; return s

    def number(self):
        self.skip(); b = self.i; c = self.t[b:b + 1]
        if not c or c not in '0123456789': raise Refused
        if self.t.startswith('0x', b): self.i += 2; self.digits('0123456789abcdefABCDEF')
        elif re.match('0b[0-9]', self.t[b:b + 3]): self.i += 2; self.digits('01')
        else:
            whole = self.digits()
            if whole[0] == '0' and whole != '0' or self.t[b:b + 2] in ('0X',) or re.match('0B[0-9]', self.t[b:b + 3]): raise Refused
            if self.t[self.i:self.i + 1] == '.' and re.match('[0-9]', self.t[self.i + 1:self.i + 2]): self.i += 1; self.digits()
            m = re.compile('e[+-]?[0-9]+').match(self.t, self.i)
            if m: self.i = m.end()
            if self.t[self.i:self.i + 1] == '[': self.attempt_of(self.in_brackets)
            elif self.t[self.i:self.i + 1] == '%' or self.t[self.i:self.i + 1].isalpha():
                self.i += 1 if self.t[self.i] == '%' else len(self.word())
                if self.t[self.i:self.i + 1] == '^' or self.t[self.i:self.i + 1] == '/' and re.match('[A-Za-z(]', self.t[self.i + 1:self.i + 2]): raise Refused
        if re.match('[A-Za-z0-9_]', self.t[self.i:self.i + 1]): raise Refused
        return self.t[b:self.i]

    def here(self):
        """whether something more stands on this line"""
        rest = self.t[self.i:].split('\n')[0].strip(); return rest != '' and not rest.startswith('//')

    def escape(self, more):
        if self.t[self.i + 1:self.i + 2] in tuple('\\nrt' + more) or re.match('\\\\0(?![0-9])', self.t[self.i:self.i + 3]): self.i += 2
        elif re.match(r'\\x[0-9A-Fa-f]{2}', self.t[self.i:self.i + 4]): self.i += 4
        else: raise Refused

    def byte(self):
        self.skip(); b = self.i; self.near("'"); c = self.t[self.i:self.i + 1]
        if c == '\\': self.escape("'")
        elif c and ' ' <= c <= '~' and c != "'": self.i += 1
        else: raise Refused
        self.near("'"); return self.t[b:self.i]

    def text(self):
        self.skip(); b = self.i; self.near('"')
        while self.t[self.i:self.i + 1] != '"':
            c = self.t[self.i:self.i + 1]
            if c == '\\': self.escape('"{}')
            elif c == '{':
                self.i += 1; m = re.compile(r'([a-z][a-z0-9_]*)(\.[A-Za-z][A-Za-z0-9_]*)*').match(self.t, self.i)
                if not m or m.group(1) in RESERVED or re.match('[A-Za-z0-9_]', self.t[m.end():m.end() + 1]): raise Refused
                self.i = m.end()
                if self.t[self.i:self.i + 1] == ':':
                    self.i += 1; m = re.compile(r'\.[0-9]+').match(self.t, self.i)
                    if m: self.i = m.end()
                    if self.t[self.i:self.i + 1] == '[': self.in_brackets()
                    elif re.match('[%A-Za-z]', self.t[self.i:self.i + 1]): self.i += 1 if self.t[self.i] == '%' else len(self.word())
                    elif not m: raise Refused
                self.near('}')
            elif c == '}' or not ' ' <= c <= '~': raise Refused
            else: self.i += 1
        self.i += 1; return self.t[b:self.i]

    # -- values, the loosest level first --
    def join(self, parts): return parts[0] if len(parts) == 1 else '(' + ' '.join(parts) + ')'

    def value(self):
        w = self.word()
        if w == 'if': return self.if_value()
        if w == 'match':
            self.take('match'); s = 'match ' + self.logic() + self.take('{')
            return s + self.listed(lambda: self.cases() + self.take('=>') + (self.way_out() or self.value()), '}')
        return self.handled()

    def if_value(self):
        s = self.take('if') + self.logic() + self.branch() + self.take('else')
        return s + (self.if_value() if self.word() == 'if' else self.branch())

    def branch(self): return self.take('{') + (self.leave() if self.word() in ('return', 'break', 'continue') else self.value()) + self.take('}')

    def way_out(self):
        w = self.word()
        if w in ('break', 'continue'): return self.take(w)
        if w == 'return': return self.take(w) + ' ' + (self.here() and self.attempt_of(self.attempt) or '')
        return ''

    def handled(self):
        out = [self.attempt()]
        if self.word() in ('orelse', 'catch'):
            out.append(self.any_word())
            out.append(self.block() if self.sign() == '{' else self.way_out() or self.attempt())
        return self.join(out)

    def attempt(self):
        out = [w for w in ('try', 'await') if self.if_there(w)]
        out.append(self.chain())
        if self.if_there('within'): out += ['within', self.sum()]
        return self.join(out)

    def chain(self):
        out = [self.logic()]
        while True:
            s = self.between(('|>', '!>'))
            if not s: return self.join(out)
            out += [s, self.step()]

    def step(self):
        s = self.path()
        if self.sign() != '(': return s
        self.take('('); parts, places, named = [], 0, False
        while True:
            if self.if_there('$'): n, v = False, '$'; places += 1
            else: n, v = self.argument()
            if named and not n: raise Refused
            named = n; parts.append(v)
            if not self.if_there(','): break
            if places and self.sign() == ')': parts.append(''); break
        if places != 1: raise Refused
        return s + '(' + ','.join(parts) + self.take(')')

    def path(self):
        s = self.name()
        while True:
            i = self.i
            if self.sign() != '.': self.i = i; return s
            self.take('.'); s += '.' + self.any_word()

    def logic(self):
        out = [self.condition()]; w = self.word()
        while w in ('and', 'or') and self.if_there(w): out += [w, self.condition()]
        return self.join(out)

    def condition(self): return self.join([self.take('not'), self.comparison()]) if self.word() == 'not' else self.comparison()

    def comparison(self):
        i = self.i; out = [self.unary()]
        kind = self.between(('&', '|', '^', '<<', '>>'))
        if kind:
            out += [kind, self.unary()]
            while self.between((kind,)): out += [kind, self.unary()]
            return self.join(out)
        self.i = i; out = [self.band()]
        s = self.if_there('in') if self.word() == 'in' else self.between(('==', '!=', '<', '<=', '>', '>='))
        if s and s != 'in' and self.if_there('not'): return self.join(out + [s, self.join(['not', self.band()])])
        return self.join(out + [s, self.band()] if s else out)

    def band(self):
        out = [self.range()]
        if self.between(('+/-',)): out += ['+/-', self.sum()]
        return self.join(out)

    def range(self):
        out = [self.joined()]; s = self.between(('..', '..='))
        return self.join(out + [s, self.joined()] if s else out)

    def joined(self): return self.row(self.sum, ('++',))
    def sum(self): return self.row(self.product, LEVEL['sum'])
    def product(self): return self.row(self.unary, LEVEL['product'])

    def row(self, part, signs):
        out = [part()]
        while True:
            s = self.between(signs)
            if not s: return self.join(out)
            out += [s, part()]

    def unary(self):
        s = self.sign()[:1]
        if s in ('-', '~', '&') and self.sign() == s:
            self.take(s); two = s == '&' and re.match('mut(?![A-Za-z0-9_])', self.t[self.i:self.i + 4])
            if two: self.i += 3; return self.join(['&mut', self.postfix()])
            if self.blank_at(self.i) or self.sign()[:1] == s: raise Refused
            if s == '-' and re.match('[0-9]', self.t[self.i:self.i + 1]):
                i = self.i; self.number()
                if self.if_there('.') and self.word(): raise Refused
                self.i = i
            return self.join([s, self.postfix()])
        return self.postfix()

    def postfix(self):
        s = self.primary()
        while True:
            c = self.sign()
            if c == '.': self.take('.'); s += '.' + self.any_word()
            elif c == '(': s += self.args()
            elif c == '[': self.take('['); s += '[' + self.index() + self.take(']')
            else: return s

    def index(self):
        s = self.sign()
        if s in ('..', '..='): return self.take(s) + self.sum()
        v = self.comparison_of_bits()
        if v: return v
        v = self.sum()
        if self.if_there(':'): return v + ':' + self.sum()
        i = self.i; s = self.between(('..', '..=')); end = self.attempt_of(self.sum) if s else None
        if end: return v + s + end
        self.i = i
        return v + (self.take('..') if self.sign() == '..' else '')

    def comparison_of_bits(self):
        i = self.i; out = [self.unary()]; kind = self.between(('&', '|', '^', '<<', '>>'))
        if not kind: self.i = i; return ''
        out += [kind, self.unary()]
        while self.between((kind,)): out += [kind, self.unary()]
        return self.join(out)

    def argument(self):
        i = self.i; w = self.word()
        if w:
            self.i += len(w)
            if self.if_there(':'): return True, w + ':' + self.value()
            self.i = i
        return False, self.value()

    def args(self):
        out, named = self.take('('), False
        while self.sign() != ')':
            n, v = self.argument()
            if named and not n: raise Refused
            named = n; out += v
            if not self.if_there(','): break
            out += ','
        return out + self.take(')')

    def listed(self, entry, end):
        out = entry()
        while self.if_there(','):
            out += ','; self.skip()
            if self.t.startswith(end, self.i): break
            out += entry()
        return out + self.take(end)

    def primary(self):
        c = self.sign(); w = self.word()
        if c.isdigit(): return self.number()
        if c == '"': return self.text()
        if c == "'": return self.byte()
        if c == '(': self.take('('); return '(' + self.value() + self.take(')')
        if c == '[':
            t = self.attempt_of(lambda: self.unit_type() + self.type_args())
            if t: return t
            self.take('['); return '[' + (self.listed(self.value, ']') if self.sign() != ']' else self.take(']'))
        if c == '.':
            m = re.compile(r'\.[5-9][neo][12](?![A-Za-z0-9_])').match(self.t, self.i)
            if m: self.i = m.end(); return m.group()
            self.take('.'); return '.' + self.any_word()
        if w in ('true', 'false', 'none'): return self.take(w)
        s = self.name()
        if self.t[self.i:self.i + 1] == '<': s += self.attempt_of(self.type_args) or ''
        return s

    # -- types --
    def type(self):
        s = ''
        if self.if_there('&'):
            s = '&' + self.if_there('mut')
            i = self.i
            if self.if_there('[') and self.if_there(']'): s += '[]' + self.base()
            else: self.i = i; s += self.if_there('?') + self.base()
        else: s += self.if_there('shared') + self.if_there('?') + self.base()
        if self.if_there('+/-'): s += '+/-' + (self.if_there('auto') or self.number())
        if self.t[self.i:self.i + 1] == '!':
            self.i += 1; s += '!'
            if self.if_there('auto'): s += 'auto'
            elif self.if_there('('):
                s += '(' + self.path() + self.take('|') + self.path()
                while self.if_there('|'): s += '|' + self.path()
                s += self.take(')')
            else: s += self.path()
        return s

    def base(self):
        if self.sign() == '[':
            for way in (lambda: self.unit_type() + self.type_args(), self.array, self.unit_alone):
                s = self.attempt_of(way)
                if s: return s
            raise Refused
        s = self.path()
        if self.t[self.i:self.i + 1] == '<': s += self.attempt_of(self.type_args) or ''
        if self.t[self.i:self.i + 1] == '[': s += self.attempt_of(self.states) or ''
        return s

    def array(self): return self.take('[') + self.sum() + self.take(']') + self.if_there('?') + self.base()

    def unit_alone(self):
        s = self.unit_type(); self.skip()
        if self.t[self.i:self.i + 1] not in tuple(',;){}>='): raise Refused
        return s

    def type_args(self): return self.near('<') + self.listed(self.type_argument, '>')

    def type_argument(self):
        def named(): return self.any_word() + self.take(':') + self.edge()
        def a_type():
            s = self.type(); self.skip()
            if self.t[self.i:self.i + 1] not in (',', '>'): raise Refused
            return s
        def a_range():
            s = self.edge(); r = self.between(('..', '..='))
            if not r: raise Refused
            return s + r + self.edge()
        for way in (named, lambda: self.take('auto'), a_type, a_range, self.literal):
            s = self.attempt_of(way)
            if s: return s
        raise Refused

    def literal(self):
        c = self.sign()
        if c == "'": return self.byte()
        if c == '-':
            self.take('-')
            if not self.t[self.i:self.i + 1].isdigit(): raise Refused
            return '-' + self.number()
        return self.number()

    def edge(self): return self.path() if self.word() else self.literal()

    def set_of(self, one):
        s = one()
        while self.if_there('|'): s += '|' + one()
        return s

    def states(self):
        s = self.near('[') + self.state_set()
        if self.if_there('->'):
            s += '->' + (self.if_there('same') or self.state_set())
            while self.if_there(','):
                s += ','
                if self.sign() == ']': break
                s += self.take('on') + self.set_of(lambda: self.if_there('error') or self.if_there('none') or self.if_there('cancelled') or self.big())
                s += self.take('->') + (self.if_there('same') or self.state_set())
        return s + self.take(']')

    def state_set(self): return self.if_there('_') or self.set_of(self.big)

    # -- statements --
    def block(self):
        s = self.take('{')
        while self.sign() != '}': s += self.statement() + ' '
        return s + self.take('}')

    def end(self): return self.take(';')

    def leave(self):
        w = self.any_word()
        if w == 'return' and self.here() and self.sign() != ';': w += ' ' + self.value()
        return w + self.end()

    def cases(self):
        def case():
            c, w = self.sign(), self.word()
            if c == '_': return self.take('_')
            if w == 'none': return self.take('none')
            if w == 'error':
                self.take('error')
                if self.if_there('.'): return 'error.' + self.big()
                return 'error' + self.take('(') + self.name(True) + self.take(')')
            if w == 'ok':
                self.take('ok')
                return 'ok' + ('(' + self.name(True) + self.take(')') if self.if_there('(') else '')
            if c == '.': self.take('.'); return '.' + self.any_word()
            s = self.literal(); r = self.between(('..', '..='))
            return s + (r + self.literal() if r else '')
        return self.set_of(case)

    def mode_of_store(self):
        w = self.word()
        if w == 'sat': return self.take(w)
        if w == 'debounce':
            s = self.take(w) + self.take('(') + self.sum()
            if self.if_there(','): s += ',' + self.take('.') + self.any_word()
            return s + self.take(')')
        if w == 'hyst':
            s = self.take(w) + self.take('(') + self.take('on') + self.take(':') + self.comparison() + self.take(',') + self.take('off') + self.take(':') + self.comparison()
            if self.if_there(','): s += ',' + self.take('trip_within') + self.take(':') + self.sum()
            return s + self.take(')')
        return ''

    def attribute(self):
        s = self.take('#[')
        if self.word() == 'place': return s + self.take('place') + self.take('(') + self.name(True) + self.take(')') + self.take(']')
        s += self.take('allow') + self.take('(') + self.name(True) + self.take(',') + self.plain_text() + self.take(',') + self.take('expires') + self.take(':')
        self.skip(); m = re.compile('([0-9]{4})-(0[1-9]|1[0-2])(?:-([0-9]{2}))?(?![A-Za-z0-9_-])').match(self.t, self.i)
        if not m: raise Refused
        if m.group(3):
            year, month, day = map(int, m.groups()); leap = year % 4 == 0 and year % 100 != 0 or year % 400 == 0
            if not 1 <= day <= (31, 29 if leap else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)[month - 1]: raise Refused
        self.i = m.end(); return s + m.group() + self.take(')') + self.take(']')

    def plain_text(self):
        s = self.text()
        if s == '""' or re.search(r'(?<!\\)(\\\\)*\{', s): raise Refused
        return s

    def static(self):
        s = ''
        while self.sign() == '#': s += self.attribute()
        w = self.any_word()
        if w not in ('static', 'retained'): raise Refused
        s += w + ' ' + self.name(True) + self.take(':') + self.type() + ' ' + self.mode_of_store() + self.take('=')
        def moment(): return self.take('mode') + self.take('.') + self.name(True) + self.take('.') + self.take('entry') if self.word() else self.take('.') + self.name(True)
        def with_entries(): return self.chain() + self.take('on') + self.take('[') + self.listed(moment, ']') + self.take('->') + self.take('init')
        s += self.attempt_of(with_entries) or self.value()
        return s + self.end()

    def store(self):
        if self.if_there('_'): s = '_' + (self.between(('=',)) or self.take('a word that is never there'))
        else:
            s = self.name(True)
            while self.sign() in ('.', '['):
                if self.if_there('.'): s += '.' + self.any_word()
                else: s += self.take('[') + self.index() + self.take(']')
            op = self.between(STORES)
            if not op: raise Refused
            s += op
        return s + self.value() + self.end()

    def action(self):
        i = self.i; plain = self.attempt_of(self.postfix)
        if plain and self.if_there('commit'): return plain + ' commit ' + self.take('at') + ' ' + self.path() + self.end()
        self.i = i; return self.handled() + self.end()

    def bounded(self, s):
        if self.if_there('bound'): return s + 'bound ' + self.sum() + self.block() + ('orelse' + self.block() if self.if_there('orelse') else '')
        return s + self.block()

    def statement(self):
        w = self.word()
        if w == 'let':
            s = self.take(w) + ' '
            if self.if_there('('):
                def one(): return self.if_there('_') or self.name(True)
                s += '(' + one() + self.take(',') + self.listed(one, ')')
            else: s += self.name(True)
            return s + (':' + self.type() if self.if_there(':') else '') + self.take('=') + self.value() + self.end()
        if w == 'var':
            s = self.take(w) + ' ' + self.name(True)
            if self.if_there(':'): s += ':' + self.type() + ' ' + self.mode_of_store()
            return s + self.take('=') + self.value() + self.end()
        if w in ('static', 'retained') or self.sign() == '#': return self.static()
        if w == 'if':
            s = self.take(w) + self.logic() + self.block()
            while self.if_there('else'):
                if self.word() != 'if': return s + 'else' + self.block()
                s += 'else' + self.take('if') + self.logic() + self.block()
            return s
        if w == 'match':
            s = self.take(w) + self.logic() + self.take('{')
            return s + self.listed(lambda: self.cases() + self.take('=>') + (self.block() if self.sign() == '{' else self.way_out() or self.value()), '}')
        if w == 'for': return self.take(w) + (self.if_there('_') or self.name(True)) + self.take('in') + self.range() + self.block()
        if w == 'while': return self.bounded(self.take(w) + self.logic())
        if w == 'loop': return self.bounded(self.take(w))
        if w in ('return', 'break', 'continue'): return self.leave()
        if w in ('defer', 'errdefer'): return self.take(w) + (self.block() if self.sign() == '{' else self.action())
        if w == 'lock':
            s = self.take(w)
            if self.if_there('('):
                s += '(' + self.name(True) + self.take(',') + self.listed(lambda: self.name(True), ')')
            else: s += self.name(True)
            return s + ('budget' + self.sum() if self.if_there('budget') else '') + self.block()
        if w == 'within': return self.take(w) + self.sum() + self.block() + ('catch' + self.block() if self.if_there('catch') else '')
        if w == 'require':
            s = self.attempt_of(lambda: self.take(w) + ' ' + self.name(True) + self.take(':'))
            if s: return s + self.logic() + ('implies' + self.logic() if self.if_there('implies') else '') + self.end()
        s = self.attempt_of(self.store)
        return s or self.action()


def read(start, text):
    """The text with brackets round each operation, or None"""
    if re.search(r'\r(?!\n)|[^\t\n\r -~]', text): return None
    r = Reader(text)
    try: s = getattr(r, start)()
    except (Refused, RecursionError): return None
    r.skip()
    return re.sub(r'\s', '', s) if r.i == len(text) else None


def main():
    a = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    a.add_argument('--compare', type=int); a.add_argument('--seed', type=int, default=1); a.add_argument('--size', type=int, default=20)
    a.add_argument('--value'); a.add_argument('--page', default=os.path.join(HERE, '..', '02_grammar.md'))
    o = a.parse_args()
    if o.value is not None: print(read('value', o.value) or 'refused'); return 0
    sys.path.insert(0, HERE); import grammar_random as g
    rules = g.load(open(o.page, encoding='utf-8').read()); p = g.Parser(rules); rng = random.Random(o.seed); w = g.Writer(rules, p, rng, o.size)
    n = {True: 0, False: 0}; bad = 0
    pairs = [('expr', 'value'), ('type', 'type'), ('block', 'block'), ('logic', 'logic'), ('comparison', 'comparison')]
    while sum(n.values()) < o.compare:
        rule, mine = rng.choice(pairs); text = w.text(rule)[0]; k = rng.random()
        if k < .25: text = g.edited(text, rng)
        elif k < .5:
            places = [m.start() for m in re.finditer(r'\s+|(?=[^\sA-Za-z0-9])|(?<=[^\sA-Za-z0-9])', text)]
            if places: i = rng.choice(places); text = text[:i] + (text[i + 1:] if text[i:i + 1].isspace() and rng.random() < .6 else rng.choice([' ', '\n', ' //\n']) + text[i:])
        end, _ = p.reads(rule, text); yes = end is not None and g.TRIVIA.match(text, end).end() == len(text)
        theirs = re.sub(r'\s', '', p.brackets(p.tree(rule, 0))) if yes else None
        ours = read(mine, text); n[yes] += 1
        if (ours is None) == yes or yes and re.sub(r'//$', '', ours) != theirs:
            bad += 1
            if bad <= 8: print('%s: %r\n  grammar %s\n  by hand %s' % (rule, text[:400], theirs and theirs[:400], ours and ours[:400]))
    print('%d values, types and blocks accepted, %d refused by both, %d different' % (n[True], n[False], bad))
    return bad > 0


if __name__ == '__main__': sys.exit(main())
