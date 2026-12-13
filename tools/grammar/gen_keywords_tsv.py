#!/usr/bin/env python3
"""Bootstrap handoff/lithos/registry/keywords.tsv from handoff/lithos/03_syntax/keywords.md (D_shared 8.1 rule 3).
usage: python3 -I gen_keywords_tsv.py <handoff_dir> [--check]
One row per (product, word, position). Positions from the class (R, P -> head; C -> clause; F -> key; T -> type; std -> value;
G -> global; K by the D_shared 8.1 rule 4 lists), qualifier rows added, near-miss words from D_shared 7.2.
With --check: exit 1 when a (product, word) the bootstrap derives from keywords.md has no row in keywords.tsv. Since nov14 round 1
(fixup) keywords.tsv is the source of truth (D_shared 8.1 rule 1): rows are added and repositioned there directly, never by re-running
this bootstrap (which would drop them); keywords.md shows the added rows in a section written by gen_keywords.py."""
import os, re, sys
H = sys.argv[1]; CHECK = '--check' in sys.argv
KW = os.path.join(H, 'lithos/03_syntax/keywords.md'); OUT = os.path.join(H, 'lithos/registry/keywords.tsv')
COLS = ['product', 'word', 'class', 'position', 'introducer', 'arity', 'body_kind', 'params', 'meaning', 'guess', 'near_miss', 'section', 'tier']
K_HEAD = set('carry require select proto wave test variant progress unmodelled'.split())
K_AFTER = set('role over at proved_by proves evidence given where rank from explain within side retire'.split())
K_CALLEE = set('derived any_of drift band expr'.split())
SECTION = {'kernel': 'lithos 3', 'quartzite': 'quartzite 2.4', 'galena': 'galena 6.3', 'cuprite': 'cuprite 7.3', 'hematite': 'hematite 13.1', 'fluorite': 'fluorite 5.1'}
ROWS_BODY = {('galena', 'regmap'), ('galena', 'memmap'), ('fluorite', 'demand'), ('hematite', 'body')}
NEAR = {  # D_shared 7.1 and 7.2
 ('kernel', 'proves'): 'settles|answers|discharges', ('kernel', 'because'): 'reason', ('galena', 'shared'): 'owned', ('cuprite', 'hold_off'): 'grace|startup',
 ('kernel', 'assumed'): 'waive', ('fluorite', 'cases'): 'in_modes', ('cuprite', 'bringup'): 'bring_up|checkout|ladder', ('cuprite', 'step'): 'rung',
 ('quartzite', 'bringup'): 'bring_up|ladder', ('quartzite', 'step'): 'rung', ('cuprite', 'Supply'): 'Demand|placeholder', ('cuprite', 'sense_chain'): 'path|measure',
 ('cuprite', 'progress'): 'response|respond|deadline', ('kernel', 'progress'): 'response|respond|deadline', ('hematite', 'Alloy'): 'Metal|Stock',
 ('hematite', 'chain'): 'offset', ('hematite', 'part_temp'): 'temp_rating|temp_range', ('hematite', 'typ'): 'typical|avg', ('fluorite', 'Hydraulic'): 'Liquid',
 ('fluorite', 'p_kind'): 'pressure_basis|basis', ('kernel', 'role'): 'trust', ('kernel', 'proved_by'): 'owed_by|owner', ('quartzite', 'no_trap'): 'total|nopanic',
 ('quartzite', 'undefined'): 'uninit|undef', ('quartzite', 'reset_after'): 'dump_reset|record_reset', ('quartzite', 'reinit_on_fault'): 'reset_on_fault|reinit',
 ('quartzite', 'alive'): 'feed|kick|pet', ('quartzite', 'rcu_read'): 'rcu', ('quartzite', 'speaks'): 'implements', ('galena', 'crossing'): 'cdc',
 ('galena', 'relax'): 'multicycle', ('cuprite', 'as'): 'alt|af', ('cuprite', 'route'): 'wire|conductor', ('cuprite', 'silicon_rev'): 'stepping',
 ('fluorite', 'shaft'): 'drive|motor', ('kernel', 'over'): 'forall|every|across', ('kernel', 'q'): 'quantile', ('kernel', 'given'): 'under',
 ('kernel', 'covers'): 'closes|settles', ('kernel', 'proto'): 'interface|protocol', ('quartzite', 'to'): 'cast|convert', ('galena', 'commit'): 'latch|shadow',
 ('galena', 'action'): 'rule', ('cuprite', 'drive_limit'): 'power_max|shaft_power', ('cuprite', 'temp_assumed'): 'temp_max|t_max', ('hematite', 'tolerancing'): 'standard',
 ('fluorite', 'Medium'): 'Fluid', ('fluorite', 'composition'): 'concentration|mixture', ('fluorite', 'sizing'): 'rating|duty', ('kernel', 'use'): 'import',
 ('kernel', 'require'): 'claim|prove', ('kernel', 'evidence'): 'data', ('kernel', 'assume'): 'waive|exempt', ('kernel', 'derived'): 'computed|produced',
 ('quartzite', 'unit'): 'quantity|dimension', ('quartzite', 'mirrored'): 'shadow|dual', ('quartzite', 'mode_exit'): 'exit', ('quartzite', 'class'): 'guarded_by',
 ('galena', 'state'): 'reg', ('kernel', 'requires'): 'require:', ('galena', 'wire'): 'var', ('galena', 'read_during_write'): 'rdw|read_first',
 ('galena', 'io_standard'): 'io|iostd|standard', ('hematite', 'conduct'): 'conduction|bulk', ('hematite', 'bounding'): 'envelope|bracket', ('fluorite', 'speed_sync'): 'same_speed|shared_speed|coupled|pump_share',
 ('fluorite', 'd_temp'): 'dT',
}
QUALS = [('kernel', w) for w in ['out', 'in', 'inout', 'wrapping', 'secret']] + [('quartzite', 'shared'), ('galena', 'shared')] + [('galena', w) for w in ['rw', 'ro', 'wo', 'w1c']]
def guess_of(s):
    s = s.lower()
    return 'fail' if 'fail' in s else ('weak' if ('weak' in s or 'misleading' in s) else 'guessable')
def words_of(cell):
    out = []
    for span in re.findall(r'`([^`]+)`', cell):
        for w in span.split():
            w = w.strip(',').lstrip('.')
            if w in ('..', '...', '') or w.startswith(('<', '#', '(')) or not re.match(r'^[A-Za-z][A-Za-z0-9_]*(\(\.\.\))?$', w): continue
            out.append(w.replace('(..)', ''))
    return out
rows = []; seen = set(); product = None
for L in open(KW, encoding='utf-8').read().split('\n'):
    if L.startswith('## '):
        h = L[3:].strip(); product = 'kernel' if h.startswith('Kernel') else h if h in SECTION else None; continue
    if not product or not L.startswith('| `') or L.startswith('|---'): continue
    p = [x.strip() for x in L.strip().strip('|').split(' | ')]
    if len(p) < 4: continue
    cell, cls, meaning, guess = p[0], p[1], p[2], p[3]
    classes = [c.strip() for c in re.split(r'[/ ]', cls) if c.strip()]
    tier = 'v1' if re.search(r'\(v1\)|tier v1', meaning) else ('v0.5' if re.search(r'v0\.5', meaning) else 'v0')
    for w in words_of(cell):
        poss = []
        for c in classes:
            if c == 'T' and w[0].islower() and len(classes) > 1: continue
            if c in ('F', 'R', 'P', 'C') and w[0].isupper() and 'T' in classes: continue
            if c == 'K':
                poss.append('head' if w in K_HEAD else 'clause' if w in K_AFTER else 'callee' if w in K_CALLEE else 'clause')
            else:
                poss.append('head' if (c == 'G' and w in ('let', 'const')) else {'G': 'global', 'R': 'head', 'P': 'head', 'C': 'clause', 'F': 'key', 'T': 'type', 'std': 'value'}.get(c, 'clause'))
        for pos in dict.fromkeys(poss):
            k = (product, w, pos)
            if k in seen: continue
            seen.add(k)
            rows.append([product, w, '/'.join(classes), pos, '-', '-', 'rows' if (product, w) in ROWS_BODY else '-', '-',
                         meaning.replace('\t', ' '), guess_of(guess), NEAR.get((product, w), ''), SECTION[product], tier])
for prod, w in QUALS:
    if (prod, w, 'qualifier') not in seen:
        seen.add((prod, w, 'qualifier')); rows.append([prod, w, 'K' if prod == 'kernel' else 'C', 'qualifier', '-', '-', '-', '-', 'type qualifier (grammar.ebnf.md <QUAL>)', 'guessable', '', SECTION[prod], 'v0'])
text = '\t'.join(COLS) + '\n' + ''.join('\t'.join(r) + '\n' for r in rows)
if CHECK:
    cur = {tuple(l.split('\t')[:2]) for l in open(OUT, encoding='utf-8').read().split('\n')[1:] if l}
    miss = sorted({(r[0], r[1]) for r in rows} - cur)
    for m in miss: print('KEYWORDS_TSV missing', *m)
    print('KEYWORDS_TSV', 'ok' if not miss else 'missing=%d' % len(miss), len(rows)); sys.exit(0 if not miss else 1)
if os.path.exists(OUT) and '--force' not in sys.argv:
    sys.exit('keywords.tsv exists and is the source of truth; refusing to overwrite it (pass --force to re-bootstrap)')
open(OUT, 'w', encoding='utf-8').write(text)
print('KEYWORDS_TSV rows', len(rows), 'heads', sum(r[3] == 'head' for r in rows), 'clauses', sum(r[3] == 'clause' for r in rows))
