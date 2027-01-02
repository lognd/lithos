#!/usr/bin/env python3
"""A second judge for names, which walks through each file with a stack, against names.py on random projects; and a look
into the future: an accepted project is asked again with what a later version may add (01_programs.md, 1.6).

Usage: python3 -I names_attack.py N [--seed S] [--with other_names.py]   exit 1 when a project is judged otherwise
       python3 -I names_attack.py N --write     the short ones of N random projects with their answers, as names.txt has them
"""
import importlib.util, os, random, sys
HERE = os.path.dirname(os.path.abspath(__file__))
WORDS = 'a b c led pid std lib x u8 now tim1 tim2 blink'.split()
ERRORS = 'Crc Late Lost BusOff'.split()


def load(path):
    s = importlib.util.spec_from_file_location('names_judge', path); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m


# ---- a random project, a list of lines ----
def project(r):
    odd = r.choice([0, 0, .02, .1])                                  # how often a name is drawn without a look at the others
    used = set(WORDS); fresh = iter(r.sample(['p%d' % i for i in range(90)], 90))
    slip = lambda much=.12: odd and r.random() < much                # one mistake of a kind that is rare by itself
    past = []                                                        # names of the bodies before this one, free again
    def new(near=()):
        if r.random() < odd: return r.choice(near if near and r.random() < .7 else sorted(used))
        again = [x for x in past if x not in near] if near else []
        if again and r.random() < .3: return r.choice(again)
        x = next(fresh); used.add(x); return x
    out = ['language u8 min now FlashError=Lost,Locked !Timeout !Nack', 'ships std.control pid lowpass -step', 'ships std.can CanError=BusOff,Lost open', 'ships lib.st g474 -core', 'ships std pwm3 policy']
    packages = r.sample(['acme.motor', 'lib.st', 'acme.gear', 'own.parts'], r.randint(0, 3))
    for p in packages: out.append('package %s clarke pid -helper' % p)
    for p in packages:
        if r.random() < .3: out.append('shows %s %s %s' % (p, r.choice(['clarke', 'clarke', 'helper']), 'helper' if r.random() < 2 * odd else 'pid'))
        if r.random() < .5: out.append('needs %s %s' % (p, r.choice(['std.control'] + (packages if slip(.5) else packages[packages.index(p) + 1:]))))
        if r.random() < .1: out.append('inside %s %s' % (p, r.choice(['const', 'run']) if r.random() < 2 * odd else 'const'))
    alias = r.choice(['board', 'board', 'b']); things = ['led', 'btn'] + r.sample(['tim1', 'dac1', 'a', 'imu'], r.randint(0, 3))
    if r.random() < .9: out.append('board %s %s u2=tim1,tim2,adc1' % (alias, ' '.join(things)))
    else: alias = None
    paths = sorted(r.sample(['a.qz', 'm.qz', 'm/tests/b.qz', 'unit_tests/b.qz', 'z.qz'], r.randint(1, 2))) + sorted(r.sample(['tests/one.qz', 'tests/two.qz'], r.randint(0, 2)))
    items = {p: [new() for _ in range(r.randint(1, 4))] for p in paths}
    if len(paths) > 1 and paths[-1] == 'tests/two.qz' and paths[-2] == 'tests/one.qz' and r.random() < .6: items[paths[-1]][0] = items[paths[-2]][0]
    places = {x for p in paths for x in items[p] if r.random() < .35}
    hidden = [('std.control', 'step'), ('lib.st', 'core'), ('std.control', 'lead'), ('std.fresh', 'pid')]
    outside = [('std.control', 'pid'), ('std.control', 'pid lowpass'), ('lib.st', 'clarke' if 'lib.st' in packages else 'g474'), ('std.can', 'CanError'), ('std', 'pwm3')] + [(p, 'clarke') for p in packages if p != 'lib.st']
    wrong = ['std.control.step', 'lib.st.core', 'lib.st.g474', 'acme.motor.helper', 'std.control', 'std.control.lead', 'std.fresh.pid', 'acme.fresh.pid', 'std.fresh', 'std.policy.x', 'board.dac1', 'board.u2.dac1', 'x']
    whose, lines, labels = {}, set(), 0
    named = r.random() < .5 and alias                                # the alias comes from a line of a file
    for path in paths:
        out.append('file ' + path); bound = []; test = path.startswith('tests/')
        if named and (path == paths[0] or r.random() < 2 * odd): out.append('cuprite ' + (alias if path == paths[0] else r.choice([alias, 'c2'])))
        for p, x in r.sample(outside, r.randint(0, 2)):
            clash = set(x.split()) & set(bound) or any(whose.get(y, p) != p for y in x.split())
            if r.random() < odd or not clash or slip(.5): out.append('use %s %s' % (p, x)); bound += x.split(); whose.update({y: p for y in x.split()})
        if r.random() < odd: out.append('use %s %s' % r.choice(hidden))
        for kind in ('runtime', 'policy', 'run', 'watchdog', 'budget', 'mode', 'claim'):
            if r.random() < (.2 if not test and (kind in ('run', 'mode', 'claim') or kind not in lines) else .03 if odd else 0): out.append('line ' + kind); lines.add(kind)
        mine = [x for p in paths for x in items[p] if p == path or not p.startswith('tests/')]
        seen = bound + mine + ['u8', 'min', 'now']; here = sorted(places & set(mine)); firm = [x for x in seen if x not in places]
        every = [x for p in paths for x in items[p]]
        for item in items[path]:
            if r.random() < .3: out.append('fails ' + r.choice(ERRORS + every if r.random() < odd + .03 else ['Lost', 'Locked', 'FlashError', 'Nack'] + ['BusOff', 'CanError'] * 2 * ('CanError' in bound)))
            if r.random() < .15: labels += not slip(.3); out.append('label %s t%d' % (r.choice(['test', 'test', 'bringup', 'require', 'expect']), labels))
            if item in places:
                out.append('place ' + item)
                if r.random() < .3: out.append('ask ' + r.choice(seen))
                continue
            if bound and slip(.06): item = r.choice(bound)
            if r.random() < .4:
                has = r.sample(ERRORS, r.randint(1, 2)) + ([r.choice(every + bound + ['FlashError'])] if r.random() < 2 * odd else [])
                out.append('item ' + item + ('=' + ','.join(has) if r.random() < .6 else '')); continue
            first = []
            for _ in range(r.randint(0, 2)):
                x = r.choice(here) if here and r.random() < .5 else r.choice(firm) if slip(.06) else new(firm)
                if x not in first or r.random() < odd: first.append(x)
            blocks = [first]; out.append(' '.join(['body', item] + first)); later = []
            for _ in range(r.randint(0, 9)):
                k = r.random()
                if k < .3: blocks[-1].append(r.choice([x for b in blocks for x in b]) if any(blocks) and slip(.08) else new(seen + [x for b in blocks for x in b] * 2)); out.append('name ' + blocks[-1][-1])
                elif k < .44: later.append(r.random() < .5); blocks.append([]); out.append('open' + ' later' * later[-1])
                elif k < .55 and len(blocks) > 1:
                    old = blocks.pop(); later.pop(); out.append('shut')
                    if old and r.random() < .5: blocks[-1].append(old[0]); out.append('name ' + old[0])      # free again
                elif k < .66 and any(blocks):
                    b = blocks[-1] if blocks[-1] and r.random() < .5 else r.choice([b for b in blocks if b]); x = r.choice(b); out.append('gone ' + x)
                    if not any(later): b.remove(x)
                    if r.random() < .6 and (not any(later) or r.random() < odd or b is blocks[-1]):
                        if x in b: b.remove(x)
                        blocks[-1].append(x); out.append('name ' + x)
                elif k < .75: out.append('ask ' + (r.choice(wrong) if r.random() < 3 * odd else r.choice(['%s.%s' % (p, x.split()[0]) for p, x in outside])))
                elif k < .83 and alias: out.append('ask %s.%s' % (alias, r.choice(things + ['tim1', 'tim2', 'u2', 'u2.tim1', 'u2.adc1'])))
                elif k < .86 and here: out.append('commit ' + r.choice(here if r.random() > 2 * odd else first + ['x']))
                elif k < .88: labels += not slip(.3); out.append('label require t%d' % labels); out += ['label expect t%d' % labels] * (r.random() < .3)
                else: out.append('ask ' + r.choice(seen + [x for b in blocks for x in b] * 2 if r.random() > odd or not past else past))
            past += [l.split()[1] for l in out[-10:] if l.startswith('name ')] + [x for x in first if x not in places]
    return out


# ---- the second judge: one walk with a stack of dictionaries ----
def walk(lines):
    head = [l.split() for l in lines]; files, now = [], None
    language = [x for w in head if w[0] == 'language' for x in w[1:] if x[0] != '!']
    short = lambda token: token.split('=')[0]
    packs = {}
    for w in head:
        if w[0] == 'ships' and w[1] not in packs: packs[w[1]] = w[2:]
        if w[0] == 'package': packs[w[1]] = w[2:]
    board = next((w[:] for w in head if w[0] == 'board'), None)
    for n, w in enumerate(head, 1):
        if w[0] == 'file': now = (w[1], []); files.append(now)
        elif now: now[1].append((n, w))
    items = lambda f: [(w[1], n, w[0]) for n, w in f[1] if w[0] in ('item', 'body', 'place')]
    def learn(behind, token, n):                                     # what may stand behind `!`
        for k, x in enumerate(token.replace('=', ',').split(',') if '=' in token else []): behind.setdefault(x, []).append((k > 0, n))
    first = {'std', 'lib'} | {w[1].split('.')[0] for w in head if w[0] == 'package'}
    twice, mistakes, asks = set(), set(), []
    def put(stack, name, line, answer, parameter=False):
        for level in stack:
            for other, what in level.get(name, []):
                if not (parameter and what[:6] == 'place '): twice.add(name); mistakes.add((max(line, other), 'R20203'))
        stack[-1].setdefault(name, []).append((line, answer))
    def from_package(p, item):
        if p not in packs: return 'M00117'
        return p + ' ' + item if item in map(short, packs[p]) else 'Q26702' if '-' + item in packs[p] else 'R20201'
    # what the packages do to each other: a line of `needs` closes a ring when its packages were joined the other way before it
    joined = set()
    for n, w in enumerate(head, 1):
        if w[0] == 'needs':
            a, b = w[1:]; joined |= {(a, b)}
            joined |= {(x, y) for x in {a} | {p for p, q in joined if q == a} for y in {b} | {q for p, q in joined if p == b}}
            if (a, a) in joined and ((b, a) in joined or a == b): mistakes.add((n, 'Q26701'))
        if w[0] == 'shows' and w[2] in packs[w[1]] and any('-' + x in packs[w[1]] for x in w[3:]): mistakes.add((n, 'Q26702'))
        if w[0] == 'inside' and w[2] in 'run arrow runtime policy budget fuses watchdog mode claim'.split(): mistakes.add((n, 'R10218'))
    base = {short(x): [(0, 'language ' + short(x))] for x in language}
    ground = [base]
    for x in sorted(first): put(ground, x, 0, ('package', x))
    told = [(n, w[1]) for f in files for n, w in f[1] if w[0] == 'cuprite']
    if told: mistakes |= {(n, 'R20203') for n, _ in told[1:]}; board[1] = told[0][1]
    if board: put(ground, board[1], told[0][0] if told else 0, ('board',))
    mine = [f for f in files if f[0].split('/')[0] != 'tests']
    seats, tests, bindings = {}, {}, {}
    for f in files:
        stack = ground + [{}]
        seen = [i for g in mine for i in items(g)] + ([] if f in mine else items(f))
        behind = {x[1:]: [(True, 0)] for w in head if w[0] == 'language' for x in w[1:] if x[0] == '!'}
        for x in language: learn(behind, x, 0)
        for name, n, kind in seen: put(stack, short(name), n, ('place ' if kind == 'place' else 'item ') + short(name)); learn(behind, name, n)
        for n, w in f[1]:
            if w[0] == 'use':
                for x in w[2:]:
                    a = from_package(w[1], x)
                    if a[1:2].isdigit(): mistakes.add((n, a))
                    put(stack, x, n, w[1] + ' ' + x); bindings.setdefault(x, []).append((n, w[1]))
                    for token in packs.get(w[1], []): learn(behind, token if short(token) == x else '', n)
        for x, l in behind.items():
            for n, m in ((n, m) for k, n in l if k for j, m in l if not j): twice.add(x); mistakes.add((max(n, m), 'R20203'))
        low = len(stack); back = []; local = {}; own = ()             # back: (depth of a cleanup, what it has taken away)
        for n, w in f[1]:
            if w[0] in ('use', 'item', 'body', 'place', 'cuprite', 'line'): del stack[low:]; back = []; own = ()
            if w[0] in ('item', 'body', 'place'): local = {}
            if w[0] == 'body':
                stack.append({}); own = w[2:]
                for x in w[2:]: put(stack, x, n, 'name %s %d' % (x, n), True)
            elif w[0] == 'name': put(stack, w[1], n, 'name %s %d' % (w[1], n), w[1] in own)
            elif w[0] == 'open':
                stack.append({})
                if len(w) > 1: back.append((len(stack), []))
            elif w[0] == 'shut':
                if back and back[-1][0] == len(stack):
                    for level, x, entry in back.pop()[1]: level.setdefault(x, []).append(entry)
                stack.pop()
            elif w[0] == 'gone':
                for depth in range(len(stack) - 1, low - 1, -1):
                    if stack[depth].get(w[1]):
                        entry = stack[depth][w[1]].pop()
                        if not stack[depth][w[1]]: del stack[depth][w[1]]
                        if back and depth + 1 < back[-1][0]: back[-1][1].append((stack[depth], w[1], entry))
                        break
            elif w[0] == 'fails': asks.append((n, [w[1]], ('error ' if min(behind[w[1]])[0] else 'set ') + w[1] if w[1] in behind else 'Q25813'))
            elif w[0] == 'ask': asks.append((n, w[1].split('.'), next((level[w[1].split('.')[0]][-1][1] for level in reversed(stack) if w[1].split('.')[0] in level and not (w[1].split('.')[0] in own and level[w[1].split('.')[0]][-1][1][:6] == 'place ')), None)))
            elif w[0] == 'commit': asks.append((n, [w[1]], next((a for _, a in stack[low - 1].get(w[1], []) if a[:6] == 'place '), None)))
            elif w[0] == 'label':
                box = tests if w[1] in ('test', 'bringup') else local.setdefault(w[1], {})
                if w[1] in ('test', 'bringup'): local = {}
                if w[2] in box: mistakes.add((n, 'R20203'))
                box[w[2]] = 1
            elif w[0] == 'line' and w[1] != 'const':
                if f not in mine: mistakes.add((n, 'R10218'))
                elif w[1] not in ('run', 'arrow', 'mode', 'claim') and w[1] in seats: mistakes.add((n, 'M00125' if w[1] == 'runtime' else 'R20203'))
                seats[w[1]] = n
    for x, l in bindings.items():
        for k, (n, p) in enumerate(l):
            for m, q in l[:k]:
                if p != q: twice.add(x); mistakes.add((max(n, m), 'R20203'))
    answers = []
    for n, path, a in asks:
        if path[0] in twice: continue
        if a is None: a = 'R20201'
        elif a[0] == 'package':
            whole = '.'.join(path[:2])
            if whole in packs and len(path) > 2: a = from_package(whole, path[2])
            elif path[0] == 'std' and from_package('std', '.'.join(path[1:2]))[:4] == 'std ': a = 'std ' + path[1]
            else: a = 'M00117' if len(path) > 2 else 'R20201'
        elif a == ('board',):
            a = 'board'
            if len(path) > 1:
                plain = [x.split('=')[0] for x in board[2:]]; chips = [(x.split('=')[0], x.split('=')[1].split(',')) for x in board[2:] if '=' in x]
                a = 'R20201'
                for chip, blocks in chips:
                    if path[1] in blocks: a = 'block %s %s' % (chip, path[1])
                if path[1] in plain: a = 'thing ' + path[1]
                for chip, blocks in chips:
                    if path[1] == chip and len(path) > 2: a = 'block %s %s' % (chip, path[2]) if path[2] in blocks else 'R20201'
        if a[1:].isdigit(): mistakes.add((n, a))
        answers.append(a)
    if mistakes: return '%s %d' % min(mistakes)[::-1]
    return ', '.join(answers)


# ---- what a later version may add ----
def later(lines, r):
    out = []
    for l in lines:
        w = l.split()
        if w[0] == 'ships' and w[1] == 'std': l += ' pwm6 pid a'
        elif w[0] == 'ships': l += ' clarke2 lowpass2 -inner x a led BusError=p1,p2,a,Crc'
        if w[0] == 'board': l = ' '.join(x + ',dac1,led,btn,a,p1,p2' if '=' in x else x for x in w)
        out.append(l)
    at = next(i for i, l in enumerate(out) if l.startswith('ships'))
    out[at:at] = r.sample(['ships std.fresh pid a', 'ships lib.motor clarke other', 'ships std.own other', 'ships lib.new x'], 2)
    return out


def main():
    a = sys.argv[1:]; n = int(a[0]); opt = lambda k, d: a[a.index(k) + 1] if k in a else d
    judge = load(opt('--with', os.path.join(HERE, 'names.py'))); r = random.Random(int(opt('--seed', 1)))
    count = {'accepted': 0, 'refused': 0}; other = moved = 0
    for k in range(n):
        lines = project(r); got = judge.Project(lines).judge()
        if '--write' in a:
            if len(lines) <= 24: print('\n'.join(lines + ['= ' + got]) + '\n')
            continue
        yes = not got[1:6].isdigit(); count['accepted' if yes else 'refused'] += 1
        want = walk(lines)
        if got != want:
            other += 1
            if other < 3: print('\n'.join(lines), '\nnames.py:', got, '\nwalk:    ', want, '\n')
        if yes:
            shift = later(lines, r); add = len(shift) - len(lines)
            again = judge.Project(shift).judge()
            def back(x): w = x.split(); return ' '.join(w[:2] + [str(int(w[2]) - add)]) if w[0] == 'name' else x
            if ', '.join(back(x) for x in again.split(', ') if x) != got:
                moved += 1
                if moved < 3: print('\n'.join(shift), '\nbefore:', got, '\nlater: ', again, '\n')
    if '--write' not in a: print('%d projects accepted, %d refused, %d judged otherwise by the walk; %d accepted ones changed by a later version' % (count['accepted'], count['refused'], other, moved))
    return other + moved > 0


if __name__ == '__main__': sys.exit(main())
