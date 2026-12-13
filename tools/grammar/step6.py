"""Refusals step 6 of lithos/03_syntax/grammar.ebnf.md (CHECK_REPORT7 T3, D8 cluster F): product spelling codes.
rows(md) reads the marker table under `6. Product spelling codes.`; apply(rows, prod, text, diag) replaces the shared
diagnostic (code, P, message) by the first row whose marker holds at P, in a file of that row's product; IMPL holds one
predicate per row, keyed by code, each a literal reading of its marker sentence. check(rows) lists rows with no predicate
and predicates with no row (both gate failures)."""
import re
PROD = {'Q': ('quartzite', 'qzp'), 'G': ('galena',), 'C': ('cuprite',), 'H': ('hematite',), 'F': ('fluorite',)}
W = re.compile(r'[A-Za-z_][A-Za-z0-9_]*')
def blank_comments(t):
    """t with every character of a `//` comment (to the end of its line, outside a "string") replaced by a space, so that
    positions keep their meaning and every predicate reads tokens only: a comment is trivia (grammar.ebnf.md, step 6)."""
    out = list(t); i = 0; s = False
    while i < len(t):
        c = t[i]
        if c == '\n': s = False
        elif s:
            if c == '\\' and i + 1 < len(t) and t[i + 1] != '\n': out[i] = out[i + 1] = ' '; i += 2; continue
            if c == '"': s = False
            else: out[i] = ' '
        elif c == '"': s = True
        elif t.startswith('//', i):
            j = t.find('\n', i); j = len(t) if j < 0 else j
            out[i:j] = ' ' * (j - i); i = j; continue
        i += 1
    return ''.join(out)
def rows(md):
    i = md.index('6. Product spelling codes.'); out = []
    for L in md[i:].split('\n')[1:]:
        if L.startswith('| `'):
            m = re.match(r'\| `([A-Z]\d{5}) ([a-z0-9_]+)` \| (.*) \|$', L)
            if m: out.append((m.group(1), m.group(2), m.group(3)))
        elif out and not L.startswith('|'):
            break
    return out
def _ws_back(t, i):
    while i > 0 and t[i - 1] in ' \t\r\n': i -= 1
    return i
def _ws_fwd(t, i):
    while i < len(t) and t[i] in ' \t\r\n': i += 1
    return i
def word_at(t, p):
    m = W.match(t, p); return m.group(0) if m and (p == 0 or not (t[p - 1].isalnum() or t[p - 1] == '_')) else None
def tok_before(t, p):
    """(token, start) of the token ending before p (a word, or one punctuation character)."""
    j = _ws_back(t, p)
    if j == 0: return (None, 0)
    if t[j - 1].isalnum() or t[j - 1] == '_':
        k = j
        while k > 0 and (t[k - 1].isalnum() or t[k - 1] == '_'): k -= 1
        return (t[k:j], k)
    return (t[j - 1], j - 1)
def tok_at(t, p):
    p = _ws_fwd(t, p)
    w = word_at(t, p)
    return w if w else (t[p] if p < len(t) else None)
def next_word(t, p):
    m = W.match(t, p); e = m.end() if m else p + 1
    m2 = W.match(t, _ws_fwd(t, e)); return m2.group(0) if m2 else None
def starts_item(t, p):
    tb, _ = tok_before(t, p); return tb is None or tb in (';', '}', '{')
def bang_ends_type(t, s):
    """the `!` at s ends a type: it is glued to the type before it (a name, `>`, `]` or `)`)."""
    return s > 0 and t[s] == '!' and (t[s - 1].isalnum() or t[s - 1] in '_>])')
def inside(t, p, lit, at_start=True):
    lo = 0 if at_start else 1
    return any(t[p - k:p - k + len(lit)] == lit for k in range(lo, len(lit)) if p - k >= 0)
def stmt_start(t, p):
    i = p
    while i > 0 and t[i - 1] not in ';{}': i -= 1
    return _ws_fwd(t, i)
BINOPS = set('+-*/%<>=&|^') | {'and', 'or', 'implies', 'orelse', 'until'}
def q10311(t, p):
    if word_at(t, p) not in ('route', 'stream', 'vector') or not starts_item(t, p): return False
    e = t.find(';', p); return '->' in t[p:e if e >= 0 else len(t)]
def q10302(t, p): return inside(t, p, '?>')
def q10317(t, p): return inside(t, p, '/%')
def q10316(t, p):
    w = word_at(t, p)
    if not (w == 'vs' or (w == 'match' and starts_item(t, p))): return False
    s = stmt_start(t, p); b = t.find('{', s); seg = t[s:b if b >= 0 else len(t)]
    return re.search(r'\bmatch\b.*?\bvs\b', seg, re.S) is not None
def q10208(t, p):
    if p >= len(t) or t[p] != '|': return False
    a, sa = tok_before(t, p)
    if not a or not W.fullmatch(a): return False
    b, sb = tok_before(t, sa); return b == '!' and bang_ends_type(t, sb)
def q10209(t, p):
    if word_at(t, p) != 'try': return False
    tb, _ = tok_before(t, p); return tb in BINOPS
def q10308(t, p):
    if word_at(t, p) != 'wrap': return False
    tb, s = tok_before(t, p); return tb is not None and (bool(W.fullmatch(tb)) or tb in '>])')
def q10328(t, p): return inside(t, p, '==!')
def q10324(t, p):
    if p >= len(t) or t[p] != '?': return False
    tb, s = tok_before(t, p); return tb == '!' and bang_ends_type(t, s)
def q10339(t, p): return p < len(t) and t[p] == '!' and next_word(t, p) == 'noreturn'
def q10318(t, p):
    tb, s = tok_before(t, p); return tb == '!' and bang_ends_type(t, s) and tok_at(t, p) in ('{', ';', ',', ')', '=')
def q10329(t, p): return inside(t, p, '<..>', at_start=False)
def q10315(t, p):
    rx = re.compile(r'(atomic|on_panic)\s+within\b')
    if rx.match(t, stmt_start(t, p)): return True
    j = _ws_back(t, p)                                    # the statement that ends just before P
    if j > 0 and t[j - 1] in ';}':
        k = j - 1
        if t[k] == '}':                                   # back over the balanced block
            d = 0
            while k >= 0:
                d += {'}': 1, '{': -1}.get(t[k], 0)
                if d == 0: break
                k -= 1
        return bool(rx.match(t, stmt_start(t, max(k, 0))))
    return False
def q10347(t, p): return word_at(t, p) == 'watchdog' and starts_item(t, p)
def q10301(t, p):
    if word_at(t, p) != 'none': return False
    tb, s = tok_before(t, p)
    if tb == '!': return bang_ends_type(t, s)
    if tb not in ('(', '|'): return False
    d = 0; k = s                                          # the unmatched `(` that holds P, preceded by a type-ending `!`
    while k >= 0:
        c = t[k]
        if c == ')': d += 1
        elif c == '(':
            if d == 0: break
            d -= 1
        k -= 1
    return k > 0 and t[k - 1] == '!' and bang_ends_type(t, k - 1)
def q10333(t, p): return word_at(t, p) == 'remask' and next_word(t, p) == 'never'
def q10350(t, p): return word_at(t, p) == 'priority' and re.compile(r'priority\s*:\s*-?\s*\d').match(t, p) is not None
IMPL = {'Q10311': q10311, 'Q10302': q10302, 'Q10317': q10317, 'Q10316': q10316, 'Q10208': q10208, 'Q10209': q10209,
        'Q10308': q10308, 'Q10328': q10328, 'Q10324': q10324, 'Q10339': q10339, 'Q10318': q10318, 'Q10329': q10329,
        'Q10315': q10315, 'Q10347': q10347, 'Q10301': q10301, 'Q10333': q10333, 'Q10350': q10350}
def check(rs):
    codes = [r[0] for r in rs]
    return ['step-6 row with no predicate: ' + c for c in codes if c not in IMPL] + \
           ['step-6 predicate with no row: ' + c for c in IMPL if c not in codes] + \
           ['step-6 row twice: ' + c for c in set(codes) if codes.count(c) > 1]
def apply(rs, prod, text, diag):
    if not diag: return diag
    text = blank_comments(text)                           # a comment is trivia, never "the token before" (GRAM9-V-01)
    for code, slug, _ in rs:
        if prod in PROD.get(code[0], ()) and code in IMPL and IMPL[code](text, diag[1]):
            return (code + ' ' + slug, diag[1], 'step 6 marker (replaces ' + diag[0] + ')')
    return diag
