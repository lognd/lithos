#!/usr/bin/env python3
"""Compares names_1_0.tsv, the names that need no path, with the code on all pages.

Usage: python3 -I names_pages.py [--each]     exit 1 when a name of a page is in no row, or a row has no page
       --each: takes each row out in turn; the program has to miss it (the rows `u1` .. `i64` count as one)

Looked at: the blocks of programs and the code inside the sentences. A name has to be a row of the table, or the page declares
it, binds it with a `use` line, or writes it behind a dot or in front of a `:`. Four kinds are looked for: a word with a
capital letter, `error.Name`, a call without a dot, and a word behind a setting. Not seen: a name that stands in prose only.
"""
import glob, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
# words of forms that the grammar has (page 02), which look like a call
FORMS = set('assumed error ok lock count high text holds table step ramp pulse trace debounce hyst allow place optional if while match for on and or not in catch orelse return pull safe let strap to'.split())
# a small letter for a thing in a sentence, a name of an example that another page declares, or a word that is no program at all
ELSEWHERE = {
    'Ah': 'unit', 'Hz': 'unit', 'Pa': 'unit', 'Wh': 'unit', 'Dq': 'std.control', 'PidCfg': 'std.control', 'PidState': 'std.control', 'Quat': 'std.math', 'Vec3': 'std.math',
    'BadNumber': 'std.text', 'OffTheTable': 'an example', 'Mode': 'an example', 'Set': 'an example', 'Point': 'an example', 'Start': 'an example', 'StoreError': 'an example', 'FrameError': 'an example', 'CD': 'a byte',
    'PLL': 'the chip', 'FPSCR': 'the chip', 'FPDSCR': 'the chip', 'FZ': 'the chip', 'RMode': 'the chip', 'OSSI': 'the chip', 'SR': 'a register', 'Sr': 'a register', 'UIF': 'a register',
    'Done': 'a state', 'Locked': 'a state', 'Running': 'a state', 'Unlocked': 'a state', 'Armed': 'a state', 'Safe': 'a state', 'AOE': 'the chip', 'MOE': 'the chip', 'Crc': 'an example', 'Setup': 'an example', 'TIM_BASIC': 'a register',
    'RULINGS': 'a file', 'SHA256SUMS': 'a file', 'LOCALAPPDATA': 'the system', 'USER': 'the system', 'Name': 'stands for a name'}
# names that 1.0 has and whose page does not write them down yet
OWED = {'Pin', 'Protected'}
PAGES = [f for f in sorted(glob.glob(os.path.join(HERE, '..', '*.md'))) if os.path.basename(f).split('_')[0] not in ('02', '02a', '23', '23a', '23b', '24', '22', '22a', '22b', '00', '20')]
SETTINGS = re.compile(r'\b(?:idle|clock|panic|tick|debug_port|identity|bench|watchdog|safe_state|reset_cause|bounce): ([a-z]\w*)(?=[\s,;)}(`]|$)')


def code(text):
    """(what stands in programs, what the page declares)"""
    out = re.findall(r'(?ms)^```quartzite\n(.*?)^```', text) + [x.replace('\\|', '|') for x in re.findall(r'`([^`\n]+)`', re.sub(r'(?ms)^```.*?^```', '', text))]
    own = set(re.findall(r'\b(?:layout|enum|unit|fn|task|const|var|static|event|retained|for|probe|shared)\s+([A-Za-z]\w*)', text))
    for w in re.findall(r'\blet\s+([^=;`]*?)\s*[:=]', text) + re.findall(r'\bfn \w+<([^>]*)>', text) + re.findall(r'\buse [\w.]+\{([^}]*)\}', text) + re.findall(r'\berror (\w+ = [\w |]+);', text) + re.findall(r'\blayout \w+<([^>]*)>', text): own |= set(re.findall(r'\w+', w))
    return [re.sub(r'"(?:[^"\\]|\\.)*"|//.*', '""', x) for x in out], own


def misses(rows, pages):
    """(page, kind, name) of what no row has"""
    have = {k: {r[0] for r in rows if r[1] in k.split()} for k in ('type package function', 'error', 'word function', 'type')}; out = set()
    for page, (pieces, own) in pages:
        for s in pieces:
            s = re.sub(r'(?<=[\w>\])])\[(?:[A-Z_]\w*(?:\s*\|\s*[A-Z]\w*)*)(?:\s*->[^\]]*)?\]', '', s)        # the states of a handle
            for w in re.findall(r'(?<![\w.])([A-Z]\w*)\b(?!\s*(?:\]?\s*->))', s):
                if not re.fullmatch(r'[A-Z]|[A-Z]\d{5}|[A-Z]_\w+|[A-Z]{1,2}\d\w*|M0\+?', w) and w not in have['type package function'] | own and w not in ELSEWHERE and (w not in have['error'] or re.search(w + r'[<(]', s)): out.add((page, 'type', w))
            for w in re.findall(r'\berror\.([A-Z]\w*)', s):
                if w not in have['error'] | own | {'Name', 'OffTheTable', 'Crc', 'Version'}: out.add((page, 'error', w))
            for w in re.findall(r'(?<![\w.])(be\d\d|le\d\d|abs|min|max|clamp|sqrt|sin|cos|now|sleep|poll_until|panic|int|fixed|pct|rot2|void|duration|event|queue|ring|be|le|u\d+|i\d+|f32|bool)(?=[(<\s\]),;|]|$)', s):
                if w not in have['type package function'] | own and not re.fullmatch(r'i0|i64\d*|u0', w): out.add((page, 'name', w))
            for w in SETTINGS.findall(s):
                if w not in have['word function'] | own | {'none', 'on', 'the', 'a', 'an', 'low', 'strap', 'sleep', 'when', 'rests', 'optional' if 'optional' in have['word function'] else ''}: out.add((page, 'word', w))
    return out


def main():
    rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(HERE, 'names_1_0.tsv'), encoding='utf-8')][1:]
    pages = [(os.path.basename(f).split('_')[0], code(open(f, encoding='utf-8').read())) for f in PAGES]; bad = 0
    for m in sorted(misses(rows, pages)): bad += 1; print('page %s: no row for the %s `%s`' % m)
    for n, kind, taken, page in rows:
        where = {p for p, (pieces, own) in pages if re.search(r'(?<![A-Za-z0-9_])' + re.escape(n) + r'\b', '\n'.join(pieces))}
        if page not in where and not re.fullmatch(r'[ui]\d+', n) and page != '01': bad += n not in OWED; print('%s the row `%s` names page %s; it stands on %s' % ('owed:' if n in OWED else 'FAULT:', n, page, sorted(where) or 'none'))
    if len({r[0] for r in rows if r[1] != 'word'}) < len([r for r in rows if r[1] != 'word']):
        twice = [r[0] for r in rows if [x[0] for x in rows if x[1] not in ('error', 'word')].count(r[0]) > 1]
        for n in sorted(set(twice)): bad += 1; print('two rows for `%s`' % n)
    if '--each' in sys.argv:
        base = len(misses(rows, pages)); still = [r[0] for r in rows if r[1] != 'package' and not re.fullmatch(r'[ui]\d+', r[0]) and len(misses([x for x in rows if x is not r], pages)) == base]
        print('%d rows taken out one by one, not missed: %s' % (sum(r[1] != 'package' and not re.fullmatch(r'[ui]\d+', r[0]) for r in rows), ' '.join(still) or 'none'))
    print('%d rows, %d pages, %d faults' % (len(rows), len(pages), bad))
    return bad > 0


if __name__ == '__main__': sys.exit(main())
