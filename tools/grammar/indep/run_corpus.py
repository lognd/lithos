"""Run the closed PEG of lithos grammar.ebnf.md over the spec fences and the conformance corpus.

    python -I tools/grammar/check_grammar.py <repo_root> [--md OUT] [--rs-probe EXE] [--list]
        [--extra DIR ...] [--only fences|corpus|extra] [--jobs N] [--json-out OUT]

The grammar is loaded from the `peg` fence of docs/spec/lithos/03_syntax/grammar.ebnf.md and the
tables from docs/spec/lithos/registry/keywords.tsv. Prints one SUMMARY line; exits 1 when the
grammar is not closed or any input disagrees with its expectation (the spec is the subject under
test here, so exit 1 is the normal state until the findings are fixed).

`--rs-probe EXE` compares with regolith-syntax: EXE reads `<product>\\t<path>` lines on stdin and
prints `<path>\\t<code|OK>\\t<line>:<col>\\t<level>` (a 20-line Rust program over `regolith_syntax::parse`).
"""
import concurrent.futures
import json
import os
import re
import subprocess
import sys
import tempfile
import threading

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import peg  # noqa: E402
import spec_inputs as si  # noqa: E402

GRAMMAR = 'docs/spec/lithos/03_syntax/grammar.ebnf.md'
KEYWORDS = 'docs/spec/lithos/registry/keywords.tsv'
CODES = 'docs/spec/CODES.md'
TABLES = {'HEAD', 'HEAD2', 'NAMELESS', 'LEAD', 'FOREIGN_HEAD', 'CLAUSE', 'QUAL', 'UNIT'}
CODE_SLUG = re.compile(r'`([A-Z]\d{5}) ([a-z0-9_]+)`')

_STATE = {}


def read(path):
    with open(path, 'rb') as f:
        return f.read().decode('utf-8', errors='surrogateescape')


def peg_codes(g):
    out = {'R10101', 'R10201', 'R10212'}
    for n, note in g.notes.items():
        if n.startswith('refuse_'):
            out.update(m.group(1) for m in peg.CODE_RE.finditer(note))
    return out


def grammar_findings(root, g):
    f = [('closure',) + x for x in g.check_closure('file', TABLES)]
    for n in g.postfix_q:
        f.append(('notation', 'postfix_question', n, 'postfix `?` is used but the Notation defines only `[e]`'))
    registered = {}
    codes_md = os.path.join(root, CODES)
    if os.path.exists(codes_md):
        for m in CODE_SLUG.finditer(read(codes_md)):
            registered.setdefault(m.group(1), m.group(2))
    for n, note in g.notes.items():
        if not n.startswith('refuse_'):
            continue
        cm = list(peg.CODE_RE.finditer(note))
        if not cm and not peg.NEAR_RE.search(note):
            f.append(('refusal', 'no_code', n, 'refusal note names no code'))
        for m in cm:
            if registered and registered.get(m.group(1)) != m.group(2):
                f.append(('refusal', 'code_unregistered', n, '%s %s (CODES.md: %s)' % (
                    m.group(1), m.group(2), registered.get(m.group(1)))))
    return f


def _init(root):
    g = peg.load_grammar(peg.extract_peg(read(os.path.join(root, GRAMMAR))))
    rows = si.load_rows(read(os.path.join(root, KEYWORDS)))
    _STATE.update(g=g, rows=rows, parsers={}, codes=peg_codes(g))


def parser_for(product, profile):
    key = (product, profile)
    ps = _STATE['parsers']
    if key not in ps:
        ps[key] = peg.Parser(_STATE['g'], si.build_tables(_STATE['rows'], product, profile))
    return ps[key]


def run_one(item):
    """item: dict(id, product, profile, text, exp=(kind, code, line, col)). Returns a result dict."""
    p = parser_for(item['product'], item['profile'])
    text = item['text']
    res = p.parse(text)
    d = p.diagnose(text, res)
    out = dict(id=item['id'], product=item['product'], exp=item['exp'], ok=d is None)
    if d is not None:
        line, col = si.line_col(text, d.pos)
        out.update(code=d.code, slug=d.slug, line=line, col=col, rule=d.rule, detail=d.detail,
                   snippet=text.split('\n')[line - 1][:100] if line <= text.count('\n') + 1 else '')
    out['verdict'] = verdict(out)
    return out


def verdict(r):
    kind, code, line, col = r['exp']
    if kind == 'accept':
        return 'pass' if r['ok'] else 'refused'
    if kind == 'stage1_other':
        return 'other_parses' if r['ok'] else 'other_refused'
    if r['ok']:
        return 'accepted'
    if r['code'] != code:
        return 'wrong_code'
    if r['line'] != line or (col is not None and r['col'] != col):
        return 'wrong_pos'
    return 'pass'


def _worker_init(root):
    sys.setrecursionlimit(1000000)
    _init(root)


def _run_threaded(item):
    box = {}

    def go():
        try:
            box['r'] = run_one(item)
        except RecursionError:
            box['r'] = dict(id=item['id'], product=item['product'], exp=item['exp'], ok=False,
                            code='-', line=0, col=0, verdict='crash', detail='recursion')
    threading.stack_size(200 * 1024 * 1024)
    t = threading.Thread(target=go)
    t.start()
    t.join()
    return box['r']


def collect_fences(root):
    items = []
    spec = os.path.join(root, 'docs', 'spec')
    for d, ds, fs in os.walk(spec):
        ds.sort()
        for f in sorted(fs):
            if not f.endswith('.md'):
                continue
            path = os.path.join(d, f)
            rel = os.path.relpath(path, root).replace('\\', '/')
            for fe in si.fences(read(path)):
                pt = si.product_of_tag(fe.tag)
                if not pt:
                    continue
                ann = si.annotation(fe.text)
                if ann is None:
                    exp = ('accept', None, None, None)
                elif ann[0] in _STATE['codes']:
                    exp = ('refuse', ann[0], ann[1], None)
                else:
                    exp = ('stage1_other', ann[0], ann[1], None)
                items.append(dict(id='%s:%d' % (rel, fe.line), src='fence', product=pt[0], profile=pt[1],
                                  text=fe.text, exp=exp, ext='.qzp' if fe.tag == 'qzp' else None,
                                  line0=fe.line, tag=fe.tag))
    return items


def collect_dir(root, top, src_kind, cases):
    items = []
    base = os.path.join(root, top)
    for d, ds, fs in os.walk(base):
        ds[:] = sorted(x for x in ds if not x.startswith('.'))
        for f in sorted(fs):
            pt = si.product_of_ext(os.path.splitext(f)[1])
            if not pt:
                continue
            path = os.path.join(d, f)
            rel = os.path.relpath(path, root).replace('\\', '/')
            text = read(path)
            exp = ('accept', None, None, None)
            if cases:
                case = d
                while case.startswith(base) and not os.path.exists(os.path.join(case, 'expect.toml')):
                    case = os.path.dirname(case)
                if os.path.exists(os.path.join(case, 'expect.toml')):
                    crel = os.path.relpath(case, root).replace('\\', '/')
                    e = si.parse_expect(read(os.path.join(case, 'expect.toml')))
                    exp = si.expectation(rel, crel, e, _STATE['codes'])
            ann = si.annotation(text)
            if ann is not None:
                exp = ('refuse' if ann[0] in _STATE['codes'] else 'stage1_other', ann[0], ann[1], None)
            items.append(dict(id=rel, src=src_kind, product=pt[0], profile=pt[1], text=text, exp=exp,
                              path=path))
    return items


def rs_compare(probe, items, results):
    tmp = tempfile.mkdtemp(prefix='peg_rs_')
    lines, pathmap = [], {}
    for i, it in enumerate(items):
        path = it.get('path')
        if path is None:
            ext = it.get('ext') or {v[0]: k for k, v in si.EXT.items() if not v[1]}[it['product']]
            path = os.path.join(tmp, 'f%05d%s' % (i, ext))
            with open(path, 'w', encoding='utf-8', errors='surrogateescape', newline='') as fh:
                fh.write(it['text'])
        pathmap[path] = it['id']
        lines.append('%s\t%s' % (it['product'], path))
    out = subprocess.run([probe], input='\n'.join(lines) + '\n', capture_output=True, text=True,
                         encoding='utf-8', errors='replace').stdout
    rs = {}
    for ln in out.split('\n'):
        parts = ln.split('\t')
        if len(parts) >= 3 and parts[0] in pathmap:
            rs[pathmap[parts[0]]] = (parts[1], parts[2])
    for r in results:
        got = rs.get(r['id'])
        if got is None:
            r['rs'] = 'missing'
            continue
        r['rs_code'], r['rs_at'] = got
        peg_c = 'OK' if r['ok'] else r['code']
        if got[0] == peg_c:
            same_line = got[0] == 'OK' or got[1].split(':')[0] == str(r['line'])
            r['rs'] = 'agree' if same_line else 'agree_code_other_line'
        elif got[0] == 'OK':
            r['rs'] = 'peg_only_refuses'
        elif peg_c == 'OK':
            r['rs'] = 'rs_only_refuses'
        else:
            r['rs'] = 'both_refuse_differ'


def main(argv):
    args = list(argv[1:])
    if not args or args[0].startswith('-'):
        print(__doc__)
        return 2
    root = os.path.abspath(args.pop(0))
    md_out = rs_probe = None
    only, extra, jobs, listing = None, [], os.cpu_count() or 2, False
    while args:
        a = args.pop(0)
        if a == '--md':
            md_out = args.pop(0)
        elif a == '--rs-probe':
            rs_probe = args.pop(0)
        elif a == '--only':
            only = args.pop(0)
        elif a == '--extra':
            extra.append(args.pop(0))
        elif a == '--jobs':
            jobs = int(args.pop(0))
        elif a == '--list':
            listing = True
        elif a == '--json-out':
            _STATE['json_out'] = args.pop(0)
        else:
            print('unknown argument ' + a)
            return 2
    _init(root)
    gf = grammar_findings(root, _STATE['g'])
    items = []
    if only in (None, 'fences'):
        items += collect_fences(root)
    if only in (None, 'corpus'):
        items += collect_dir(root, 'conformance', 'corpus', True)
    if only in (None, 'extra'):
        for e in extra:
            items += collect_dir(root, e, 'extra', False)
    slim = [{k: it[k] for k in ('id', 'product', 'profile', 'text', 'exp')} for it in items]
    if jobs > 1:
        with concurrent.futures.ProcessPoolExecutor(jobs, initializer=_worker_init, initargs=(root,)) as ex:
            results = list(ex.map(_run_threaded, slim, chunksize=8))
    else:
        sys.setrecursionlimit(1000000)
        results = [_run_threaded(x) for x in slim]
    for it, r in zip(items, results):
        r['src'] = it['src']
    if rs_probe:
        rs_compare(rs_probe, items, results)
    summary = {}
    for r in results:
        k = '%s.%s' % (r['src'], r['verdict'])
        summary[k] = summary.get(k, 0) + 1
        if 'rs' in r:
            k = 'rs.%s' % r['rs']
            summary[k] = summary.get(k, 0) + 1
    summary['grammar_rules'] = len(_STATE['g'].rules)
    summary['grammar_findings'] = len(gf)
    for x in gf:
        print('GRAMMAR %s' % ' '.join(str(y) for y in x))
    if listing:
        for r in results:
            if r['verdict'] != 'pass':
                print(fmt_row(r))
    if md_out:
        write_md(md_out, gf, results, summary)
    if _STATE.get('json_out'):
        with open(_STATE['json_out'], 'w', encoding='utf-8') as fh:
            json.dump(dict(grammar=gf, results=results, summary=summary), fh, indent=0)
    print('SUMMARY ' + json.dumps(dict(sorted(summary.items()))))
    bad = [r for r in results if r['verdict'] in ('refused', 'accepted', 'wrong_code', 'wrong_pos', 'crash')]
    return 1 if (bad or [x for x in gf if x[0] == 'closure']) else 0


def fmt_row(r):
    exp = r['exp']
    got = 'parses' if r['ok'] else '%s %s at %s:%s (%s)' % (r['code'], r.get('slug', ''), r['line'], r['col'],
                                                            r.get('rule', ''))
    want = exp[0] if exp[0] == 'accept' else '%s %s at %s:%s' % (exp[0], exp[1], exp[2], exp[3])
    rs = (' | rs: %s %s' % (r.get('rs_code'), r.get('rs_at'))) if 'rs_code' in r else ''
    return '%s\t%s\t%s\twant %s\tgot %s%s' % (r['verdict'], r['id'], r['product'], want, got, rs)


def write_md(path, gf, results, summary):
    esc = lambda s: str(s).replace('|', '\\|').replace('`', "'")  # noqa: E731
    out = ['# Grammar runner results (generated by tools/grammar/check_grammar.py)', 'Status: current', '',
           'SUMMARY `%s`' % json.dumps(dict(sorted(summary.items()))), '', '## Grammar findings', '']
    for x in gf:
        out.append('- ' + ' '.join(esc(y) for y in x))
    for title, pred in (('Inputs that disagree with their expectation',
                         lambda r: r['verdict'] in ('refused', 'accepted', 'wrong_code', 'wrong_pos', 'crash')),
                        ('Stage-1 codes the PEG does not select (CST or product step 6): outcome',
                         lambda r: r['verdict'].startswith('other_')),
                        ('Disagreements with regolith-syntax',
                         lambda r: r.get('rs') not in (None, 'agree', 'agree_code_other_line'))):
        rows = [r for r in results if pred(r)]
        out += ['', '## %s (%d)' % (title, len(rows)), '',
                '| verdict | input | want | PEG | rs | line text |', '|---|---|---|---|---|---|']
        for r in sorted(rows, key=lambda r: (r['verdict'], r['id'])):
            exp = r['exp']
            want = 'accept' if exp[0] == 'accept' else '%s %s:%s' % (exp[1], exp[2], exp[3] or '')
            got = 'parses' if r['ok'] else '%s %s:%s %s' % (r['code'], r['line'], r['col'], r.get('rule', ''))
            rs = ('%s %s' % (r.get('rs_code'), r.get('rs_at'))) if 'rs_code' in r else '-'
            out.append('| %s | %s | %s | %s | %s | `%s` |' % (r['verdict'], esc(r['id']), esc(want), esc(got),
                                                             esc(rs), esc(r.get('snippet', '')).strip()))
    with open(path, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('\n'.join(out) + '\n')


if __name__ == '__main__':
    sys.exit(main(sys.argv))
