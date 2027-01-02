#!/usr/bin/env python3
"""Corpus runner for the shared PEG (D_shared 9.3). usage:
  python3 -I check_grammar.py <handoff_dir> [--units open|strict] [--baseline <tsv>] [--write-baseline <tsv>] [--report <tsv>] [--quiet]
      [--corpus <conformance_dir>]...   (lithos addition, ticket QCF4TWP: also run every conformance source file; see corpus_blocks)
Steps: (1) load the ```peg block of lithos/03_syntax/grammar.ebnf.md and check closure (exit 2 on failure);
(2) build <HEAD> <HEAD2> <NAMELESS> <LEAD> <CLAUSE> <QUAL> <FOREIGN_HEAD> per product from lithos/registry/keywords.tsv (kernel rows
    join every product); <UNIT> is any word glued to a number (grammar.ebnf.md); --units strict (default) runs CST check 10 against
    lithos/registry/units.tsv, --units open skips it;
(3) walk every *.md, take fenced blocks tagged quartzite, qzp, galena, cuprite, hematite, fluorite (and report untagged source);
(4) expectation: a block with a `//~ <R101nn|R102nn|R103nn> <slug>` line must raise exactly that code on exactly that line as its first
    diagnostic (the refusal of grammar.ebnf.md Refusals when the PEG refuses, else the first CST finding); a card refuse source whose
    stanza code is such a stage 1 code must raise that code; every other block must parse with start rule `file` and pass the CST checks;
(5) CST checks of the grammar file (cst_checks.py): name case R10106, terminators R10211, declaration lists R10201/R10102, wave lanes R10320, units R10103/R25313;
(6) compare with the baseline (exit 0 only with no new failure and no stale baseline row);
(7) run the seed accept/refuse cases of D_shared 9.5 (built in), and gate Refusals step 6 (step6.py): every marker row of the
    grammar has a predicate and one coded refuse seed, every predicate a row, and step 6 runs on every refused block and seed;
(8) print GRAMMAR rules=.. blocks=.. pass=.. baseline=.. new_fail=.. stale_baseline=.."""
import csv, hashlib, os, re, sys, threading
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import peg, cst_checks, step6
A = sys.argv[1:]; H = A[0]
def opt(name, default=None):
    return A[A.index(name) + 1] if name in A else default
UNITS = opt('--units', 'strict'); QUIET = '--quiet' in A
TAGS = {'quartzite': 'quartzite', 'qzp': 'qzp', 'galena': 'galena', 'cuprite': 'cuprite', 'hematite': 'hematite', 'fluorite': 'fluorite'}
PRODUCTS = ['quartzite', 'galena', 'cuprite', 'hematite', 'fluorite']
INTERP = re.compile(r'\{(?!(?:and|or|not|in|before|after|implies|true|false|none|auto|use|let|const|orelse|catch|try|else|within)[.:}])[a-z][a-z0-9_]*(?:\.[A-Za-z0-9_]+)*'
                    r'(?::(?:\.[0-9]+(?:[A-Za-z%][A-Za-z0-9_%]*|\[\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+/[0-9]+\))?\)*(?:[*/]\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+/[0-9]+\))?\)*)*\])?|[A-Za-z%][A-Za-z0-9_%]*|\[\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+/[0-9]+\))?\)*(?:[*/]\(*(?:[A-Za-z%][A-Za-z0-9_%]*|1)(?:\^-?[0-9]+|\^\([0-9]+/[0-9]+\))?\)*)*\]))?\}')   # lithos 3.2 Strings: `{name}`, `{name:spec}`, spec `.k`, a unit or both; no G word (GRAM14-V-02, GRAM15-V-01, -V-04)

def lex_error(t):
    """offset of the first error token of the lexer (lithos 3.2 Encoding and Strings, grammar.ebnf.md Refusals step 5): anywhere, an undecodable
    byte (read as a surrogate) or a CR not before LF; outside strings (comments included), a byte that is not printable ASCII, TAB, LF or CR; a string
    escape outside the table, a brace outside an interpolation or a string not closed on its line (from its `"`, whatever byte it holds);
    None when there is none (GRAM12-V-01, GRAM13-V-01, -V-03, -V-07, GRAM14-V-01, -V-02, -V-03: a comment is outside a string)."""
    i = 0; n = len(t)
    bad = lambda k: '\udc80' <= t[k] <= '\udcff' or (t[k] == '\r' and t[k + 1:k + 2] != '\n')   # an error token in a string too
    out = lambda k: bad(k) or ord(t[k]) > 126 or (ord(t[k]) < 32 and t[k] not in '\t\n\r')   # outside strings, comments included
    while i < n:
        c = t[i]
        if t.startswith('//', i):
            j = t.find('\n', i); j = n if j < 0 else j
            k = next((k for k in range(i, j) if out(k)), None)
            if k is not None: return k
            i = j; continue
        if c == '"':
            j = i + 1; kb = None
            while j < n and t[j] not in '"\n':
                if bad(j) and kb is None: kb = j   # reported only when the string itself is no error token (GRAM14-V-01)
                if t[j] in '{}':
                    m = INTERP.match(t, j)
                    if not m: return i   # a brace outside an interpolation: the string is the error token, from its `"` (GRAM14-V-02)
                    kb = kb if kb is not None else next((k for k in range(j, m.end()) if bad(k)), None); j = m.end(); continue
                if t[j] == '\\':
                    if t[j + 1:j + 2] in ('"', '\\', 'n', 'r', 't', '0', '{', '}') and j + 1 < n: j += 2; continue
                    if re.match(r'x[0-9A-Fa-f]{2}', t[j + 1:j + 4]): j += 4; continue
                    return i   # a string holding an escape outside the table is the error token, from its `"`
                j += 1
            if j >= n or t[j] == '\n': return i
            if kb is not None: return kb
            i = j + 1; continue
        if out(i): return i
        i += 1
    return None

def load_facts(path):
    """lithos addition (ticket PK3D574): the <FACT> table of grammar.ebnf.md, `registry/facts.tsv` (`std.facts@n`, decision N14-L354;
    columns `word`, `args`, `admits`, `group`, `repeat`, `meaning`, `section`, `tier`). A fact word is a clause word in the PEG (CST check
    14, not implemented here, holds it to its slot). A `product` column, when present, scopes a row; without one a row joins every product.
    Returns {product or 'kernel': set(words)}; {} when the file is absent."""
    if not os.path.exists(path): return {}
    out = {}
    for r in csv.DictReader(open(path, encoding='utf-8'), delimiter='\t', quoting=csv.QUOTE_NONE):
        w = (r.get('word') or '').strip()
        if w and not w.startswith('#'): out.setdefault((r.get('product') or 'kernel').strip() or 'kernel', set()).add(w)
    return out

EXT_TAG = {'.qz': 'quartzite', '.qzp': 'qzp', '.qzf': 'qzp', '.gln': 'galena', '.cup': 'cuprite', '.hem': 'hematite', '.flu': 'fluorite'}

# Lexical stage-1 codes of `regolith-syntax` that no production or check of this tool emits (grammar.ebnf.md Specification checks).
# A corpus refuse file of one of these must still parse and pass the CST checks here; the diagnostic itself is held by
# `crates/regolith/regolith-syntax/tests/corpus.rs`. The set is closed: implementing a code removes it.
NOT_EMITTED = frozenset({'R10105', 'R10107', 'R10202', 'R10203', 'R10207'})
# R10201 cases whose refusal (a tight `<` with no type arguments, a token left after type arguments, a fraction wider
# than its integer) is held by `regolith-syntax` or the quartzite front alone: the PEG accepts the file. Other R10201 cases stay checked here.
NOT_EMITTED_CASES = ('R10201_syntax_unexpected__tight_lt/', 'R10201_syntax_unexpected__type_args_junk/',
                     'R10201_syntax_unexpected__fixed_fraction_over_width/')   # the last: a well-formed type, refused by the quartzite front (R3-2)

def corpus_blocks(croot):
    """lithos addition (ticket QCF4TWP): every source file under a conformance root as one block. A file is expected to
    parse and pass the CST checks, except the file a stage-1 case's first [[refuse]] `at` names inside `refuse/`: that
    file carries the stanza code (as a card refuse block does) and, unlike a card, the `at` line. Product stage-1 codes
    that no step-6 row selects expect a clean parse (grammar.ebnf.md Refusals step 6)."""
    out = []; parent = os.path.dirname(os.path.abspath(croot))
    for dp, dn, fn in os.walk(croot):
        dn[:] = sorted(d for d in dn if not d.startswith('.'))
        for f in sorted(fn):
            tag = EXT_TAG.get(os.path.splitext(f)[1])
            if not tag: continue
            p = os.path.join(dp, f); rel = os.path.relpath(p, parent).replace('\\', '/')
            text = open(p, encoding='utf-8', errors='surrogateescape', newline='').read()
            code = line = None; case = dp
            while os.path.abspath(case).startswith(os.path.abspath(croot)) and not os.path.exists(os.path.join(case, 'expect.toml')):
                case = os.path.dirname(case)
            et = os.path.join(case, 'expect.toml')
            if os.path.exists(et):
                inner = os.path.relpath(p, case).replace('\\', '/')
                toml = open(et, encoding='utf-8').read()
                st = re.search(r'^stage\s*=\s*(\d+)', toml, re.M); cd = re.search(r'^code\s*=\s*"([A-Z]\d{5})"', toml, re.M)
                at = re.search(r'^at\s*=\s*"([^"]*):(\d+):(\d+)"', toml, re.M)
                if st and st.group(1) == '1' and cd and at and inner == 'refuse/' + at.group(1):
                    code, line = cd.group(1), int(at.group(2))
            out.append(dict(file=rel, line=0, tag=tag, text=text, card_refuse_code=code, refuse_line=line, corpus=True))
    return out

def main():
    md = open(os.path.join(H, 'lithos/03_syntax/grammar.ebnf.md'), encoding='utf-8').read()
    rules, order = peg.load(md)
    und, unr, lr = peg.closure(rules)
    print(f'CLOSURE rules={len(rules)} undefined={len(und)} unreachable={len(unr)} left_recursive={len(lr)}')
    if und or unr or lr:
        print('  undefined', und, 'unreachable', unr, 'left', lr); sys.exit(2)
    tabs = {}; qzp_heads = set(); nameless = {}
    for r in csv.DictReader(open(os.path.join(H, 'lithos/registry/keywords.tsv'), encoding='utf-8'), delimiter='\t', quoting=csv.QUOTE_NONE):
        for w in ([r['word']] if r['position'] == 'head2' else r['word'].split()):   # a head2 row is one two-word entry (`pure fn`)
            if r['product'] == 'quartzite' and r['introducer'] == 'qzp':   # a head of the part-profile dialect only (.qzp, .qzf files)
                if r['position'] == 'head': qzp_heads.add(w)
                continue
            tabs.setdefault((r['product'], r['position']), set()).add(w)
            if r['position'] == 'head' and r.get('naming') in ('nameless', 'either'): nameless.setdefault(r['product'], set()).add(w)
    units = cst_checks.load_units(os.path.join(H, 'lithos/registry/units.tsv')) if UNITS == 'strict' else None
    facts = load_facts(os.path.join(H, 'lithos/registry/facts.tsv'))   # <FACT> (grammar.ebnf.md tables, N14-L354): every fact word is a clause word
    print(f'FACTS rows={sum(len(v) for v in facts.values())}' if facts else 'FACTS rows=0 (lithos/registry/facts.tsv absent)')
    def tables(prod):
        base = 'quartzite' if prod == 'qzp' else prod
        g = lambda pos: tabs.get(('kernel', pos), set()) | tabs.get((base, pos), set()) | (facts.get('kernel', set()) | facts.get(base, set()) if pos == 'clause' else set())
        head = g('head') | (qzp_heads if prod == 'qzp' else set())
        foreign = set().union(*(tabs.get((o, 'head'), set()) for o in PRODUCTS if o != base)) - head
        return {'HEAD': head, 'HEAD2': g('head2'), 'NAMELESS': (nameless.get('kernel', set()) | nameless.get(base, set())) & head,
                'LEAD': g('lead'), 'CLAUSE': g('clause') | g('callee'), 'QUAL': g('qualifier'), 'FOREIGN_HEAD': foreign, 'UNIT': None}
    guesses = {}
    for r in csv.DictReader(open(os.path.join(H, 'lithos/registry/keywords.tsv'), encoding='utf-8'), delimiter='\t', quoting=csv.QUOTE_NONE):
        k = {'head': 'HEAD', 'clause': 'CLAUSE', 'callee': 'CLAUSE'}.get(r['position'])
        for gw in (r['near_miss'] or '').split('|'):
            if k and gw.strip(): guesses.setdefault(r['product'], {}).setdefault(k, {}).setdefault(gw.strip(), r['word'])
    def guess(prod):
        base = 'quartzite' if prod == 'qzp' else prod
        out = {'HEAD': {}, 'CLAUSE': {}}
        for src in ('kernel', base):
            for k, d in guesses.get(src, {}).items(): out[k].update(d)
        return out
    notes = peg.refusal_codes(md)
    S6 = step6.rows(md); s6_bad = step6.check(S6); S6c = {r_[0] for r_ in S6}   # Refusals step 6 (T3)
    matchers = {p: peg.Matcher(rules, tables(p)) for p in set(TAGS.values())}
    def diag_of(prod, s):   # Refusals step 5: an error token of the lexer at or before F is `R10101 lexical_invalid`, which step 6 never replaces
        d = matchers[prod].diagnose_run('file', s, notes, guess(prod))
        e = lex_error(s)
        if e is not None and (d is None or e <= matchers[prod].run('file', s)[1]):
            return ('R10101 lexical_invalid', e, '`' + repr(s[e])[1:-1] + '` is not a token here (lithos 3.2)')   # GRAM13-V-02
        return step6.apply(S6, prod, s, d)
    tmatchers = {p: peg.TreeMatcher(rules, tables(p)) for p in set(TAGS.values())}
    rows_heads = {}
    for r in csv.DictReader(open(os.path.join(H, 'lithos/registry/keywords.tsv'), encoding='utf-8'), delimiter='\t', quoting=csv.QUOTE_NONE):
        prod_ = 'qzp' if (r['product'] == 'quartzite' and r['introducer'] == 'qzp') else r['product']
        if r['body_kind'] in ('rows', 'statements', 'code', 'record') and (r['body_kind'] == 'rows' or r['position'] in ('head', 'head2')):
            for w in ([r['word']] if r['position'] == 'head2' else r['word'].split()): rows_heads.setdefault((prod_, r['body_kind']), set()).add(w)
        if r['params'] in ('bind', 'declare') and r['position'] in ('head', 'head2'):
            rows_heads.setdefault((prod_, r['params']), set()).add(r['word'])
    def cst(prod, text):
        root = tmatchers[prod].run_tree('file', text)
        if root is None: return [('internal', 0, 'tree matcher disagrees with matcher')]
        hs = tables(prod)['HEAD'] | tables(prod)['HEAD2']
        base = 'quartzite' if prod == 'qzp' else prod
        def g(k):
            out = rows_heads.get((base, k), set()) | rows_heads.get(('kernel', k), set())
            if prod == 'qzp':                                   # a profile head row shadows the program row of the same word (`mode`)
                q = set().union(*[rows_heads.get(('qzp', k2), set()) for k2 in ('rows', 'statements', 'code', 'record')])
                out = (out - q) | rows_heads.get(('qzp', k), set())
            return out
        return cst_checks.check(root, text, hs, g('rows'), g('statements'), units, g('code'), g('record'), g('bind'), g('declare'), base)
    blocks = []
    for dp, dn, fn in os.walk(H):
        dn[:] = [d for d in dn if d != '1.0']   # the pages of 1.0 have a grammar of their own: tools/reference_grammar.py
        for f in sorted(fn):
            if not f.endswith('.md'): continue
            p = os.path.join(dp, f); rel = os.path.relpath(p, H).replace('\\', '/')   # one key on every host: the `/cards/` test and the baseline read it
            lines = open(p, encoding='utf-8', errors='surrogateescape', newline='').read().split('\n')   # the bytes as written: a CR or an undecodable byte reaches lex_error (GRAM13-V-07)
            infence = None; start = 0; tag = ''; buf = []; code = None; prev = []
            for n, L in enumerate(lines, 1):
                m = re.match(r'^(\s*)(`{3,})\s*([A-Za-z0-9_+-]*)\s*$', L)
                if infence is None:
                    mh = re.match(r'^#{2,4} .*?`([A-Z]\d{5}) [a-z0-9_]+`', L)
                    if mh: code = mh.group(1)
                    if m:
                        infence = m.group(2); tag = m.group(3).lower(); start = n; buf = []; indent = len(m.group(1)); ctx = prev[-3:]
                    prev.append(L)
                    continue
                if L.strip() == infence:
                    if tag == 'toml':
                        mm = re.search(r'code\s*=\s*"([A-Z]\d{5})"', '\n'.join(buf)); code = mm.group(1) if mm else code
                    if tag in TAGS or tag == '':
                        refuse = any(re.search(r'refuse', x, re.I) for x in ctx) and '/cards/' in '/' + rel
                        blocks.append(dict(file=rel, line=start, tag=tag, text=re.sub(r'\r\Z', '', '\n'.join(x[indent:] if x[:indent].strip() == '' else x for x in buf)), card_refuse_code=code if refuse else None))   # the CR of the block's last CR LF is trivia (GRAM13-V-07)
                    infence = None; prev.append(L); continue
                buf.append(L)
    for croot in [A[i + 1] for i, a in enumerate(A) if a == '--corpus']:   # lithos addition (QCF4TWP): conformance sources as blocks
        blocks.extend(corpus_blocks(croot))
    heads_any = set().union(*(tabs.get((p, 'head'), set()) for p in ['quartzite', 'galena', 'cuprite', 'hematite', 'fluorite']))
    results = []; untagged = 0; not_emitted = []
    for b in blocks:
        if b['tag'] == '':
            first = [x for x in b['text'].split('\n') if x.strip()]
            if first and re.match(r'^(board|module|task|part|flownet|assembly|thermal|system)\b', first[0]) and not re.match(r'^\$|^lithos |^qz ', first[0]):
                untagged += 1
            continue
        prod = TAGS[b['tag']]
        exp_fail = None; n_ann = 0
        for i, L in enumerate(b['text'].split('\n'), 1):
            Lq = re.sub(r'"(?:[^"\\\n]|\\.)*(?:"|$)', '""', L); k = Lq.find('//'); Lc = Lq[k:] if k >= 0 else ''   # a `//~` inside a string or after a plain `//` is no annotation (GRAM11-V-02)
            mm = re.match(r'//~\s+(R10[123]\d\d|[QGCHF]10[0-9]\d\d)\s+([a-z0-9_]+)', Lc)
            if mm and (mm.group(1)[0] == 'R' or mm.group(1) in S6c): exp_fail = (mm.group(1), i)   # a product code only through a step-6 row
            elif mm: exp_fail = ('annot_not_selectable:' + mm.group(1), i)   # a `//~` product code that no step-6 row selects never passes (GRAM8-V-03)
            n_ann += 1 if re.match(r'//~\s+\S', Lc) else 0
        if n_ann > 1: exp_fail = ('annot_twice', None)   # a block carries at most one `//~` line (GRAM9-V-05)
        skip = b.get('corpus') and (b['card_refuse_code'] in NOT_EMITTED or any(c in b['file'] for c in NOT_EMITTED_CASES))
        if skip and b['card_refuse_code']: not_emitted.append(b['card_refuse_code'])
        if not exp_fail and not skip and b['card_refuse_code'] and (re.match(r'R10[123]\d\d', b['card_refuse_code']) or b['card_refuse_code'] in S6c):
            exp_fail = (b['card_refuse_code'], b.get('refuse_line'))   # a corpus file also has the `at` line (QCF4TWP)
        ok, far, exp = matchers[prod].run('file', b['text'])
        diag = diag_of(prod, b['text']) if not ok or lex_error(b['text']) is not None else None; ok = ok and not diag
        if diag: far = diag[1]; exp = [diag[0] + ': ' + diag[2]]
        fl = b['text'].count('\n', 0, far) + 1
        cstf = cst(prod, b['text']) if ok else []
        if cstf:
            far = cstf[0][1]; fl = b['text'].count('\n', 0, far) + 1; exp = [cstf[0][0] + ': ' + cstf[0][2]]
        first = diag or (cstf[0] if cstf else None)                 # the block's first diagnostic
        if exp_fail:
            # exactly the annotated code, on the annotated line (a card stanza code: the code only)
            passed = bool(first) and first[0].split()[0] == exp_fail[0] and (exp_fail[1] is None or fl == exp_fail[1])
        else:
            passed = (ok and not cstf) or bool(skip)   # a held case: the PEG may accept the file or refuse it with another message
        sha = hashlib.sha1(b['text'].encode('utf-8', 'surrogateescape')).hexdigest()
        reason = ''
        if not passed:
            if exp_fail and exp_fail[0].startswith('annot_not_selectable'): reason = exp_fail[0]; exp = ['a `//~` line names a product code that no step-6 row selects']
            elif exp_fail and exp_fail[0] == 'annot_twice': reason = 'annot_twice'; exp = ['a block carries two `//~` lines']
            elif cstf: reason = 'cst:' + cstf[0][0].split()[0]
            elif re.search(r'(\{ \.\.\.? \})|(\(\.\.\))|(, \.\.[,) }])|(: \.\.[,; ])|(^\s*\.\.\.?\s*$)', b['text'], re.M): reason = 'elision'
            elif re.match(r'\s*(->|[a-z_]+ [^=:{]*;$)', b['text']): reason = 'fragment_mid_chain'
            else: reason = 'owner_edit_pending:nov14-r1'
        results.append(dict(b, cst=cstf, ok=ok, passed=passed, far_line=b['line'] + fl, expected=exp, sha=sha, reason=reason, exp_fail=exp_fail))
    base = {}
    bl = opt('--baseline')
    if bl and os.path.exists(bl):
        for r in csv.DictReader(open(bl, encoding='utf-8'), delimiter='\t'):
            base[(r['file'], r['sha1'])] = r
    fails = [r for r in results if not r['passed']]
    new_fail = [r for r in fails if (r['file'], r['sha']) not in base]
    stale = [k for k in base if not any((r['file'], r['sha']) == k and not r['passed'] for r in results)]
    wb = opt('--write-baseline')
    if wb:
        with open(wb, 'w', encoding='utf-8') as fo:
            fo.write('file\tline\ttag\treason\towner\tsha1\n')
            for r in fails:
                fo.write(f"{r['file']}\t{r['line']}\t{r['tag']}\t{r['reason']}\t{r['file'].split('/')[0]}\t{r['sha']}\n")
    rep = opt('--report')
    if rep:
        with open(rep, 'w', encoding='utf-8') as fo:
            fo.write('file\tline\ttag\tpassed\texpected_fail\tfar_line\texpected_tokens\treason\n')
            for r in results:
                fo.write(f"{r['file']}\t{r['line']}\t{r['tag']}\t{int(r['passed'])}\t{r['exp_fail'][0] if r['exp_fail'] else ''}\t{r['far_line']}\t{' '.join(r['expected'])[:120]}\t{r['reason']}\n")
    # seed cases (D_shared 9.5)
    REFUSE = ['let x = a and b or c;', 'let x = a & b == c;', 'let x = a | b & c;', 'let x = a < b < c;', 'let v = 0.5L/s;', 'let a = 400mm^2;',
              'let n = 007;', 'inst u = m#()(a: x);', 'let y = f(a: 1, 2);', 'policy { a: 1 b: 2 }', 'let s = "a\\qb";', 'static c: u16 = 0', 'let x = 5%3;']
    REFUSE_CST = ['runtime { tick: board.tim6 at 1kHz; }', 'let myVar = 1;']
    CODED = [('quartzite', 'tsak regulate(fan: Pwm) { fan.duty(50%); }', 'R10212'), ('quartzite', 'task t() evry 1ms { }', 'R10212'),
             ('quartzite', 'let within = 3;', 'R10102'), ('quartzite', 'const float kp = 0.1f;', 'R10201'), ('galena', 'task t() every 1ms { }', 'R10204'),
             ('quartzite', 'module m(a: in bool) on d { }', 'R10204'), ('galena', 'inst u = m#()(a: x);', 'R10209'), ('quartzite', 'let y = f(a: 1, 2);', 'R10210'),
             ('quartzite', 'let _x = 1;', 'R10106'), ('galena', 'require r: a implies b until c;', 'R10205'), ('quartzite', 'fn f() { if x = 3 { } }', 'R10201'),
             ('quartzite', 'fn f() { try Gpio.init(); assert x > 0; defer bus.release(); }', None), ('cuprite', 'board b rev a { series v3v3 -> r1 -> gnd; }', None),
             ('quartzite', 'let x = a and b or c;', 'R10205'), ('quartzite', 'let x = a < b < c;', 'R10206'), ('quartzite', 'let v = 0.5L/s;', 'R10104'),
             ('quartzite', 'let n = 007;', 'R10101'), ('quartzite', 'let s = "abc;', 'R10101'), ('quartzite', 'let s = "a\\qb";', 'R10101'),
             ('galena', 'let t = \u00e9;', 'R10101'), ('cuprite', 'let t = 2;\r', 'R10101'), ('quartzite', 'let b = a ==! "c;', 'Q10328'),   # error tokens, Refusals step 5 (GRAM12-V-01)
             ('quartzite', 'let s = "a\rb";', 'R10101'), ('quartzite', 'let t = 2; // a\rb', 'R10101'), ('quartzite', 'let t = \x7f;', 'R10101'),   # GRAM13-V-01, -V-03
             ('quartzite', 'fn f() { atomic within 1us { } \u00e9 }', 'R10101'), ('quartzite', 'let s = "a\udc80";', 'R10101'),   # GRAM13-V-02 (step 6 never on an error token), -V-07
             ('quartzite', 'let t = "a";\tlet u = 1;\r\n', None), ('quartzite', "let t = 'a';", 'R10201'),   # trivia; a printable byte that starts no token
             ('quartzite', 'let s = "a\rb;', 'R10101'), ('quartzite', 'source "a\udc80b;', 'R10101'), ('quartzite', 'let t = 2; // a\u202eb', 'R10101'),   # GRAM14-V-01, -V-03
             ('quartzite', 'let s = "{v:.1degC} {x.y} \\{";', None), ('quartzite', 'let s = "{1 +}";', 'R10101'), ('quartzite', 'let s = "a } b";', 'R10101'),   # GRAM14-V-02
             ('quartzite', 'let s = "{t:.1} {a:.2[m/s^2]} {v:mV} {in_x}";', None), ('quartzite', 'let s = "{v: mV}";', 'R10101'), ('quartzite', 'let s = "{v:}";', 'R10101'),   # GRAM15-V-01
             ('quartzite', 'let s = "{t:.degC}";', 'R10101'), ('quartzite', 'let s = "{true}";', 'R10101'), ('quartzite', 'let s = "{none.x}";', 'R10101'),   # GRAM15-V-01, -V-04
             ('quartzite', 'let s = "{v:[m s]}";', 'R10101'), ('quartzite', 'let s = "{v:[*]}";', 'R10101'), ('quartzite', 'let s = "{q:.1[kg/(m*s)]} {r:[m^(1/2)]}";', None),   # D18 GRM17-02
             ('quartzite', 'x -> run t(a) budget 2us;', None), ('quartzite', 'pure fn f(x: u8) -> u8 { x }', None),
             # round 4 (D4_shared): initializers that start with a clause word, the ten prose forms, `()`, `_x`, `.5mm`, a one-node series
             ('quartzite', 'fn f(count: u8) -> u8 { let n = count + 1; n }', None), ('quartzite', 'const limit: u8 = max / 2;', None),
             ('quartzite', 'shared cmd: ?DriveCmd = none;', None), ('quartzite', 'let n = count;', None), ('quartzite', 'let on_now = level == true;', None),
             ('hematite', 'assembly a { let wall = step + 2mm; }', None), ('fluorite', 'system s { let v_max = velocity * 2; }', None),
             ('quartzite', 'fn f() { cfg = cfg with { gain: 2, n: $.n + 1 }; }', None), ('quartzite', 'producer fn gains(p: Plant) -> PidCfg { p.cfg() }', None),
             ('quartzite', 'no_trap fn f() { }', None), ('quartzite', 'task t() { (await done within 1ms) orelse return; }', None),
             # Release 7: `catch` stands where `orelse` stands; one handler in an expression, and it binds no name
             ('quartzite', 'task t() { (await done within 1ms) catch return; }', None), ('quartzite', 'fn f() -> u8 { let v = load(3) catch 0; return v; }', None),
             ('quartzite', 'fn f() -> u8 { return load(3) catch { misses += 1; 0 }; }', None), ('quartzite', 'fn f() { within 2s { g(); } catch { h(); } }', None),
             ('quartzite', 'fn f() { for i in 0..4 { let v = load(i) within 1ms catch continue; use_it(v); } }', None), ('quartzite', 'const limit: u8 = count catch 0;', None),
             ('quartzite', 'fn f() { let v = slot(3) orelse (load(3) catch 0); }', None), ('quartzite', 'fn f() { let v = slot(3) orelse load(3) catch 0; }', 'R10201'),
             ('quartzite', 'fn f() { let v = load(3) catch |e| { 0 }; }', 'R10201'), ('quartzite', 'fn f() -> u8 { return a() orelse b() catch 0; }', 'R10201'),
             ('quartzite', 'const catch = 1;', 'R10102'), ('quartzite', 'let s = "{catch}";', 'R10101'), ('quartzite', 'fn f(await: u8) -> u8 { await + 1 }', None),
             ('quartzite', 'shared batt_mv: mV<u16> +/- auto = 0mV age ..=1.5s;', None), ('quartzite', 'fn f() { let a = buf[..n]; }', None),
             ('quartzite', 'fn f() { match fl { {.ht} => half(), {.ovf, ..} => g(), _ => {} } }', None),
             ('quartzite', 'fn f() { commit { a.duty(1), b.duty(2) } at tim1.update; }', None), ('quartzite', 'fn f() { within 2s { g(); } after 50ms { h(); } }', None),
             ('galena', 'module m(a: bool, y: out bool) on d { assert a; cover a and y; y = a; }', None),
             ('cuprite', 'board b rev a { boot { mode: strap(boot0) -> .flash, } }', None),
             ('quartzite', 'fn f() -> () { }', 'R10208'), ('quartzite', 'let x = ();', 'R10208'), ('quartzite', 'fn f() { g(); }', None),
             ('quartzite', 'fn f(_a: u8) { }', 'R10106'), ('quartzite', 'let x = _y + 1;', 'R10106'), ('quartzite', 'let __x = 1;', 'R10106'),
             ('quartzite', 'layout L { a: u4, _: u4 }', None), ('hematite', 'assembly a { let gap_min = .5mm; }', 'R10101'), ('quartzite', 'let f = .8n1;', None),
             ('cuprite', 'board b rev a { series v3v3; }', 'R10201'), ('quartzite', 'let series = 1;', None),
             # an array-typed field is written tight (`[3]i16`); a one-element list before a clause stays a list (D4_quartzite Q4-R40, modified)
             ('quartzite', 'layout PidQ15 { a0: i16, state: [3]i16, kp: i16 }', None), ('hematite', 'assembly a { mate m: Fixed { paths: [stack] source "r1", } }', None)]
    ACCEPT = ['let x = (flags & mask) == mask;', 'let t = -40degC;', 'let m = mat<f32, 3, 3>.identity();', 'require r: p and not q implies stable(req);',
              'inst pwm = std.carrier#(mode: modes.drive)();', 'inst u = m(..bus, irq: x);',
              'module g#(d: domain, n: pos where n in 1..=8, dead: s)(a: bool at async(a), y: out bool,) on d side controller { }',
              'a -> q: fifo#(depth: 64) on_full block -> b;', 'lower plant(cuprite:esc_f.drive_a#fit=2) as solver#(ts: 500ns, num: q<5,18>,);',
              'part r: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }', 'let (q, r) = a.divmod(b);',
              'unmodelled u { t1: delay on y = band(1ms..=2ms) source("ds") retire: twin, t2 = other.t1 }',
              'test t for quartzite:fw runs [sim, twin(impl)] forall x: u8 expects slug_x { }', 'z_src: 40mohm..=120mohm @ 0Hz..=10kHz,',
              'mem t: mem<u8, 16> kind .block read_latency 1cycles ports [w at a, r at b] read_during_write .old;']
    allt = {}
    for p_ in set(TAGS.values()):
        for k_, v_ in tables(p_).items(): allt[k_] = None if v_ is None else (allt.get(k_) or set()) | v_
    mq = peg.Matcher(rules, allt)
    seed_bad = []
    for s in REFUSE:
        if mq.run('file', s)[0]: seed_bad.append('refuse case parsed: ' + s)
    for s in ACCEPT:
        if not mq.run('file', s)[0]: seed_bad.append('accept case failed: ' + s)
    ACCEPT += ['let ok = x < -1;', 'require r: always a implies b;', 'variant release within(rel_eps);']
    for s in ACCEPT[-3:]:
        if not mq.run('file', s)[0]: seed_bad.append('accept case failed: ' + s)
    for p_, s, want in CODED:
        d_ = diag_of(p_, s)
        if (d_[0].split()[0] if d_ else None) != want: seed_bad.append(f'coded case {p_} gave {d_[0] if d_ else "accept"}, wants {want or "accept"}: {s}')
    # Refusals step 6 (D8 cluster F; probes scratch/d8/p8.txt): one coded refuse seed per marker row, and the near forms that keep the shared code
    CODED6 = [('quartzite', 'fn f() { x = a ?> b; }', 'Q10302'), ('quartzite', 'let q = a /% b;', 'Q10317'),
              ('quartzite', 'fn f() { match x vs b { below => 1, }; }', 'Q10316'), ('quartzite', 'fn f() { let y = match x vs b { below => 1, }; }', 'Q10316'),
              ('quartzite', 'remask never(because: "x");', 'Q10333'), ('quartzite', 'fn f() { remask never(because: "x"); }', 'Q10333'),
              ('quartzite', 'fn f() { remask off assumed(because: "x", expires: "2027-01-01"); }', None),
              ('quartzite', 'fn f() -> u8!? { }', 'Q10324'), ('quartzite', 'let x = a ==! b;', 'Q10328'), ('quartzite', 'fn f(s: Sensor<..>) { }', 'Q10329'),
              ('quartzite', 'fn f() -> !noreturn { }', 'Q10339'), ('quartzite', 'fn f() -> u8! { }', 'Q10318'),
              ('quartzite', 'fn f() { atomic within 1us { } }', 'Q10315'), ('quartzite', 'fn f() { on_panic within 1us { } }', 'Q10315'),
              ('quartzite', 'fn f() -> u8!(A | none) { }', 'Q10301'),
              ('quartzite', 'watchdog board.iwdg every 250ms startup 1.5s window 50% { watch a; watch b within 2s; }', None),
              ('quartzite', 'supervise root: Watchdog(board.iwdg) every 250ms { leaf a; }', 'R10212'),
              ('quartzite', 'fn f() -> u8!none { }', 'Q10301'), ('quartzite', 'let n = a* b;', None), ('quartzite', 'let n = a -b;', None),
              ('quartzite', 'route r: a -> b;', 'Q10311'), ('quartzite', 'fn f() -> u8!A | B { }', 'Q10208'), ('quartzite', 'let x = a + try g();', 'Q10209'),
              ('quartzite', 'static c: u8 wrap = 0;', 'Q10308'), ('quartzite', 'task t() every 1ms priority: 3 { }', 'Q10350'),
              ('quartzite', 'board.usart1.rxne -> on_rx(a) budget 2us priority: 3;', 'Q10350'), ('quartzite', '#[priority(3)] task t() every 1ms { }', None),
              ('quartzite', 'fn f() -> u8 ! none { }', 'NOT_Q'), ('quartzite', 'fn f() -> u8 !? { }', 'NOT_Q'), ('galena', 'module m(a: bool) on d { remask never(because: "x"); }', 'NOT_Q'),
              ('quartzite', '/// the loop\nroute r: a -> b;', 'Q10311'), ('quartzite', 'fn g() { } // done\nroute r: a -> b;', 'Q10311'),
              ('quartzite', 'fn g() { } // done;\nroute r: a -> b;', 'Q10311'), ('quartzite', 'fn f() {\n  // short\n  atomic within 1us { }\n}', 'Q10315'),
              ('quartzite', 'fn f() -> u8!\n// note\n{ }', 'Q10318'), ('quartzite', 'fn f() { g(); // a {b\n  match x vs b { below => 1, }; }', 'Q10316'),
              ('quartzite', 'let u = "//";\nroute r: a -> b;', 'Q10311'), ('quartzite', 'task t() every 1ms priority: -1 { }', 'Q10350'),
              ('quartzite', 'fn f() { match x // pick\n    vs b { below => 1, }; }', 'Q10316'), ('quartzite', 'fn f() { match f("\\{") vs b { below => 1, }; }', 'Q10316'),
              ('quartzite', 'route r: g("x;y") -> b;', 'Q10311'), ('quartzite', 'fn f() {\n  atomic within 1us { g("\\{"); }\n  h();\n}', 'Q10315'),
              ('quartzite', 'fn f() { let y = x.cmp(b) vs c; }', 'NOT_Q'), ('quartzite', 'let n = 5% 3;', 'NOT_Q'), ('quartzite', 'fn f() -> u8 { a ? b }', 'NOT_Q')]
    for p_, s, want in CODED6:
        d_ = diag_of(p_, s)
        got = d_[0].split()[0] if d_ else None
        if (want == 'NOT_Q' and got and got.startswith('Q')) or (want != 'NOT_Q' and got != want): seed_bad.append(f'step-6 case {p_} gave {d_[0] if d_ else "accept"}, wants {want or "accept"}: {s}')
    seeded = {w for _, _, w in CODED6}
    s6_bad += [f'step-6 row with no coded refuse seed: {c}' for c, _, _ in S6 if c not in seeded]
    seed_bad += s6_bad; CODED += CODED6
    print('STEP6', f'rows={len(S6)} implemented={sum(1 for c, _, _ in S6 if c in step6.IMPL)} seeds={len(CODED6)} gate_failures={len(s6_bad)}')
    CODED_CST = [('quartzite', 'task blink() { level: 1; }', 'R10201'), ('quartzite', 'fn f() { count = 0 }', 'R10201'), ('galena', 'inst u1 = leaf;', 'R10201'),
                 ('cuprite', 'board b rev a { derating: none, }', 'R10211'), ('cuprite', 'board b rev a { derating: none; }', None),
                 ('cuprite', 'board b rev a { correlated { r1.r } }', 'R10201'), ('fluorite', 'demand d: Demand over s { dp <= 200kdPa; }', 'R10201'),
                 ('galena', 'regmap R { ctrl: Ctrl rw; status: Status ro }' if facts else 'regmap R { ctrl: rw Ctrl; status: ro Status }', 'R10211'),   # the shared register row (N14-L351) once <FACT> is loaded (PK3D574)
('hematite', 'part p: Solid { material: al; }', 'R10211'),
                 # round 4 (D4_shared): two-word heads and control bodies are code bodies; clause-argument braces are records; reserved parameter names
                 ('quartzite', 'interrupt fn f() { level: 1, }', 'R10201'), ('quartzite', 'fn f() { if a { count = 0 } }', 'R10201'),
                 ('quartzite', 'fn f() { if y > 200 { y = 200; } }', None), ('quartzite', 'fn f() { unsafe { level: 1, } }', 'R10201'),
                 ('quartzite', 'fn f() { lock x { x +|= 1 } }', 'R10201'), ('quartzite', 'extern region x { base: 0x9000_0000, }', None),
                 ('cuprite', 'module ldo_ref(c_out: Capacitance) proves [ripple, budget] over { v_in: 3.0Vdc..=5.5Vdc, i_load: 0mA..=150mA } { derating: none; }', None),
                 ('quartzite', 'fn f(in: u8) { }', 'R10102'), ('galena', 'module m(use: bool) on d { }', 'R10102'), ('quartzite', 'fn f(catch: u8) { }', 'R10102'), ('quartzite', 'let x = f(in: 1);', None),
                 ('quartzite', 'x -> run t budget 2us;', 'R10201'), ('qzp', 'mode stop2 { resumes(clock: msi), wake: 5us..=12us }', None),
                 # check 13: a form of another product only
                 ('fluorite', 'system s { while true { } }', 'R10201'), ('fluorite', 'system s { return 5; }', 'R10201'), ('cuprite', 'board b rev a { loop { break; } }', 'R10201'),
                 ('hematite', 'assembly a { let x = $; }', 'R10201'), ('hematite', 'assembly a { let gap = wall catch 2mm; }', 'R10201'),
                 ('hematite', 'assembly a { let gap = wall orelse 2mm; }', 'R10201'), ('galena', 'module m(a: u<8>, y: out u<8>) on d { y = ram.data catch 0; }', None), ('hematite', 'part p#(n: pos): Solid { }', 'R10201'),
                 ('galena', 'module m(a: bool, y: out bool) on d { while a { y = a; } }', 'R10201'), ('galena', 'module m(a: bool, y: out bool) on d { if a { y = a; } }', None),
                 # round 5 (D6 kernel, GRAM5-V-01): the query is a kernel form; lambdas are quartzite and galena
                 ('hematite', 'assembly a { let n = (select p in parts where p.kind == fastener); }', None), ('galena', 'const fn f(n: u8) -> u8 { let g = |x| x + 1; g(n) }', None),
                 # D17 (GRM16-03): the unit of a string's format spec is checked by CST check 10
                 ('quartzite', 'let s = "{v:mv}";', 'R25313'), ('quartzite', 'let s = "{v:.1[mV/xyz]}";', 'R25313'), ('quartzite', 'let s = "{v:k}";', 'R10103'),
                 ('quartzite', 'let s = "{t:.1degC} {a:.2[m/s^2]} {v:mV} {n:.1} {x}";', None),
                 # D24 (N14-L140, GLN23-01): CST check 7, galena `params` only directly after `impl vendor "<sv module>"`, on a module or an `inst`
                 ('galena', 'inst q = std.fifo#(T: u8, depth: 64)(w: a, r: b) impl vendor "my_fifo" params(DEPTH: 64) assumed(vendor_impl, because: "x", expires: "2027-03-01");', None),
                 ('galena', 'inst q = std.fifo#(T: u8, depth: 64)(w: a, r: b) impl xpm_fifo_sync params(depth: 64) assumed(vendor_impl, because: "x", expires: "2027-03-01");', 'R10201'),
                 # D25 (N14-L145, GLV24-05): `params` after a keyword is a name, not a clause
                 ('galena', 'fn params(x: u8) -> u8 { x }', None)]
    for p_, s, want in CODED_CST:
        ok_ = matchers[p_].run('file', s)[0]; c_ = cst(p_, s) if ok_ else []
        got = c_[0][0].split()[0] if c_ else (None if ok_ else 'refused_by_peg')
        if got != want: seed_bad.append(f'coded CST case {p_} gave {got or "accept"}, wants {want or "accept"}: {s}')
    CODED += CODED_CST
    tq = peg.TreeMatcher(rules, allt); cst_parse = 0
    for s in REFUSE_CST:
        if mq.run('file', s)[0]:
            root = tq.run_tree('file', s)
            want = {'runtime { tick: board.tim6 at 1kHz; }': 'R10211', 'let myVar = 1;': 'R10106'}[s]
            if not any(c[0].startswith(want) for c in cst_checks.check(root, s, allt['HEAD'], set().union(*[v for k, v in rows_heads.items() if k[1] == 'rows' and k[0] != 'qzp']) if rows_heads else set())):
                cst_parse += 1; seed_bad.append('CST refuse case accepted: ' + s)
    nb = len(results); npass = sum(r['ok'] and not r['exp_fail'] for r in results); nexp = sum(1 for r in results if r['exp_fail'])
    byp = {}
    byc = {}
    for r in results:
        d = (byc if r.get('corpus') else byp).setdefault(r['tag'], [0, 0]); d[0] += 1; d[1] += r['passed']
    print('BLOCKS', ' '.join(f'{k}={v[1]}/{v[0]} ({100 * v[1] // max(v[0], 1)}%)' for k, v in sorted(byp.items())))
    if byc: print('CORPUS', ' '.join(f'{k}={v[1]}/{v[0]} ({100 * v[1] // max(v[0], 1)}%)' for k, v in sorted(byc.items())))
    by_reason = {}
    for r in fails: by_reason[r['reason']] = by_reason.get(r['reason'], 0) + 1
    print('FAIL_REASONS', by_reason, 'untagged_source', untagged, 'expected_fail_blocks', nexp, 'cst_fail', sum(1 for r in results if r.get('cst') and not r['passed']))
    if not_emitted: print('NOT_EMITTED corpus refuse files held by regolith-syntax only:', len(not_emitted), ' '.join(sorted(not_emitted)))
    print('SEED', f'{len(REFUSE) + len(ACCEPT) - len(seed_bad)}/{len(REFUSE) + len(ACCEPT)} ok;', f'CST refuse cases accepted: {cst_parse}/{len(REFUSE_CST)}')
    for s in seed_bad: print('  ' + s)
    if not QUIET:
        for r in fails[:15]:
            print(f"  FAIL {r['file']}:{r['far_line']} [{r['tag']}] expected {' '.join(r['expected'][:4])}")
    print(f'GRAMMAR rules={len(rules)} blocks={nb} pass={sum(r["passed"] for r in results)} seed={len(REFUSE) + len(ACCEPT) + len(REFUSE_CST) + len(CODED) - len(seed_bad)}/{len(REFUSE) + len(ACCEPT) + len(REFUSE_CST) + len(CODED)} baseline={len(base)} new_fail={len(new_fail)} stale_baseline={len(stale)} units={UNITS}')
    sys.exit(0 if (not new_fail and not stale and not seed_bad) else 1)

threading.stack_size(200 * 1024 * 1024)   # Windows rejects 512 MiB (import patch, see README.md)
RC = [0]
def _run():
    try: main()
    except SystemExit as e: RC[0] = e.code if isinstance(e.code, int) else (0 if e.code is None else 1)
th = threading.Thread(target=_run); th.start(); th.join()
sys.exit(RC[0])
