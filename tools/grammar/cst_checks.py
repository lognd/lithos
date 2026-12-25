#!/usr/bin/env python3
"""CST checks of grammar.ebnf.md ("Checks on the CST"), run by check_grammar.py on every block that parses (D_shared 9.3 step 5).
Implemented: check 1 name case (`R10106 name_case_invalid`), check 3 terminators (`R10211 terminator_mismatch`, rule T of 3.1 principle 6),
check 5 declaration lists (L2, `R10201`; reserved parameter names, `R10102`), check 6 spread order (L6, `R10210`) and `correlated` size (L7, `R10201`), check 9 wave lanes (`R10320 wave_lanes_ragged`), check 10 units (`R10103`, `R25313`).
check 7 galena `params` placement only (`R10201`, galena 6.4, N14-L140).
Not implemented here (stage 1 checks of `regolith-syntax`): 2 CODE position, 4 clause arity, 7 clause repetition (beyond the galena `params` clause), 11 struct literals, 12 operator trivia.
Each check returns (code_and_slug, offset, message)."""
import re
VALUE_NAME = re.compile(r'[a-z][a-z0-9_]*$')
TYPE_NAME = re.compile(r'[A-Z][A-Za-z0-9]*$')
VENDOR_NAME = re.compile(r'[A-Za-z][A-Za-z0-9_]*$')
# heads that declare a type: the name is capitalized, or a lowercase builtin-style name (quartzite unit and register words)
TYPE_HEADS = {'layout', 'enum', 'flags', 'error', 'unit', 'type', 'struct', 'union', 'proto', 'kind', 'record', 'Medium', 'register', 'group', 'regmap', 'memmap', 'interface'}

HEADWORD = re.compile(r'(?:\s|//[^\n]*)*([A-Za-z][A-Za-z0-9_]*)')
HEAD2WORD = re.compile(r'(?:\s|//[^\n]*)*([A-Za-z][A-Za-z0-9_]*)[ \t]+([A-Za-z][A-Za-z0-9_]*)')
HEADSTR = re.compile(r'(?:\s|//[^\n]*)*[A-Za-z][A-Za-z0-9_]*\s*"[^"\n]*"\s*([A-Za-z][A-Za-z0-9_]*)')
RESERVED = set('and or not in before after implies true false none auto use let const orelse catch try else within'.split())
def item_heads(node, src, heads):
    """the head of an item: its <HEAD2> entry when it starts with one (`interrupt fn`; `heads` holds the two-word entries),
    else its one head word; `export "C" fn` adds the head written after the string (grammar rule head_word)"""
    m2 = HEAD2WORD.match(src, node.start)
    if m2 and (m2.group(1) + ' ' + m2.group(2)) in heads: return [m2.group(1) + ' ' + m2.group(2)]
    m = HEADWORD.match(src, node.start)
    if not m or m.group(1) not in heads: return []
    out = [m.group(1)]
    ms = HEADSTR.match(src, node.start)
    if ms and ms.group(1) in heads: out.append(ms.group(1))
    return out
def past_trivia(src, i):
    """the offset of the first character at or after i that is not trivia (GRAM4-N-17: a finding is located on its own line)"""
    m = re.compile(r'(?:\s|//[^\n]*)*').match(src, i)
    return m.end() if m else i

LIT = re.compile(r'(?:0x[0-9A-Fa-f_]+|0b[01_]+|[0-9][0-9_]*(?:\.[0-9][0-9_]*)?(?:[eE][+-]?[0-9]+)?)')
SYM = re.compile(r'%|[A-Za-z][A-Za-z0-9_]*(?:\^[0-9]+)?')
SI = set('y z a f p n u m k M G T P'.split()); BIN = ('Ki', 'Mi', 'Gi', 'Ti')
BARE_PREFIX = re.compile(r'[yzafpnumkMGTP][0-9]*$')
SPEC = re.compile(r'(?<!\\)\{[a-z][a-z0-9_]*(?:\.[A-Za-z0-9_]+)*:(?:\.[0-9]+)?([A-Za-z%][A-Za-z0-9_%]*|\[[^"\\\n{}\[\]]+\])\}')   # the unit of an interpolation spec (lithos 3.2 Strings; CST check 10)
def load_units(path):
    """registry/units.tsv: symbol -> set of prefix families ('si', 'binary')."""
    out = {}
    for line in open(path, encoding='utf-8').read().split('\n')[1:]:
        c = line.split('\t')
        if len(c) >= 3 and c[0]: out[c[0]] = set(x for x in c[2].split(',') if x != 'none')
    return out
def unit_known(sym, units):
    """grammar.ebnf.md CST check 10: whole symbol (a power included, `Nm^3`) first, then the symbol without its power,
    then one binary prefix on a `binary` symbol, then one SI prefix on an `si` symbol."""
    if sym in units: return True
    base = sym.split('^')[0]
    if base in units: return True
    for b in BIN:
        if base.startswith(b) and 'binary' in units.get(base[len(b):], ()): return True
    return len(base) > 1 and base[0] in SI and 'si' in units.get(base[1:], ())
def unit_syms(node, src):
    t = src[node.start:node.end]
    if node.name == 'UNIT_EXPR': return [s for s in SYM.findall(t)]
    m = LIT.match(t); rest = t[m.end():] if m else ''
    if rest.startswith('['): return SYM.findall(rest[1:-1])
    return [rest] if rest else []

GRANTS = {   # grammar.ebnf.md, Restrictions by product, "Forms by product": form -> the products that have it
    'if': ('quartzite', 'galena'), 'match': ('quartzite', 'galena'), 'for': ('quartzite', 'galena', 'cuprite'),
    'while': ('quartzite',), 'loop': ('quartzite',), 'within': ('quartzite',), 'after': ('quartzite',),
    'return': ('quartzite',), 'break': ('quartzite',), 'continue': ('quartzite',),
    'a lambda': ('quartzite', 'galena'), '$': ('quartzite',), 'try': ('quartzite',), 'await': ('quartzite',),
    'with': ('quartzite',), 'a set pattern': ('quartzite',), 'commit': ('quartzite',), 'migrate': ('quartzite',), 'orelse': ('quartzite', 'galena'), 'catch': ('quartzite', 'galena'),
    '#( )': ('galena',), ':=': ('quartzite', 'galena'), 'a compound assignment': ('quartzite', 'galena'), 'an assignment': ('quartzite', 'galena', 'cuprite'), 'a state bracket': ('quartzite',)}
HANDLER = re.compile(r'(?:\s|//[^\n]*)*(orelse|catch)\b')   # the word between an operand and its handler
def restricted_forms(root, src, product):
    out = []
    def first_word(n):
        m = re.compile(r'(?:\s|//[^\n]*)*([A-Za-z_$#:=+*|%-]+)').match(src, n.start)
        return m.group(1) if m else ''
    for n in root.walk():
        f = None
        if n.name in ('control', 'jump'): f = re.match(r'[a-z]*', first_word(n)).group(0)
        elif n.name == 'if_expr': f = 'if'
        elif n.name == 'match_expr': f = 'match'
        elif n.name == 'lambda': f = 'a lambda'
        elif n.name == 'query': f = 'a `select` query'
        elif n.name == 'elab': f = '#( )'
        elif n.name == 'states': f = 'a state bracket'
        elif n.name == 'set_pat': f = 'a set pattern'
        elif n.name == 'commit_group': f = 'commit'
        elif n.name == 'migrate_group': f = 'migrate'
        elif n.name == 'assign_op':
            op = src[n.start:n.end].strip(); f = 'an assignment' if op == '=' else (':=' if op == ':=' else 'a compound assignment')
        elif n.name == 'propagate' and first_word(n) in ('try', 'await'): f = first_word(n)
        elif n.name == 'expr' and len([k for k in n.kids if k.name in ('propagate', 'brace')]) > 1: f = HANDLER.match(src, n.kids[0].end).group(1)
        elif n.name == 'primary' and src[n.start:n.end].strip() == '$': f = '$'
        elif n.name == 'postfix' and n.kids and re.match(r'(?:\s|//[^\n]*)*with\b', src[n.kids[0].end:n.end]): f = 'with'
        if f in GRANTS and product not in GRANTS[f]:
            shown = f if f[:2] in ('a ', 'an') else '`' + f + '`'
            out.append(('R10201 syntax_unexpected', n.start, f'{shown} is not a form of {product}; it exists in {", ".join(GRANTS[f])} only (grammar, Restrictions by product).'))
    return out

RKM_OR_R = re.compile(r'[0-9]+(?:\.[0-9]+)?(?:R(?![A-Za-z0-9_])|[RkKMG][0-9])')   # `220R`, `4k7`, `2R2`
NORETURN_SET = re.compile(r'(?<=[A-Za-z0-9_>\])])[ \t]*![ \t]*(?:noreturn(?![A-Za-z0-9_])|\([ \t]*noreturn[ \t]*\))')

def check(root, src, heads, rows_heads, stmt_heads=frozenset(), units=None, code_heads=frozenset(), record_heads=frozenset(), bind_heads=frozenset(), declare_heads=frozenset(), product=None):
    found = restricted_forms(root, src, product) if product else []
    parent = {}
    for n in root.walk():
        for k in n.kids: parent[id(k)] = n
    # 1. name case
    for it in root.find('item'):
        hs = item_heads(it, src, heads)
        named = [k for k in it.kids if k.name == 'named']
        if not named: continue
        names = [k for k in named[0].kids if k.name == 'name']
        if not names: continue
        nm = [k for k in names[0].kids if k.name == 'NAME']
        if not nm: continue
        w = nm[0].text(src)
        is_type = bool(set(hs) & TYPE_HEADS)
        vendor = 'register' in hs and VENDOR_NAME.match(w)    # register names keep the vendor's case (lithos 3.2, quartzite 2.1)
        ok = (not w.startswith('_')) and (VALUE_NAME.match(w) or (is_type and TYPE_NAME.match(w)) or vendor)
        if not ok:
            fix = re.sub(r'(?<!^)([A-Z])', r'_\1', w.lstrip('_')).lower() if not is_type else w.lstrip('_')[:1].upper() + w.lstrip('_')[1:]
            found.append(('R10106 name_case_invalid', nm[0].start, f'`{w}` is declared in a {"type" if is_type else "value"} position. Rename it `{fix}`.'))
    # 3. terminators (rule T, 3.1 principle 6): T1 `head name ..` is a declaration (`;` or its `}`); any other `key: value` entry,
    # a head-word key included (`derating: none;`), follows its body: `,` in a record body, `;` in a rows, statements or code body,
    # the last entry before `}` of a `;` body included; in a code body (`fn`, `task`) a `key: value` entry is R10201 (fix-it `key = value;`)
    semi_heads = rows_heads | stmt_heads | code_heads
    STOP = ('item', 'keyed', 'brace', 'file', 'statement', 'node', 'control', 'if_expr', 'match_arm', 'lambda', 'elem', 'narg', 'parg', 'param')   # `param`: a port attribute record (galena 6.3, GA-40) is a record, never the head's body (PK3D574)
    def body_owner(br):
        par = parent.get(id(br)); via_clause = False
        while par is not None and par.name not in STOP:
            via_clause = via_clause or par.name in ('clause', 'iclause', 'clause_arg')
            par = parent.get(id(par))
        return par, via_clause
    code_memo = {}
    def in_code(node):
        p_ = parent.get(id(node))
        while p_ is not None and p_.name != 'brace': p_ = parent.get(id(p_))
        return p_ is not None and is_code(p_)
    def is_code(br):
        if id(br) not in code_memo:
            par, via = body_owner(br)
            if par is None: r_ = False
            elif par.name == 'item': r_ = (not via) and bool(set(item_heads(par, src, heads)) & code_heads)
            elif par.name in ('control', 'if_expr', 'match_arm'): r_ = in_code(par)
            elif par.name == 'keyed': r_ = bool(re.match(r'[A-Za-z_][A-Za-z0-9_]*\s*\{', re.sub(r'//[^\n]*', '', src[par.start:par.end]).strip())) and in_code(par)
            else: r_ = False
            code_memo[id(br)] = r_
        return code_memo[id(br)]
    for br in root.find('brace'):
        par, via_clause = body_owner(br)
        if par is None or par.name not in ('item', 'keyed', 'control', 'if_expr', 'match_arm', 'param'): continue   # a `param` brace: record, `,` entries
        inherited = par.name != 'item' and is_code(br)          # a control, if, match-arm or `name { }` body inside a code body
        if par.name in ('control', 'if_expr', 'match_arm') and not inherited: continue
        hs_ = set(item_heads(par, src, heads)) if (par.name == 'item' and not via_clause) else set()   # a clause-argument brace is a record
        semi = bool(hs_ & semi_heads) or inherited; code = bool(hs_ & code_heads) or inherited; declared_record = bool(hs_ & (record_heads | rows_heads))
        ents = [k for k in br.kids if k.name == 'entry']
        for en in ents:
            kd = [k for k in en.kids if k.name == 'keyed']
            st = [k for k in en.kids if k.name == 'statement']
            mrel = re.match(r'\s*([a-z_][a-z0-9_]*)\s*(<=|>=|==|!=|<|>)', re.sub(r'//[^\n]*', '', st[0].text(src))) if st else None
            if st and declared_record and par.name == 'item' and mrel:          # `dp <= 200kdPa;` lost its `:` (a flag word such as `rw,` is legal)
                t = re.sub(r'//[^\n]*', '', st[0].text(src)).strip()
                found.append(('R10201 syntax_unexpected', st[0].start, f'`{t[:30]}` is not an entry of a record or rows body.' +
                              f' Write `{mrel.group(1)}: {t[len(mrel.group(1)):].strip()}`.'))
                continue
            if st and semi and (par.name == 'item' or inherited):
                t = re.sub(r'//[^\n]*', '', st[0].text(src)).rstrip()
                seps = [k for k in st[0].kids if k.name == 'sep']
                if re.match(r'\s*[A-Za-z_][A-Za-z0-9_.\[\]]*\s*(=(?!=)|\+=|-=|\*=|:=|\+\|=|-\|=|\*\|=|\+%=|-%=)', t) and seps and not seps[-1].text(src).strip() and not t.endswith('}'):
                    found.append(('R10201 syntax_unexpected', st[0].end, f'`{t.strip()[:30]}` is a statement. Add `;`.'))
                continue
            if not kd: continue
            ktxt = re.sub(r'//[^\n]*', '', src[kd[0].start:kd[0].end]).strip()
            kw = re.compile(r'(?:\s|//[^\n]*)*([A-Za-z_][A-Za-z0-9_]*)').match(src, kd[0].start)
            seps = [k for k in kd[0].kids if k.name == 'sep']
            got = seps[-1].text(src).strip() if seps else ''
            if kw and kw.group(1) in heads and re.match(r'[A-Za-z][A-Za-z0-9_]*[ \t]+[A-Za-z_]', ktxt):   # T1: `head name ..`
                if got == ',' and not ktxt.rstrip(',').rstrip().endswith('}'):
                    found.append(('R10211 terminator_mismatch', seps[-1].end - 1, f'`{kw.group(1)} ..` is a declaration and ends with `;`, not `,`.'))
                continue
            if re.match(r'[A-Za-z_][A-Za-z0-9_]*\s*\{', ktxt): continue          # `name { .. }` block entry: complete at its `}`
            if code:
                k0 = kw.group(1) if kw else 'key'
                found.append(('R10201 syntax_unexpected', kd[0].start, f'`{ktxt[:30]}` is a record entry in a statement body. Write `{k0} = {ktxt.split(":", 1)[1].strip().rstrip(";,").strip() if ":" in ktxt else "value"};`.'))
                continue
            want = ';' if (semi or (kw and kw.group(1) in rows_heads)) else ','     # a rows line (hematite `body: ..;`) is a row
            if got in (',', ';') and got != want:
                found.append(('R10211 terminator_mismatch', seps[-1].end - 1,
                              f'`{ktxt[:30]}` is a {"row" if want == ";" else "record entry"} and ends with `{want}`, not `{got}`.'))
            elif got == '' and want == ';' and not ktxt.endswith('}'):
                found.append(('R10211 terminator_mismatch', kd[0].end, f'`{ktxt[:30]}` is a row and ends with `;`, the last row included.'))
    # 5a. a parameter of a `params = declare` head is never one of the 19 reserved words (R10102)
    for it in root.find('item'):
        if not (set(item_heads(it, src, heads)) & declare_heads): continue
        nmd = [k for k in it.kids if k.name == 'named']
        for lst in [k for k in (nmd[0].kids if nmd else []) if k.name in ('params', 'elab')]:
            for pa in [k for k in lst.kids if k.name in ('param', 'elab_arg')]:
                mw = re.compile(r'(?:\s|//[^\n]*)*([A-Za-z_][A-Za-z0-9_]*)\s*:').match(src, pa.start)
                if mw and mw.group(1) in RESERVED:
                    found.append(('R10102 reserved_word_as_name', mw.start(1), f'`{mw.group(1)}` is a reserved word and cannot name a parameter. Rename it `{mw.group(1)}_`.'))
    # 5b. L2 on an arrow node: `e -> run t() budget c;`
    for nd in root.find('node'):
        cl = [k for k in nd.kids if k.name == 'clause']
        mw = HEADWORD.match(src, cl[0].start) if cl else None
        if mw and mw.group(1) in bind_heads and not any(n.name == 'call_args' for n in cl[0].walk()):
            found.append(('R10201 syntax_unexpected', cl[0].end, f'`{cl[0].text(src).strip()[:30]}` is bound without its argument list. Write `()` after the name (L2).'))
    # 5. declaration lists (L2): a head registered `params = bind` writes `( )` on its callee, even when empty (`inst u = m();`)
    for it in root.find('item'):
        if not (set(item_heads(it, src, heads)) & bind_heads): continue
        t = re.sub(r'//[^\n]*', lambda m_: ' ' * len(m_.group(0)), src[it.start:it.end]); eq = re.search(r'=(?!=)', t)   # comments blanked, offsets kept
        if not eq:                                                   # `run t() every 1ms;`: the name takes `( )` itself
            nmd = [k for k in it.kids if k.name == 'named']
            if nmd and not any(k.name == 'params' for k in nmd[0].kids):
                found.append(('R10201 syntax_unexpected', nmd[0].start, f'`{nmd[0].text(src).strip()[:30]}` is bound without its argument list. Write `()` after the name (L2).'))
            continue
        pf = [n for n in it.walk() if n.name == 'postfix' and n.start >= it.start + eq.end()]
        if pf and not any(k.name == 'call_args' for k in pf[0].kids):
            found.append(('R10201 syntax_unexpected', pf[0].end, f'`{pf[0].text(src).strip()[:30]}` is bound without its port list. Write `()` after it (L2).'))
    # 6b. L7: a `correlated { }` list holds two or more members
    for kd in root.find('keyed'):
        m7 = re.match(r'\s*correlated\s*\{([^{}]*)\}', src[kd.start:kd.end])
        if m7 and len([x for x in re.sub(r'//[^\n]*', '', m7.group(1)).split(',') if x.strip()]) < 2:
            found.append(('R10201 syntax_unexpected', kd.start, '`correlated { }` holds two or more members (L7). Name the second member or delete the line.'))
    # 9. wave lanes (`R10320 wave_lanes_ragged`): lane := signal ["<-" name] spaces wave_char+; lanes separated by `;`; equal length
    for it in root.find('item'):
        if 'wave' not in item_heads(it, src, heads): continue
        mm = re.search(r'=\s*"((?:[^"\\]|\\.)*)"', src[it.start:it.end])
        if not mm: continue
        body = re.sub(r'\\(.)', r'\1', mm.group(1)); lens = []
        for lane in body.split(';'):
            lm = re.match(r'\s*([A-Za-z_][A-Za-z0-9_.]*)(?:<-[A-Za-z_][A-Za-z0-9_.]*)?\s+(\S+)\s*$', lane)
            if lm: lens.append((lm.group(1), len(lm.group(2))))
        if len({n for _, n in lens}) > 1:
            found.append(('R10320 wave_lanes_ragged', it.start + mm.start(1), 'wave lanes differ in length: ' + ', '.join(f'{a} {n}' for a, n in lens) + '. Pad the short lanes.'))
    # 10. units (grammar.ebnf.md CST check 10): every unit symbol is in registry/units.tsv
    if units is not None:
        units = dict(units, **{a: set() for a in re.findall(r'\bunit\s+([A-Za-z][A-Za-z0-9_]*)\s*=', src)})   # module `unit` aliases of this file
        cands = [(n.start, src[n.start:n.end], s) for n in root.walk() if n.name in ('NUMBER', 'UNIT_EXPR') for s in unit_syms(n, src)]
        cands += [(n.start + m.start(1), m.group(1), s) for n in root.walk() if n.name == 'STRING' for m in SPEC.finditer(src, n.start, n.end)
                  for s in (SYM.findall(m.group(1)[1:-1]) if m.group(1).startswith('[') else [m.group(1)])]   # a string's format spec (GRM16-03)
        for pos, tok, s in cands:
                if unit_known(s, units): continue
                if product == 'quartzite' and RKM_OR_R.match(src, pos): continue   # Q20308 / Q20315 take the token at stage 2 (N14-Q182)
                if BARE_PREFIX.match(s.split('^')[0]):
                    found.append(('R10103 unit_bare_si_prefix', pos, f'`{tok}` has an SI prefix and no unit. Write the unit (`4.7kohm`, `100kHz`).'))
                else:
                    b_ = s.split('^')[0]
                    noprefix = [u for u in units if len(b_) > 1 and b_[0] in SI and u == b_[1:] and 'si' not in units[u]]
                    lowpre = [u for u in units if len(b_) > 1 and b_[0].lower() in SI and b_[0] not in SI and u == b_[1:] and 'si' in units[u]]
                    near = sorted(u for u in units if u.lower() == s.lower() or (len(s) > 1 and s[0] in SI and u.lower() == s[1:].lower() and 'si' in units[u]))
                    if noprefix: hint = f' `{noprefix[0]}` takes no prefix.'
                    elif lowpre: hint = f' Did you mean `{b_[0].lower() + lowpre[0]}`?'
                    else: hint = f' Did you mean `{s[0] + near[0] if near and near[0].lower() == s[1:].lower() else near[0]}`?' if near else ' Write a unit of the table (lithos 4.3) or a bracketed compound.'
                    found.append(('R25313 unit_unknown', pos, f'`{s}` is not a unit symbol.' + hint))
    # `Q10339 spelling_bang_noreturn` (N14-Q182): a check on the parsed tree; the error set is the single name `noreturn`
    if product == 'quartzite':
        plain = re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', lambda m_: ' ' * len(m_.group(0)), src)
        for mn in NORETURN_SET.finditer(plain):
            found.append(('Q10339 spelling_bang_noreturn', mn.start() + mn.group(0).index('!'), 'the error set is `noreturn` alone. Write `-> noreturn`.'))
    # 16. state bracket exits (rule X9): an exit in a state bracket with no arrow of the normal return
    for st in root.find('states'):
        ex = [k for k in st.kids if k.name == 'on_exit']
        if ex and '->' not in src[st.start:ex[0].start]:
            found.append(('R10201 syntax_unexpected', ex[0].start, 'an exit needs the arrow of the normal return in its bracket.'))
    # 6. spread (L6): at most one `..x` per list, written first
    for lst in [n for n in root.walk() if n.name in ('call_args', 'brace', 'list', 'params')]:
        items = [k for k in lst.kids if k.name in ('parg', 'narg', 'entry', 'elem', 'param', 'arg')]
        sp = [j for j, k in enumerate(items) if src[k.start:k.end].lstrip().startswith('..') and not src[k.start:k.end].lstrip().startswith('...')]
        if len(sp) > 1 or (sp and sp[0] != 0):
            k = items[sp[-1] if len(sp) > 1 else sp[0]]
            found.append(('R10210 argument_positional_after_named', k.start, 'a spread `..x` is written first and once in a list (L6).'))
    # 8. `()` as a type or value is the refusal production refuse_unit_parens of the PEG (`R10208 unit_type_parens`)
    # 7 (galena `params` clause only; the rest of check 7 is a stage 1 check of `regolith-syntax`): a galena `params(..)` in clause position
    # (after a name, `)`, `]` or a string) not directly after `impl vendor "<sv module>"` is `R10201 syntax_unexpected` (galena 6.4; N14-L140)
    if product == 'galena':
        bare = re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"', lambda m_: m_.group(0) if m_.group(0).startswith('"') else ' ' * len(m_.group(0)), src)
        for mp in re.finditer(r'(?<![A-Za-z0-9_.])params\s*\(', bare):
            pre = bare[:mp.start()].rstrip()
            if not pre or not (pre[-1].isalnum() or pre[-1] in '_)]"'): continue   # a call `x = params(..)` is no clause
            if re.search(r'(?<![A-Za-z0-9_])(fn|if|elif|else|then|return|and|or|not|let|const|var|match|in|for|while|assert|assume)$', pre): continue   # after a keyword `params` is a name, not a clause (GLV24-05, N14-L145)
            if re.search(r'(?<![A-Za-z0-9_])impl\s+vendor\s+"(?:[^"\\\n]|\\.)*"$', pre): continue
            found.append(('R10201 syntax_unexpected', mp.start(), '`params(..)` follows `impl vendor "<sv module>"` only (galena 6.4). Move it after that clause or delete it.'))
    return sorted(((c_, past_trivia(src, o_), m_) for c_, o_, m_ in found), key=lambda f_: f_[1])
