"""Packrat interpreter for the closed PEG of lithos grammar.ebnf.md (stdlib only).

The grammar is read from the `peg` fence of the spec text itself (`extract_peg`, `load_grammar`);
nothing of it is hand-copied here. Notation (grammar.ebnf.md, Notation): `:=`, ordered `|`,
`[e]`, `e*`, `e+`, `( )`, `"x"`, `/re/`, `!e`, `&e`, `^e`, `<TABLE>`, `//` notes. An UPPER-case
rule is lexical (no trivia inside); every other rule skips trivia before each terminal and each
lexical rule it uses. A terminal ending in a word character needs a non-word character after it.

Interpretation choices where the notation is silent are listed in INTERPRETATION and repeated in
the findings file; a change of the spec text that makes one of them wrong shows up as test or
corpus deltas, never as a silent fix here.
"""
import re

INTERPRETATION = [
    '`^e` runs all of e with no trivia skipping (every use in the grammar is on one terminal or on '
    'a lexical rule, so this equals "no trivia before e")',
    'a syntactic rule called from inside a lexical rule (refuse_compound, refuse_zero in NUMBER) '
    'skips no trivia either',
    '`<UNIT>` matches any word /[A-Za-z][A-Za-z0-9_]*/ ("lexically any word"); CST check 10 is '
    'not run',
    '`<HEAD2>` matches two words separated by spaces or tabs and looks the pair up joined by one '
    'space',
    'table words obey the terminal word-boundary rule (the whole word /[A-Za-z][A-Za-z0-9_]*/ must '
    'be the table word)',
    'trivia is /([ \\t\\r\\n]|\\/\\/[^\\n]*)*/; a lone CR is reported by the error-token rule, not by '
    'the parse',
    'Refusals step 3: "the span reaches F" is read as end >= F; "an entry that parsed" is any '
    'successful `entry` outside a predicate in the second parse, located at its first non-trivia '
    'character',
    'Refusals step 4: one edit for written words of up to six letters, else two; registered '
    'two-word heads are never near-miss suggestions',
    'Refusals step 6 (product spelling codes) and the CST checks are not run',
]

_TOK = re.compile(r'''
   (?P<ws>[ \t\r\n]+)
 | (?P<comment>//[^\n]*)
 | (?P<lit>"(?:[^"\\\n]|\\.)*")
 | (?P<table><[A-Z0-9_]+>)
 | (?P<def>:=)
 | (?P<ident>[A-Za-z_][A-Za-z0-9_]*)
 | (?P<op>[|()\[\]*+?!&^])
''', re.X)

WORD_RE = re.compile(r'[A-Za-z][A-Za-z0-9_]*')
HEAD2_RE = re.compile(r'([A-Za-z][A-Za-z0-9_]*)[ \t]+([A-Za-z][A-Za-z0-9_]*)')
TRIVIA_RE = re.compile(r'(?:[ \t\r\n]|//[^\n]*)*')
CODE_RE = re.compile(r'\b([RQGCHFTMP]\d{5})\s+([a-z][a-z0-9_]*)')
NEAR_RE = re.compile(r'near<([A-Z0-9_]+)>')


class GrammarError(Exception):
    """A malformed `peg` fence (tokenizer or rule syntax)."""
    pass


def extract_peg(md):
    """The text of the first fenced block tagged `peg`."""
    out, inside = [], False
    for line in md.split('\n'):
        s = line.strip()
        if not inside and re.match(r'^(`{3,}|~{3,})\s*peg\s*$', s):
            inside = True
            continue
        if inside:
            if re.match(r'^(`{3,}|~{3,})\s*$', s):
                return '\n'.join(out) + '\n'
            out.append(line)
    if inside:
        raise GrammarError('unclosed peg fence')
    raise GrammarError('no peg fence')


def _scan_regex(text, i):
    """text[i] == '/'; return (pattern, end index after the closing '/')."""
    j, cls = i + 1, False
    while j < len(text):
        c = text[j]
        if c == '\\':
            j += 2
            continue
        if c == '\n':
            break
        if cls:
            if c == ']':
                cls = False
        elif c == '[':
            cls = True
            if text[j + 1:j + 2] == '^':
                j += 1
            if text[j + 1:j + 2] == ']':
                j += 1
        elif c == '/':
            return text[i + 1:j], j + 1
        j += 1
    raise GrammarError('unterminated regex at offset %d' % i)


def tokenize(text):
    """Tokens (kind, value, line) of the grammar notation."""
    toks, i, line = [], 0, 1
    while i < len(text):
        c = text[i]
        if c == '/' and text[i + 1:i + 2] != '/':
            pat, j = _scan_regex(text, i)
            toks.append(('re', pat, line))
            i = j
            continue
        m = _TOK.match(text, i)
        if not m:
            raise GrammarError('line %d: unexpected %r' % (line, text[i:i + 10]))
        k, v = m.lastgroup, m.group()
        if k == 'lit':
            toks.append(('lit', re.sub(r'\\(.)', r'\1', v[1:-1]), line))
        elif k == 'table':
            toks.append(('table', v[1:-1], line))
        elif k == 'comment':
            toks.append(('comment', v[2:].strip(), line))
        elif k != 'ws':
            toks.append((k, v, line))
        line += v.count('\n')
        i = m.end()
    return toks


class Grammar:
    """Rules, notes and definition lines of one loaded `peg` fence; closure checks."""
    def __init__(self):
        self.rules = {}     # name -> expression tuple
        self.notes = {}     # name -> joined comment text on the rule's lines
        self.lines = {}     # name -> line of the definition (within the fence)
        self.postfix_q = []   # rules using postfix `?`, which the Notation does not define (read as `[e]`)

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_trivia_skipped_in_syntactic_not_lexical
    def is_lexical(self, name):
        """True for an UPPER-case (lexical) rule name."""
        return name.upper() == name and any(c.isalpha() for c in name)

    # ---- closure ----
    # frob:tests tools/grammar/indep/tests/test_peg.py::Closure.test_undefined_and_unreachable
    def refs(self, e, out):
        """Add the rule names referenced by expression e to out; return out."""
        k = e[0]
        if k == 'ref':
            out.add(e[1])
        elif k in ('seq', 'choice'):
            for x in e[1]:
                self.refs(x, out)
        elif k in ('opt', 'star', 'plus', 'not', 'and', 'notrivia'):
            self.refs(e[1], out)
        return out

    # frob:tests tools/grammar/indep/tests/test_peg.py::Closure.test_undefined_table
    def tables_used(self, e, out):
        """Add the table names (`<T>`) used by expression e to out; return out."""
        k = e[0]
        if k == 'table':
            out.add(e[1])
        elif k in ('seq', 'choice'):
            for x in e[1]:
                self.tables_used(x, out)
        elif k in ('opt', 'star', 'plus', 'not', 'and', 'notrivia'):
            self.tables_used(e[1], out)
        return out

    # frob:tests tools/grammar/indep/tests/test_peg.py::Closure.test_nullable_loop
    def nullable_map(self):
        """Fixpoint of nullable rules: (rule -> bool, expression predicate)."""
        null = {n: False for n in self.rules}

        def nl(e):
            k = e[0]
            if k == 'lit':
                return e[1] == ''
            if k == 're':
                try:
                    return re.match(e[1], '') is not None
                except re.error:
                    return False
            if k == 'table':
                return False
            if k == 'ref':
                return null.get(e[1], False)
            if k == 'seq':
                return all(nl(x) for x in e[1])
            if k == 'choice':
                return any(nl(x) for x in e[1])
            if k in ('opt', 'star', 'not', 'and'):
                return True
            return nl(e[1])
        changed = True
        while changed:
            changed = False
            for n, e in self.rules.items():
                v = nl(e)
                if v != null[n]:
                    null[n] = v
                    changed = True
        return null, nl

    def check_closure(self, start, known_tables):
        """Findings (kind, subject, detail): undefined, unreachable, undefined_table,
        left_recursion, nullable_repeat, bad_regex."""
        f = []
        for n, e in self.rules.items():
            for r in sorted(self.refs(e, set())):
                if r not in self.rules:
                    f.append(('undefined', r, 'used by ' + n))
            for t in sorted(self.tables_used(e, set())):
                if t not in known_tables:
                    f.append(('undefined_table', t, 'used by ' + n))
        seen, todo = set(), [start]
        while todo:
            n = todo.pop()
            if n in seen or n not in self.rules:
                continue
            seen.add(n)
            todo.extend(self.refs(self.rules[n], set()))
        for n in self.rules:
            if n not in seen:
                f.append(('unreachable', n, 'not reachable from ' + start))
        null, nl = self.nullable_map()

        def first(e, out):
            k = e[0]
            if k == 'ref':
                out.add(e[1])
            elif k == 'seq':
                for x in e[1]:
                    first(x, out)
                    if not nl(x):
                        break
            elif k == 'choice':
                for x in e[1]:
                    first(x, out)
            elif k in ('opt', 'star', 'plus', 'not', 'and', 'notrivia'):
                first(e[1], out)
            return out

        def reps(e):
            k = e[0]
            if k in ('star', 'plus') and nl(e[1]):
                yield e
            if k in ('seq', 'choice'):
                for x in e[1]:
                    yield from reps(x)
            elif k in ('opt', 'star', 'plus', 'not', 'and', 'notrivia'):
                yield from reps(e[1])
        graph = {n: first(e, set()) for n, e in self.rules.items()}
        for n in self.rules:
            # path search n -> .. -> n
            stack, prev = [n], {n: None}
            found = None
            while stack and not found:
                a = stack.pop()
                for b in graph.get(a, ()):
                    if b == n:
                        found = a
                        break
                    if b not in prev:
                        prev[b] = a
                        stack.append(b)
            if found is not None:
                path, x = [n], found
                while x is not None and x != n:
                    path.append(x)
                    x = prev[x]
                path.append(n)
                f.append(('left_recursion', n, ' -> '.join([path[0]] + path[1:][::-1][1:] + [n])
                          if len(path) > 2 else n + ' -> ' + n))
            for r in reps(self.rules[n]):
                f.append(('nullable_repeat', n, 'a repetition whose body can match empty'))
        for n, e in self.rules.items():
            for pat in self._regexes(e, []):
                try:
                    re.compile(pat)
                except re.error as ex:
                    f.append(('bad_regex', n, '/%s/: %s' % (pat[:40], ex)))
        return f

    def _regexes(self, e, out):
        k = e[0]
        if k == 're':
            out.append(e[1])
        elif k in ('seq', 'choice'):
            for x in e[1]:
                self._regexes(x, out)
        elif k in ('opt', 'star', 'plus', 'not', 'and', 'notrivia'):
            self._regexes(e[1], out)
        return out


# frob:tests tools/grammar/indep/tests/test_peg.py::Loader.test_rules_continuations_comments
def load_grammar(text):
    """Parse the text of a `peg` fence into a Grammar."""
    toks = tokenize(text)
    g = Grammar()
    # split into rules: ident followed by ':='
    starts = [i for i in range(len(toks) - 1)
              if toks[i][0] == 'ident' and toks[i + 1][0] == 'def']
    rule_of_line = {}
    for si, s in enumerate(starts):
        end = starts[si + 1] if si + 1 < len(starts) else len(toks)
        name = toks[s][1]
        if name in g.rules:
            raise GrammarError('rule %s defined twice' % name)
        body = [t for t in toks[s + 2:end] if t[0] != 'comment']
        for t in toks[s:end]:
            if t[0] != 'comment':
                rule_of_line[t[2]] = name
        g.lines[name] = toks[s][2]
        g.rules[name] = _Parse(body, name, g).run()
        g.notes[name] = ''
    for t in toks:
        if t[0] == 'comment' and t[2] in rule_of_line:
            n = rule_of_line[t[2]]
            g.notes[n] = (g.notes[n] + ' ' + t[1]).strip()
    return g


class _Parse:
    def __init__(self, toks, name, grammar):
        self.t, self.i, self.name, self.g = toks, 0, name, grammar

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else (None, None, 0)

    def err(self, msg):
        raise GrammarError('rule %s: %s at token %d %r' % (self.name, msg, self.i, self.peek()[1]))

    def run(self):
        e = self.choice()
        if self.i != len(self.t):
            self.err('trailing tokens')
        return e

    def choice(self):
        alts = [self.seq()]
        while self.peek()[:2] == ('op', '|'):
            self.i += 1
            alts.append(self.seq())
        return alts[0] if len(alts) == 1 else ('choice', alts)

    def seq(self):
        items = []
        while True:
            k, v, _ = self.peek()
            if k is None or (k == 'op' and v in '|)]'):
                break
            items.append(self.prefix())
        if not items:
            self.err('empty sequence')
        return items[0] if len(items) == 1 else ('seq', items)

    def prefix(self):
        k, v, _ = self.peek()
        if k == 'op' and v in '!&^':
            self.i += 1
            inner = self.prefix()
            return ({'!': 'not', '&': 'and', '^': 'notrivia'}[v], inner)
        return self.postfix()

    def postfix(self):
        e = self.primary()
        while self.peek()[0] == 'op' and self.peek()[1] in '*+?':
            op = self.peek()[1]
            if op == '?':
                self.g.postfix_q.append(self.name)
            e = ({'*': 'star', '+': 'plus', '?': 'opt'}[op], e)
            self.i += 1
        return e

    def primary(self):
        k, v, _ = self.peek()
        self.i += 1
        if k == 'lit':
            return ('lit', v)
        if k == 're':
            return ('re', v)
        if k == 'table':
            return ('table', v)
        if k == 'ident':
            return ('ref', v)
        if k == 'op' and v in '([':
            e = self.choice()
            close = ')' if v == '(' else ']'
            if self.peek()[:2] != ('op', close):
                self.err('expected ' + close)
            self.i += 1
            return e if v == '(' else ('opt', e)
        self.i -= 1
        self.err('unexpected token')


# ---------------------------------------------------------------- tables, near miss

class Tables:
    """Registry tables of one file: name -> set of words; `near` maps a registered word to the
    written near-miss spellings of its row. `UNIT` absent means any word."""

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_table_words_and_head2
    def __init__(self, sets, near=None):
        self.sets = {k: set(v) for k, v in sets.items()}
        self.near = near or {}

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_table_words_and_head2
    def match(self, name, src, p):
        """End offset of a word of table `name` at p, else -1."""
        if name == 'HEAD2':
            m = HEAD2_RE.match(src, p)
            if m and (m.group(1) + ' ' + m.group(2)) in self.sets.get('HEAD2', ()):
                return m.end()
            return -1
        m = WORD_RE.match(src, p)
        if not m:
            return -1
        if name == 'UNIT' and 'UNIT' not in self.sets:
            return m.end()
        return m.end() if m.group() in self.sets.get(name, ()) else -1


def osa(a, b):
    """Optimal string alignment distance (insert, delete, substitute, adjacent transpose)."""
    a, b = a.lower(), b.lower()
    d = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) + 1):
        d[i][0] = i
    for j in range(len(b) + 1):
        d[0][j] = j
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            c = 0 if a[i - 1] == b[j - 1] else 1
            d[i][j] = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + c)
            if i > 1 and j > 1 and a[i - 1] == b[j - 2] and a[i - 2] == b[j - 1]:
                d[i][j] = min(d[i][j], d[i - 2][j - 2] + 1)
    return d[len(a)][len(b)]


def near_miss(word, table, near):
    """Registered words of `table` that `word` is a near miss of (Refusals step 4); [] if none."""
    if len(word) <= 2:
        return []
    limit = 1 if len(word) <= 6 else 2
    scored = []
    for w in table:
        if len(w) <= 2 or ' ' in w or w == word:
            continue
        if word in near.get(w, ()):
            scored.append((0, w))
            continue
        dist = osa(word, w)
        if dist <= limit:
            scored.append((dist, w))
    if not scored:
        return []
    best = min(s for s, _ in scored)
    tied = [w for s, w in scored if s == best]
    tied.sort(key=lambda w: (w[:2].lower() != word[:2].lower(), w))
    return tied[:3]


def first_error_token(src, string_re):
    """Offset of the first error token (Refusals step 5), or None."""
    sre = re.compile(string_re)
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if c == '\r' and src[i + 1:i + 2] != '\n':
            return i
        if src.startswith('//', i):
            j = src.find('\n', i)
            j = n if j < 0 else j
            for k in range(i, j):
                ch = src[k]
                if ch == '\r' and k + 1 < n and src[k + 1] == '\n':
                    continue
                if not (' ' <= ch <= '~' or ch == '\t'):
                    return k
            i = j
            continue
        if c == '"':
            m = sre.match(src, i)
            if not m:
                return i
            for k in range(i, m.end()):
                if src[k] == '\r' and src[k + 1:k + 2] != '\n':
                    return k
                if '\udc80' <= src[k] <= '\udcff':
                    return k
            i = m.end()
            continue
        if not (' ' <= c <= '~' or c in '\t\n\r'):
            return i
        i += 1
    return None


# ---------------------------------------------------------------- interpreter

class Node:
    """A successful rule application: name, start, end, children."""
    __slots__ = ('name', 'start', 'end', 'children')

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    def __init__(self, name, start, end, children):
        self.name, self.start, self.end, self.children = name, start, end, children

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    def walk(self):
        """Pre-order iterator over this node and its descendants."""
        yield self
        for c in self.children:
            yield from c.walk()

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    def find(self, name):
        """All descendants (self included) named `name`."""
        return [n for n in self.walk() if n.name == name]

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    def __repr__(self):
        return '%s[%d:%d]' % (self.name, self.start, self.end)


class Result:
    """Outcome of one parse: ok, end, farthest failure, expected items, tree."""
    def __init__(self, ok, end, farthest, expected, tree):
        self.ok, self.end, self.farthest, self.expected, self.tree = ok, end, farthest, expected, tree


class Diagnosis:
    """The diagnostic Refusals steps 1 to 5 select: code, slug, offset, rule, detail."""
    def __init__(self, code, slug, pos, rule, detail):
        self.code, self.slug, self.pos, self.rule, self.detail = code, slug, pos, rule, detail

    # frob:tests tools/grammar/indep/tests/test_peg.py::Refusals.test_diagnose_selects_refusal
    def __repr__(self):
        return 'Diagnosis(%s %s @%d via %s: %s)' % (self.code, self.slug, self.pos, self.rule, self.detail)


class Parser:
    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    """Packrat interpreter of a Grammar over one set of registry Tables."""
    def __init__(self, grammar, tables, start='file'):
        self.g, self.tables, self.start = grammar, tables, start
        self.funcs = {}
        self.rule_ids = {n: i for i, n in enumerate(grammar.rules)}
        self.refusal_alts = set()
        if 'refusal' in grammar.rules:
            e = grammar.rules['refusal']
            alts = e[1] if e[0] == 'choice' else [e]
            self.refusal_alts = {a[1] for a in alts if a[0] == 'ref'}
        self.bodies = {n: self._compile(e) for n, e in grammar.rules.items()}
        self.string_re = None
        if 'STRING' in grammar.rules and grammar.rules['STRING'][0] == 're':
            self.string_re = grammar.rules['STRING'][1]

    # -- compile --
    def _compile(self, e):
        k = e[0]
        if k == 'lit':
            return self._lit(e[1])
        if k == 're':
            return self._re(e[1])
        if k == 'table':
            return self._table(e[1])
        if k == 'ref':
            return self._ref(e[1])
        if k == 'seq':
            return self._seq([self._compile(x) for x in e[1]])
        if k == 'choice':
            return self._choice([self._compile(x) for x in e[1]])
        inner = self._compile(e[1])
        return getattr(self, '_' + k)(inner)

    def _skip(self, pos):
        return TRIVIA_RE.match(self.src, pos).end()

    def _fail(self, p, label):
        if self.pred == 0 and self.inref == 0:
            if p > self.fail_pos:
                self.fail_pos, self.expected = p, {label}
            elif p == self.fail_pos:
                self.expected.add(label)

    def _lit(self, s):
        wordend = s[-1:].isalnum() or s[-1:] == '_'
        n = len(s)
        label = '"%s"' % s

        def f(pos, lex):
            p = pos if lex else self._skip(pos)
            src = self.src
            if src.startswith(s, p):
                if not wordend:
                    return p + n
                q = p + n
                if q >= len(src) or not (src[q].isalnum() or src[q] == '_'):
                    return q
            self._fail(p, label)
            return -1
        return f

    def _re(self, pat):
        try:
            rx = re.compile(pat)
        except re.error:
            rx = re.compile(r'(?!)')
        label = '/%s/' % pat

        def f(pos, lex):
            p = pos if lex else self._skip(pos)
            m = rx.match(self.src, p)
            if m:
                return m.end()
            self._fail(p, label)
            return -1
        return f

    def _table(self, name):
        label = '<%s>' % name

        def f(pos, lex):
            p = pos if lex else self._skip(pos)
            r = self.tables.match(name, self.src, p)
            if r < 0:
                self._fail(p, label)
            return r
        return f

    def _ref(self, name):
        g = self.g
        lexical = g.is_lexical(name)
        refusal = name.startswith('refuse_')
        rid = self.rule_ids.get(name, -1)

        def f(pos, lex):
            body = self.bodies.get(name)
            if body is None:
                return -1
            if refusal:
                if not self.diag or self.pred:
                    return -1
                saved = self.cur
                self.cur = []
                self.inref += 1
                r = body(pos, lex)
                self.inref -= 1
                self.cur = saved
                if r >= 0:
                    st = pos if lex else self._skip(pos)
                    key = (name, st, r)
                    if key not in self.rec_seen:
                        self.rec_seen.add(key)
                        self.recorded.append(key)
                return -1
            p = pos
            if lexical and not lex:
                p = self._skip(pos)
            sub = lex or lexical
            key = (rid, p, sub, self.pred > 0, self.inref > 0)
            hit = self.memo.get(key)
            if hit is not None:
                r, node = hit
                if r >= 0:
                    self.cur.append(node)
                return r
            saved = self.cur
            self.cur = []
            r = body(p, sub)
            kids = self.cur
            self.cur = saved
            node = None
            if r >= 0:
                node = Node(name, p, r, kids)
                saved.append(node)
                if name == 'entry' and self.diag and not self.pred and not self.inref:
                    self.entries.append(self._skip(p))
            self.memo[key] = (r, node)
            return r
        return f

    def _seq(self, fs):
        def f(pos, lex):
            mark = len(self.cur)
            p = pos
            for g in fs:
                p = g(p, lex)
                if p < 0:
                    del self.cur[mark:]
                    return -1
            return p
        return f

    def _choice(self, fs):
        def f(pos, lex):
            for g in fs:
                r = g(pos, lex)
                if r >= 0:
                    return r
            return -1
        return f

    def _opt(self, g):
        def f(pos, lex):
            r = g(pos, lex)
            return pos if r < 0 else r
        return f

    def _star(self, g):
        def f(pos, lex):
            p = pos
            while True:
                r = g(p, lex)
                if r < 0 or r == p:
                    return p
                p = r
        return f

    def _plus(self, g):
        star = self._star(g)

        def f(pos, lex):
            r = g(pos, lex)
            if r < 0:
                return -1
            return star(r, lex)
        return f

    def _pred(self, g, want):
        def f(pos, lex):
            mark = len(self.cur)
            self.pred += 1
            r = g(pos, lex)
            self.pred -= 1
            del self.cur[mark:]
            return pos if (r >= 0) == want else -1
        return f

    def _not(self, g):
        return self._pred(g, False)

    def _and(self, g):
        return self._pred(g, True)

    def _notrivia(self, g):
        return lambda pos, lex: g(pos, True)

    # -- run --
    def _run(self, src, diag):
        self.src, self.diag = src, diag
        self.memo, self.pred, self.inref = {}, 0, 0
        self.fail_pos, self.expected = -1, set()
        self.cur, self.recorded, self.rec_seen, self.entries = [], [], set(), []
        r = self._ref(self.start)(0, False)
        tree = self.cur[0] if self.cur else None
        return Result(r == len(src), r, self.fail_pos, sorted(self.expected), tree)

    # frob:tests tools/grammar/indep/tests/test_peg.py::Interp.test_tree
    def parse(self, src):
        """Accepting parse of src (refusal productions never match)."""
        return self._run(src, False)

    def diagnose(self, src, accept=None):
        """None when src parses and has no error token; else the Refusals steps 1 to 5 diagnosis."""
        acc = accept or self.parse(src)
        et = first_error_token(src, self.string_re) if self.string_re else None
        if acc.ok:
            if et is not None:
                return Diagnosis('R10101', 'lexical_invalid', et, '<error-token>', 'error token')
            return None
        F = acc.farthest
        if et is not None and et <= F:
            return Diagnosis('R10101', 'lexical_invalid', et, '<error-token>', 'error token')
        self._run(src, True)
        recs = self.recorded
        entries = self.entries
        cands = [r for r in recs if r[1] <= F and not any(r[1] < e <= F for e in entries)]
        pick = [r for r in cands if r[2] >= F] or [r for r in cands if r[0] in self.refusal_alts]
        if not pick:
            return Diagnosis('R10201', 'syntax_unexpected', F, '<F>',
                             'expected ' + ', '.join(acc.expected[:5]))
        best = max(r[1] for r in pick)
        name, st, end = [r for r in pick if r[1] == best][0]
        note = self.g.notes.get(name, '')
        nm = NEAR_RE.search(note)
        if nm:
            m = WORD_RE.match(src, st)
            word = m.group() if m else ''
            hits = near_miss(word, self.tables.sets.get(nm.group(1), ()), self.tables.near)
            if hits:
                return Diagnosis('R10212', 'keyword_near_miss', st, name, 'did you mean ' + ' or '.join(hits))
            return Diagnosis('R10201', 'syntax_unexpected', st, name, 'word ' + word)
        cm = CODE_RE.search(note)
        if not cm:
            return Diagnosis('R10201', 'syntax_unexpected', st, name, 'refusal note names no code')
        pos = st
        if 'span is the KW' in note:
            words = list(WORD_RE.finditer(src, st, end))
            if words:
                pos = words[-1].start()
        return Diagnosis(cm.group(1), cm.group(2), pos, name, src[st:end][:40])
