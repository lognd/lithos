#!/usr/bin/env python3
"""Registry check (D_shared 9.6). usage: python3 -I check_keywords.py <handoff_dir> [--quiet] [--report <tsv>]
1. Words in use: from the CST of every tagged block that parses (check_grammar.py tables), every clause word (the first word of a
   `clause` / `iclause`) and every item head; from the product grammar sections, the quoted terminals of hematite 13.1 and fluorite 5.1
   and the backticked words of the quartzite 2.4 reserved and clause tables.  Each must have a keywords.tsv row for the product or
   kernel (any position for a grammar-section word; head or clause / callee for a CST word):
   `KEYWORD unregistered <product> <word> <file>:<line>`.
2. Row hygiene: meaning non-empty and not shared with another word of the same product (`KEYWORD meaning_copied`); a meaning that is a
   group caption ("one of the words listed as ..") is `KEYWORD meaning_caption`, and a registered (product, word) with no GLOSSARY term is
   `KEYWORD glossary_missing` (both hard since the nov14 r3d keyword-meaning pass, D3_shared I-11, HOLES-VETERAN-R3-09);
   guess in {guessable, weak, fail}; a near_miss word is not itself registered at the same product and position (`KEYWORD near_miss_registered`);
   a word registered in two products (not kernel) is in the 3.A homonym table (`KEYWORD homonym_unlisted`).
3. CODES.md: a slug that embeds a word renamed by D_shared section 6 (`KEYWORD slug_embeds_renamed`).
Words classified as false positives (user names the PEG groups as clauses, unit words, path segments) are listed with a reason in
keywords_allow.tsv beside this script and are not reported.
Exit 1 when any KEYWORD line is printed for checks 1, 1c (control_as_head), 2 meaning_caption or 3 (the ratchet target); the other check 2 counts
are printed and reported but only fail with --strict.
keywords.md generation (D_shared 9.1 gen_keywords.py) is not provided in this round: keywords.tsv is bootstrapped FROM keywords.md
(gen_keywords_tsv.py --check keeps them in step), and the tsv does not yet hold what keywords.md shows (the full guessability notes,
call forms such as `band(..)`, display grouping); generating keywords.md from it would delete that content. The direction flips when
every row has its own meaning (8.1 rule 3); until then gen_keywords_tsv.py --check is the generator check."""
import csv, os, re, sys, threading
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import peg
A = sys.argv[1:]; H = A[0]; QUIET = '--quiet' in A; STRICT = '--strict' in A
REP = A[A.index('--report') + 1] if '--report' in A else None
TAGS = {'quartzite': 'quartzite', 'qzp': 'quartzite', 'galena': 'galena', 'cuprite': 'cuprite', 'hematite': 'hematite', 'fluorite': 'fluorite'}
PRODUCTS = ['quartzite', 'galena', 'cuprite', 'hematite', 'fluorite']
# D_shared section 6 renames, with the code letters whose slugs they apply to (quartzite `var` and the fidelity `ladder` are untouched)
RENAMED = {'var': ('wire', 'G'), 'rdw': ('read_during_write', 'G'), 'rung': ('step', 'CQ'), 'bulk': ('conduct', 'H'), 'bracket': ('bounding', 'H'),
           'pump': ('speed_sync', 'F'), 'dt': ('d_temp', 'F')}

def main():
    out = []
    def say(kind, *f):
        out.append((kind,) + f)
    rows = list(csv.DictReader(open(os.path.join(H, 'lithos/registry/keywords.tsv'), encoding='utf-8'), delimiter='\t', quoting=csv.QUOTE_NONE))
    reg = {}
    for r in rows:
        for w in r['word'].split(): reg.setdefault((r['product'], w), set()).add(r['position'])
    allow = set()
    ap = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'keywords_allow.tsv')
    if os.path.exists(ap):
        for r in csv.DictReader(open(ap, encoding='utf-8'), delimiter='\t'): allow.add((r['product'], r['word']))
    def registered(prod, w, positions=None):
        if (prod, w) in allow: return True       # classified false positive (user name, unit, path segment): keywords_allow.tsv
        for p in (prod, 'kernel'):
            ps = reg.get((p, w))
            if ps and (positions is None or ps & positions): return True
        return False
    md = open(os.path.join(H, 'lithos/03_syntax/grammar.ebnf.md'), encoding='utf-8').read()
    rules, _ = peg.load(md)
    KW = set(re.findall(r'"([a-z]+)"', md[md.index('KW          :='):md.index('NAME        :=')]))
    terminals = set(re.findall(r'"([a-z_]+)"', md.split('```peg', 1)[1].split('```', 1)[0]))
    def tables(prod):
        g = lambda pos: {w for (p, w), ps in reg.items() if p in ('kernel', prod) and pos in ps}
        return {'HEAD': g('head'), 'CLAUSE': g('clause') | g('callee'), 'QUAL': g('qualifier'), 'UNIT': None}
    tm = {p: peg.TreeMatcher(rules, tables(p)) for p in PRODUCTS}
    # 1a. CST words
    nblocks = 0
    for dp, dn, fn in os.walk(H):
        dn[:] = [d for d in dn if d != '1.0']   # the pages of 1.0 have a grammar of their own: tools/reference_grammar.py
        for f in sorted(fn):
            if not f.endswith('.md'): continue
            p = os.path.join(dp, f); rel = os.path.relpath(p, H)
            lines = open(p, encoding='utf-8', errors='replace').read().split('\n')
            i = 0
            while i < len(lines):
                m = re.match(r'^(\s*)(`{3,})\s*([A-Za-z0-9_+-]*)\s*$', lines[i])
                if not m: i += 1; continue
                fence, tag, ind, start = m.group(2), m.group(3).lower(), len(m.group(1)), i + 1
                j = i + 1
                while j < len(lines) and lines[j].strip() != fence: j += 1
                if tag in TAGS:
                    text = '\n'.join(x[ind:] if x[:ind].strip() == '' else x for x in lines[i + 1:j])
                    prod = TAGS[tag]; root = tm[prod].run_tree('file', text)
                    if root is not None:
                        nblocks += 1
                        declared = set(re.findall(r'\b([A-Za-z_][A-Za-z0-9_]*)\s*:(?!:)', text))
                        for n in root.walk():
                            if n.name == 'name': declared.update(re.findall(r'[A-Za-z_][A-Za-z0-9_]*', text[n.start:n.end])[:1])
                        for n in root.walk():
                            if n.name in ('clause', 'iclause'):
                                mm = re.match(r'(?:\s|//[^\n]*)*([A-Za-z][A-Za-z0-9_]*)', text[n.start:n.end])
                                if not mm: continue
                                w = mm.group(1)
                                if re.match(r'\s*[.\[]', text[mm.end() + n.start:]) or w in declared: continue   # a path or a declared name grouped as a clause by the PEG (arity is advisory)
                                if w in KW or w in terminals or w in ('within', 'in', 'forall'): continue
                                if not registered(prod, w, {'clause', 'callee', 'head', 'qualifier'}):
                                    say('unregistered', prod, w, f'{rel}:{start + text.count(chr(10), 0, n.start) + 1}', 'clause')
                i = j + 1
    # 1b. product grammar sections
    def section(path, start_re, end_re):
        t = open(os.path.join(H, path), encoding='utf-8').read().split('\n')
        s = next((k for k, L in enumerate(t) if re.match(start_re, L)), None)
        if s is None: return [], 0
        e = next((k for k in range(s + 1, len(t)) if re.match(end_re, t[k])), len(t))
        return t[s:e], s
    for prod, path, sr, er in [('hematite', 'hematite/HEMATITE_SPEC_part2.md', r'### 13\.1\b', r'### 13\.2\b'),
                               ('fluorite', 'fluorite/FLUORITE_SPEC_part2.md', r'### 5\.1\b', r'### 5\.2\b')]:
        body, off = section(path, sr, er); infence = False
        for k, L in enumerate(body):
            if L.strip().startswith('```'): infence = not infence; continue
            if not infence: continue
            for w in re.findall(r'"([A-Za-z][A-Za-z0-9_]*)"', L):
                if w in KW or w in terminals: continue
                if not registered(prod, w): say('unregistered', prod, w, f'{path}:{off + k + 1}', 'grammar section')
    qpath = 'quartzite/01_core_language/s02_lexical_structure_grammar_discipline_names_vocab/05_2_4_vocabulary.md'
    if os.path.exists(os.path.join(H, qpath)):
        for k, L in enumerate(open(os.path.join(H, qpath), encoding='utf-8').read().split('\n')):
            if L.startswith('**Std names**'): break           # std names are not keywords
            if not L.startswith('| ') or L.startswith('| ---') or L.startswith('| Group') or L.startswith('| Introducer'): continue
            cells = L.strip().strip('|').split(' | ')
            if len(cells) < 2: continue
            for span in re.findall(r'`([^`]+)`', cells[1]):
                for w in span.split():
                    w = w.strip(',.;:()')
                    if not re.match(r'^[a-z_][a-z0-9_]*$', w) or w in KW: continue
                    if not registered('quartzite', w): say('unregistered', 'quartzite', w, f'{qpath}:{k + 1}', '2.4 table')
    # 2. row hygiene
    bym = {}
    for r in rows:
        if not r['meaning'].strip(): say('meaning_empty', r['product'], r['word'], r['section'], '')
        if re.search(r'one of the (?:words listed|clause and argument words|record keys) |a \w+ clause word of the 2\.4 |; see \w+ 2\.4$', r['meaning']): say('meaning_caption', r['product'], r['word'], r['position'], r['meaning'][:60])
        bym.setdefault((r['product'], re.sub(r'^`[^`]+`: ', '', r['meaning'].strip())), set()).add(r['word'])
        others = [p_ for p_ in ('quartzite', 'galena', 'cuprite', 'hematite', 'fluorite') if p_ != r['product'] and re.search(r'\bin ' + p_ + r'\b', r['meaning'])]
        if others and r['product'] != 'kernel' and not re.search(r'\b' + r['product'] + r'\b', r['meaning']): say('meaning_foreign', r['product'], r['word'], r['position'], ','.join(others))
        if r['guess'] not in ('guessable', 'weak', 'fail'): say('guess_invalid', r['product'], r['word'], r['guess'], '')
        for nm in filter(None, r['near_miss'].split('|')):
            if nm.endswith(':'): continue
            if r['position'] in reg.get((r['product'], nm), set()): say('near_miss_registered', r['product'], nm, 'near miss of ' + r['word'], r['position'])
    # 2b. every registered (product, word) has a GLOSSARY term (HOLES-VETERAN-R3-09; term cells split on spaces, commas and backticks, parentheticals dropped)
    gl = {}
    for L in open(os.path.join(H, 'GLOSSARY.md'), encoding='utf-8').read().split('\n'):
        c = [x.strip() for x in L.strip().strip('|').split(' | ')] if L.startswith('| ') else []
        if len(c) < 4 or c[0] == 'Term': continue
        for w in re.split(r'[\s,`]+', re.sub(r'\([^)]*\)', '', c[0])):
            w = w.strip(':.').lstrip('.')
            if w: gl.setdefault(w, set()).update(x.strip() for x in c[2].split(','))
    for r in rows:
        for w in r['word'].split():
            g = gl.get(w, set())
            if 'all' not in g and ('all' if r['product'] == 'kernel' else r['product']) not in g: say('glossary_missing', r['product'], w, r['section'], '')
    for (prod, mean), ws in bym.items():
        if len(ws) > 1 and mean: say('meaning_copied', prod, ' '.join(sorted(ws))[:80], mean[:60], str(len(ws)))
    hom = open(os.path.join(H, 'lithos/03_syntax/3_a_retired_spellings.md'), encoding='utf-8').read()
    hom = hom[hom.find('### Homonyms'):] if '### Homonyms' in hom else ''
    homw = set(re.findall(r'`([A-Za-z_][A-Za-z0-9_]*)`', hom))
    kwmd = open(os.path.join(H, 'lithos/03_syntax/keywords.md'), encoding='utf-8').read()
    if '## Homonyms beside the 3.A table' in kwmd:      # the generated homonym section of keywords.md (gen_keywords.py)
        homw |= set(re.findall(r'^\| `([A-Za-z_][A-Za-z0-9_]*)` \|', kwmd.split('## Homonyms beside the 3.A table', 1)[1], re.M))
    prods_of = {}
    for (p, w) in reg:
        if p != 'kernel': prods_of.setdefault(w, set()).add(p)
    for w, ps in sorted(prods_of.items()):
        if len(ps) > 1 and w not in homw and not registered('kernel', w):
            say('homonym_unlisted', ','.join(sorted(ps)), w, '3.A Homonyms', '')
    # 1c. a control, jump or expression word of the peg block is never an item head (GRAM3-V-01): it is a terminal or a <LEAD> word
    pegb = md.split('```peg', 1)[1].split('```', 1)[0]
    ctl = set()
    for rn in ('control', 'jump', 'propagate', 'expr', 'deadline', 'implication', 'match_expr', 'if_expr'):
        mm = re.search(r'^' + rn + r'\s+:=(.*?)(?=^\S)', pegb, re.M | re.S)
        if mm: ctl |= set(re.findall(r'"([a-z_]+)"', re.sub(r'//[^\n]*', '', mm.group(1))))
    for r in rows:
        if r['position'] in ('head', 'head2') and set(r['word'].split()) & ctl:
            say('control_as_head', r['product'], r['word'], r['section'], 'a terminal of the peg block')
    # 3. slugs embedding renamed words
    for k, L in enumerate(open(os.path.join(H, 'CODES.md'), encoding='utf-8').read().split('\n'), 1):
        for code, slug in re.findall(r'^\| `([A-Z]\d{5}) ([a-z0-9_]+)`', L):
            for old, (new, letters) in RENAMED.items():
                if code[0] in letters and old in slug.split('_') and not (old == 'pump' and 'share' not in slug):
                    say('slug_embeds_renamed', code, slug, f'CODES.md:{k}', f'{old} -> {new}')
    counts = {}
    for o in out: counts[o[0]] = counts.get(o[0], 0) + 1
    hard = sum(v for k, v in counts.items() if k in ('unregistered', 'slug_embeds_renamed', 'control_as_head', 'meaning_caption', 'glossary_missing'))
    soft = sum(v for k, v in counts.items() if k not in ('unregistered', 'slug_embeds_renamed', 'meaning_caption', 'glossary_missing'))
    if not QUIET:
        for o in out:
            if o[0] in ('unregistered', 'slug_embeds_renamed', 'meaning_caption', 'glossary_missing'): print('KEYWORD', *o)
    if REP:
        with open(REP, 'w', encoding='utf-8') as fo:
            fo.write('kind\ta\tb\tc\td\n'); fo.write(''.join('\t'.join(map(str, o)) + '\n' for o in out))
    print('KEYWORDS rows=%d blocks=%d' % (len(rows), nblocks), ' '.join(f'{k}={v}' for k, v in sorted(counts.items())))
    sys.exit(1 if (hard or (STRICT and soft)) else 0)

threading.stack_size(200 * 1024 * 1024)   # Windows rejects 512 MiB (import patch, see README.md)
RC = [0]
def _run():
    try: main()
    except SystemExit as e: RC[0] = e.code if isinstance(e.code, int) else (0 if e.code is None else 1)
th = threading.Thread(target=_run); th.start(); th.join()
sys.exit(RC[0])
