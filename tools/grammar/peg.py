#!/usr/bin/env python3
"""Scannerless PEG loader, closure check and packrat matcher for handoff/lithos/03_syntax/grammar.ebnf.md (D_shared 9.2).
No dependencies; Python 3.8+; run under python3 -I."""
import re, sys
sys.setrecursionlimit(1000000)

TOK = re.compile(r'''\s*(?:
  (?P<cmt>//[^\n]*) |
  (?P<str>"(?:[^"\\]|\\.)*") |
  (?P<re>/(?!/)(?:[^/\\\n]|\\.)+/) |
  (?P<tab><[A-Z][A-Z0-9_]*>) |
  (?P<def>:=) |
  (?P<name>[A-Za-z_][A-Za-z0-9_]*) |
  (?P<op>[\[\]()*+?!&^|])
)''', re.X)

def peg_block(md):
    m = re.search(r'```peg\n(.*?)\n```', md, re.S)
    if not m: raise ValueError('no ```peg block')
    return m.group(1)

def tokenize(src):
    out = []; i = 0
    while i < len(src):
        m = TOK.match(src, i)
        if not m or m.end() == i:
            if src[i:].strip() == '': break
            raise ValueError('bad grammar text near ' + repr(src[i:i + 30]))
        i = m.end(); k = m.lastgroup
        if k == 'cmt': continue
        out.append((k, m.group(k)))
    return out

REFUSE_NOTE = re.compile(r'^(refuse_[a-z_]+)\s*:=.*?//\s*(.*)$', re.M)
def refusal_codes(md):
    """rule name -> the note of each refusal production: its code and slug, or `near<TABLE>: ..` (grammar.ebnf.md Refusals)."""
    return {m.group(1): m.group(2).strip() for m in REFUSE_NOTE.finditer(peg_block(md))}

def load(md):
    """returns dict name -> AST; AST nodes: ('alt',[..]) ('seq',[..]) ('star',e) ('plus',e) ('opt',e) ('not',e) ('and',e) ('tight',e)
    ('str',s) ('re',compiled) ('tab',NAME) ('ref',name)"""
    src = peg_block(md); rules = {}; order = []
    chunks = []; cur = None
    for line in src.split('\n'):
        m = re.match(r'^([A-Za-z_][A-Za-z0-9_]*)\s*:=(.*)$', line)
        if m:
            cur = [m.group(1), m.group(2)]; chunks.append(cur)
        elif cur is not None and (line.startswith((' ', '\t')) or line.strip() == ''):
            cur[1] += '\n' + line
        elif line.strip().startswith('//') or line.strip() == '':
            continue
        else:
            raise ValueError('line outside a rule: ' + line)
    for name, body in chunks:
        toks = tokenize(body); pos = [0]
        def peek(): return toks[pos[0]] if pos[0] < len(toks) else (None, None)
        def take(): t = toks[pos[0]]; pos[0] += 1; return t
        def alt():
            xs = [seq()]
            while peek() == ('op', '|'):
                take(); xs.append(seq())
            return xs[0] if len(xs) == 1 else ('alt', xs)
        def seq():
            xs = []
            while True:
                k, v = peek()
                if k is None or (k == 'op' and v in '|)]'): break
                xs.append(pre())
            return xs[0] if len(xs) == 1 else ('seq', xs)
        def pre():
            k, v = peek()
            if k == 'op' and v in '!&^':
                take(); e = pre(); return ({'!': 'not', '&': 'and', '^': 'tight'}[v], e)
            return post()
        def post():
            e = atom()
            while True:
                k, v = peek()
                if k == 'op' and v in '*+?':
                    take(); e = ({'*': 'star', '+': 'plus', '?': 'opt'}[v], e)
                else: break
            return e
        def atom():
            k, v = take()
            if k == 'str': return ('str', bytes(v[1:-1], 'utf-8').decode('unicode_escape'))
            if k == 're': return ('re', re.compile(v[1:-1]))
            if k == 'tab': return ('tab', v[1:-1])
            if k == 'name': return ('ref', v)
            if (k, v) == ('op', '('):
                e = alt(); assert take() == ('op', ')'), name; return e
            if (k, v) == ('op', '['):
                e = alt(); assert take() == ('op', ']'), name; return ('opt', e)
            raise ValueError(f'rule {name}: unexpected {v}')
        e = alt()
        if pos[0] != len(toks): raise ValueError(f'rule {name}: trailing tokens {toks[pos[0]:]}')
        if name in rules: raise ValueError('rule defined twice: ' + name)
        rules[name] = e; order.append(name)
    return rules, order

def refs(e, acc):
    k = e[0]
    if k == 'ref': acc.add(e[1])
    elif k in ('alt', 'seq'):
        for x in e[1]: refs(x, acc)
    elif k in ('star', 'plus', 'opt', 'not', 'and', 'tight'): refs(e[1], acc)
    return acc

def closure(rules, start='file'):
    undefined = sorted({r for e in rules.values() for r in refs(e, set())} - set(rules))
    seen = set(); stack = [start]
    while stack:
        n = stack.pop()
        if n in seen or n not in rules: continue
        seen.add(n); stack.extend(refs(rules[n], set()))
    unreachable = sorted(set(rules) - seen)
    nullable = set()
    def nul(e):
        k = e[0]
        if k in ('star', 'opt', 'not', 'and'): return True
        if k == 'tight': return nul(e[1])
        if k == 'plus': return nul(e[1])
        if k == 'str': return e[1] == ''
        if k == 're': return bool(e[1].match(''))
        if k == 'tab': return False
        if k == 'ref': return e[1] in nullable
        if k == 'seq': return all(nul(x) for x in e[1])
        if k == 'alt': return any(nul(x) for x in e[1])
    changed = True
    while changed:
        changed = False
        for n, e in rules.items():
            if n not in nullable and nul(e): nullable.add(n); changed = True
    def first(e, acc):
        k = e[0]
        if k == 'ref': acc.add(e[1])
        elif k == 'seq':
            for x in e[1]:
                first(x, acc)
                if not nul(x): break
        elif k == 'alt':
            for x in e[1]: first(x, acc)
        elif k in ('star', 'plus', 'opt', 'not', 'and', 'tight'): first(e[1], acc)
        return acc
    graph = {n: first(e, set()) & set(rules) for n, e in rules.items()}
    left = set()
    for n in rules:
        st = list(graph[n]); vis = set()
        while st:
            m = st.pop()
            if m == n: left.add(n); break
            if m in vis: continue
            vis.add(m); st.extend(graph.get(m, ()))
    return undefined, unreachable, sorted(left)

WORDCH = re.compile(r'[A-Za-z0-9_]')
TRIVIA = re.compile(r'(?:[ \t\r\n]+|//[^\n]*)*')
WORD = re.compile(r'[A-Za-z][A-Za-z0-9_]*')
WORD2 = re.compile(r'([A-Za-z][A-Za-z0-9_]*)[ \t]+([A-Za-z][A-Za-z0-9_]*)(?![A-Za-z0-9_])')

def edits(a, b):
    """Damerau-Levenshtein distance (an adjacent transposition counts 1)."""
    d = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) + 1): d[i][0] = i
    for j in range(len(b) + 1): d[0][j] = j
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            d[i][j] = min(d[i-1][j] + 1, d[i][j-1] + 1, d[i-1][j-1] + (a[i-1] != b[j-1]))
            if i > 1 and j > 1 and a[i-1] == b[j-2] and a[i-2] == b[j-1]: d[i][j] = min(d[i][j], d[i-2][j-2] + 1)
    return d[len(a)][len(b)]

def near_miss(word, table, guesses):
    """grammar.ebnf.md Refusals, near-miss test: the registered word `word` stands for, or None. A word the registry's
    near_miss column lists wins; else the closest table word within 1 edit (words of up to 6 letters) or 2 edits,
    case ignored; on a tie every tied word is named (at most three), a word sharing the first two letters first."""
    if word in guesses: return guesses[word]
    lim = 1 if len(word) <= 6 else 2
    if len(word) <= 2: return None                                  # a word of one or two letters is never a near miss
    best = sorted((edits(word.lower(), w.lower()), w[:2].lower() != word[:2].lower(), w) for w in table if len(w) > 2 and abs(len(w) - len(word)) <= lim)
    if not best or best[0][0] > lim: return None
    tied = [w for d, _, w in best if d == best[0][0]]
    return ' or '.join(f'{w}' for w in tied[:3]) if len(tied) > 1 else tied[0]

LEXNAME = [(r'[A-Za-z]', 'a name'), (r'0x|0b|[0-9]', 'a number'), (r'"', 'a string')]
def expected_order(exp):
    """grammar.ebnf.md Refusals step 5: separators `;` `,` `}` first, then words, then other symbols; a lexical rule
    (a regular expression or table) is shown by its name, never as a regular expression."""
    seps, words, syms, lex = [], [], [], []
    for x in sorted(exp):
        if x in ("';'", "','", "'}'"): seps.append(x)
        elif x.startswith("'") and x[1:2].isalpha(): words.append(x)
        elif x.startswith('/') or x.startswith('<'):
            nm = next((n for pat, n in LEXNAME if x.startswith('/' + pat) or x.startswith('/(?:' + pat) or x.startswith('/' + pat.strip('[]'))), None)
            nm = nm or ('a registered ' + x.strip('<>').lower() + ' word' if x.startswith('<') else 'a token')
            if nm not in lex: lex.append(nm)
        else: syms.append(x)
    return sorted(seps, key="';' ',' '}'".split().index) + words + lex + syms

class Matcher:
    diagnose = False; pred = 0
    def __init__(self, rules, tables):
        self.rules = rules; self.tables = tables; self.hits = []; self.ok_entries = set()
        self.lex = {n for n in rules if n.upper() == n}
    def run(self, start, text):
        self.t = text; self.memo = {}; self.far = 0; self.exp = set(); self.diagnose = False; self.pred = 0
        end = self.call(start, 0, False)
        return end is not None and end == len(text), self.far, expected_order(self.exp)[:8]
    def diagnose_run(self, start, text, notes, guesses):
        """grammar.ebnf.md Refusals. Accept run first; on failure, a second run in which every refusal production that
        matches is recorded (and still fails). F is the farthest failure of the first run. A recorded refusal is a
        candidate when it starts at or before F and no entry that parsed starts after it and at or before F. Among the
        candidates whose span reaches F, or else among the entry-start refusals (the alternatives of rule `refusal`),
        the one that starts last wins (the first recorded on a tie); with none, `R10201 syntax_unexpected` at F. Returns None or (code, offset, message)."""
        ok, far, exp = self.run(start, text)
        if ok: return None
        self.memo = {}; self.diagnose = True; self.pred = 0; self.hits = []; self.ok_entries = set()
        try:
            self.call(start, 0, False)
        finally:
            self.diagnose = False
        cand = [h for h in self.hits if h[1] <= far and not any(h[1] < e <= far for e in self.ok_entries)]
        if not cand:
            return ('R10201 syntax_unexpected', far, 'expected ' + ' '.join(exp[:5]))
        inner = [h for h in cand if h[2] >= far]                           # a refusal whose span reaches F
        entry_level = set(refs(self.rules.get('refusal', ('alt', [])), set()))
        pool = inner or [h for h in cand if h[0] in entry_level]            # else an entry-start refusal of the failing entry
        if not pool:
            return ('R10201 syntax_unexpected', far, 'expected ' + ' '.join(exp[:5]))
        top = max(h[1] for h in pool)
        rule, s0, e0 = [h for h in pool if h[1] == top][0]
        note = notes.get(rule, '')
        m = re.match(r'near<([A-Z0-9_]+)>', note)
        if m:
            w = WORD.match(text, s0).group(0)
            want = near_miss(w, self.tables.get(m.group(1)) or set(), guesses.get(m.group(1), {}))
            if want: return ('R10212 keyword_near_miss', s0, f'`{w}` is not a word of this product here. Did you mean ' + ' or '.join(f'`{x}`' for x in want.split(' or ')) + '?')
            return ('R10201 syntax_unexpected', s0, f'unexpected `{w}`; expected a registered {m.group(1).lower()} word.')
        code = re.match(r'(R\d{5} [a-z_]+)', note).group(1)
        ws = list(WORD.finditer(text, s0, e0))
        at = ws[-1] if ws and code.startswith('R10102') else (ws[0] if ws else None)
        if code.startswith('R10106'):                                    # the whole match, with its `_` (GRAM4-N-17)
            w_ = text[s0:e0].strip(); return (code, s0, f'`{w_}` starts with `_`; `_` alone is the discard. Rename it `{w_.lstrip("_")}`.')
        return (code, at.start() if at else s0, '`' + (at.group(0) if at else text[s0:e0].strip()) + '`')
    def fail(self, i, what):
        if i > self.far: self.far = i; self.exp = {what}
        elif i == self.far: self.exp.add(what)
        return None
    def skip(self, i):
        return TRIVIA.match(self.t, i).end()
    def call(self, name, i, lexctx):
        key = (name, i, lexctx, self.diagnose and self.pred > 0)    # a result found inside ! or & records no refusal
        if key in self.memo: return self.memo[key]
        self.memo[key] = None
        r = self.m(self.rules[name], i, (name in self.lex) or lexctx)
        self.memo[key] = r
        if self.diagnose and name == 'entry' and r is not None and not self.pred: self.ok_entries.add(self.skip(i))
        return r
    def m(self, e, i, lex, tight=False):
        k = e[0]; t = self.t
        if k == 'str':
            j = i if (lex or tight) else self.skip(i)
            s = e[1]
            if t.startswith(s, j) and not (WORDCH.match(s[-1:] or ' ') and j + len(s) < len(t) and WORDCH.match(t[j + len(s)])):
                return j + len(s)
            return self.fail(j, repr(s))
        if k == 're':
            j = i if (lex or tight) else self.skip(i)
            mm = e[1].match(t, j)
            return mm.end() if mm else self.fail(j, '/' + e[1].pattern + '/')
        if k == 'tab':
            j = i if (lex or tight) else self.skip(i)
            tab = self.tables.get(e[1])
            if e[1].endswith('2'):                       # a two-word table (<HEAD2>): two words, spaces or tabs between, one entry
                mm = WORD2.match(t, j)
                if mm and tab is not None and (mm.group(1) + ' ' + mm.group(2)) in tab: return mm.end()
                return self.fail(j, '<' + e[1] + '>')
            mm = WORD.match(t, j)
            if mm and (tab is None or mm.group(0) in tab or (e[1] == 'UNIT' and self.unit_ok(mm.group(0), tab))):
                return mm.end()
            return self.fail(j, '<' + e[1] + '>')
        if k == 'ref':
            n = e[1]
            if n.startswith('refuse_'):
                if not self.diagnose or self.pred: return None      # inert while accepting and inside ! and &
                j = i if (lex or tight) else self.skip(i); self.pred += 1
                try: r = self.m(self.rules[n], j, lex)
                finally: self.pred -= 1
                if r is not None: self.hits.append((n, j, r))
                return None                                          # a refusal never consumes
            if n in self.lex and not lex:
                j = i if tight else self.skip(i)
                return self.call(n, j, False)
            return self.call(n, i, lex)
        if k == 'seq':
            for x in e[1]:
                i = self.m(x, i, lex)
                if i is None: return None
            return i
        if k == 'alt':
            for x in e[1]:
                r = self.m(x, i, lex)
                if r is not None: return r
            return None
        if k == 'opt':
            r = self.m(e[1], i, lex); return i if r is None else r
        if k == 'star' or k == 'plus':
            r = self.m(e[1], i, lex)
            if r is None: return i if k == 'star' else None
            while r is not None and r != i:
                i = r; r = self.m(e[1], i, lex)
            return i
        if k == 'not':
            far, exp = self.far, set(self.exp)
            self.pred += 1
            try: r = self.m(e[1], i, lex)
            finally: self.pred -= 1
            self.far, self.exp = far, exp
            return i if r is None else None
        if k == 'and':
            far, exp = self.far, set(self.exp)
            self.pred += 1
            try: r = self.m(e[1], i, lex)
            finally: self.pred -= 1
            self.far, self.exp = far, exp
            return i if r is not None else None
        if k == 'tight':
            return self.m(e[1], i, lex, tight=True) if e[1][0] in ('str', 're', 'tab', 'ref') else self.m(e[1], i, True)
        raise ValueError(k)
    PREFIX = ['y', 'z', 'a', 'f', 'p', 'n', 'u', 'm', 'k', 'M', 'G', 'T', 'P']
    def unit_ok(self, w, tab):
        if tab is None: return True
        return w in tab or (len(w) > 1 and w[0] in self.PREFIX and w[1:] in tab) or (w.startswith('da') and w[2:] in tab)

class Node:
    """CST node of a syntactic rule (or of a lexical rule, as a leaf): name, start, end, kids."""
    __slots__ = ('name', 'start', 'end', 'kids')
    def __init__(self, name, start, end, kids):
        self.name = name; self.start = start; self.end = end; self.kids = kids
    def walk(self):
        yield self
        for k in self.kids: yield from k.walk()
    def find(self, name):
        return [n for n in self.walk() if n.name == name]
    def text(self, src):
        return src[self.start:self.end]

class TreeMatcher(Matcher):
    """Same language as Matcher; run() also returns the CST root (a Node for `start`) on success.
    Lexical rules are leaves. Used by the CST checks of check_grammar.py (D_shared 9.3 step 5)."""
    def run_tree(self, start, text):
        self.t = text; self.memo = {}; self.tmemo = {}; self.far = 0; self.exp = set()
        r = self.tcall(start, 0, False)
        if r is None or r[0] != len(text): return None
        return r[1][0]
    def tcall(self, name, i, lexctx):
        if name in self.lex or lexctx:                      # lexical rule, or a rule used inside one: a leaf
            e = Matcher.call(self, name, i, lexctx)
            return None if e is None else (e, [Node(name, i, e, [])])
        key = (name, i)
        if key in self.tmemo: return self.tmemo[key]
        self.tmemo[key] = None
        rr = self.tm(self.rules[name], i, False)
        r = None if rr is None else (rr[0], [Node(name, i, rr[0], rr[1])])
        self.tmemo[key] = r
        return r
    def tm(self, e, i, lex, tight=False):
        k = e[0]
        if k in ('str', 're', 'tab'):
            r = Matcher.m(self, e, i, lex, tight)
            return None if r is None else (r, [])
        if k == 'ref':
            n = e[1]
            if n.startswith('refuse_'): return None
            if n in self.lex and not lex:
                return self.tcall(n, i if tight else self.skip(i), False)
            return self.tcall(n, i, lex)
        if k == 'seq':
            kids = []
            for x in e[1]:
                r = self.tm(x, i, lex)
                if r is None: return None
                i = r[0]; kids += r[1]
            return (i, kids)
        if k == 'alt':
            for x in e[1]:
                r = self.tm(x, i, lex)
                if r is not None: return r
            return None
        if k == 'opt':
            r = self.tm(e[1], i, lex); return (i, []) if r is None else r
        if k in ('star', 'plus'):
            kids = []
            r = self.tm(e[1], i, lex)
            if r is None: return (i, []) if k == 'star' else None
            while r is not None and r[0] != i:
                i = r[0]; kids += r[1]; r = self.tm(e[1], i, lex)
            return (i, kids)
        if k in ('not', 'and'):
            far, exp = self.far, set(self.exp)
            r = self.tm(e[1], i, lex)
            self.far, self.exp = far, exp
            return ((i, []) if r is None else None) if k == 'not' else ((i, []) if r is not None else None)
        if k == 'tight':
            if e[1][0] in ('str', 're', 'tab', 'ref'): return self.tm(e[1], i, lex, tight=True)
            return self.tm(e[1], i, True)
        raise ValueError(k)
