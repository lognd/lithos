#!/usr/bin/env python3
"""Runs wrong versions of names.py: at least five projects of names.txt have to tell each of them; the other
columns say how often names_attack.py sees it.

Usage: python3 -I names_wrong.py [N]     N random projects for each version, 1500 if not given
"""
import os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
PAIR = "if a[0] != b[0]: continue\n"
SKIP = lambda c: PAIR + "                if %s: continue\n" % c
WRONG = [
    ('a name inside a block hides the one outside', PAIR, SKIP("a[4] in ('name', 'parameter') and b[4] in ('name', 'parameter') and a[3][-1][1] != b[3][-1][1]")),
    ('a name of a body hides an item', PAIR, SKIP("{a[4], b[4]} in ({'name', 'item'}, {'parameter', 'item'})")),
    ('a `let` of a body hides one of the top level', PAIR, SKIP("{a[4], b[4]} == {'name', 'place'}")),
    ('a parameter may not have the name of a `let` of the top level', "{'parameter', 'place'}: continue", "{'parameter', 'place'}: pass"),
    ('a parameter may have the name of an item', "== {'parameter', 'place'}: continue", "in ({'parameter', 'place'}, {'parameter', 'item'}): continue"),
    ('a parameter may have the name that a `use` line binds', "== {'parameter', 'place'}: continue", "in ({'parameter', 'place'}, {'parameter', 'use'}): continue"),
    ('the name of a parameter that is gone cannot be filled again', "'parameter' if w[1] in mine else 'name'", "'name'"),
    ('behind a parameter that is gone the top level is meant', "known = [d for d in known if d[4] != 'place']", "pass"),
    ('a mode in a test is passed over', "'mode', 'claim')", "'claim')"),
    ('a claim in a test is passed over', "'mode', 'claim')", "'mode')"),
    ('a program has one mode', "ONCE = ('runtime',", "ONCE = ('mode', 'claim', 'runtime',"),
    ('behind `commit at` a parameter goes first', "if d[4] == 'place' or w[0] == 'ask'", "if d[4] in ('place', 'parameter') or w[0] == 'ask'"),
    ('a `let` of the top level is known behind its line only', "out.append((w[1], 'place ' + w[1], n, everywhere, 'place'))", "out.append((w[1], 'place ' + w[1], n, [(n, last)], 'place'))"),
    ('a declared name hides one of the language', PAIR, SKIP("'language' in (a[4], b[4])")),
    ('the first word of a package may be a name', PAIR, SKIP("'package' in (a[4], b[4])")),
    ('an item hides a name that a `use` line binds', PAIR, SKIP("{a[4], b[4]} == {'item', 'use'}")),
    ('two files may bind two items to one name', "a[4] == b[4] == 'use' and a[1] != b[1] or", "False or"),
    ('two files may not bind the same item', "a[4] == b[4] == 'use' and a[1] != b[1] or", "a[4] == b[4] == 'use' or"),
    ('an item is known behind its line only', "out.append((w[1], 'item ' + w[1], n, everywhere, 'item'))\n                elif w[0] == 'place'", "out.append((w[1], 'item ' + w[1], n, [(n, last)], 'item'))\n                elif w[0] == 'place'"),
    ('an item is known in its file only', "everywhere = [(first, last)] if a_test(path) else own +", "everywhere = [(first, last)] if True else own +"),
    ('a `use` line holds for the whole program', "n, [(first, last)], 'use')", "n, everywhere, 'use')"),
    ('the names of a test are known in all files', "everywhere = [(first, last)] if a_test(path) else own +", "everywhere = own +"),
    ('a test does not see the program', "own + [(a, b) for p, a, b in self.reach() if a_test(p)]", "own"),
    ('a folder `tests` holds tests wherever it lies', "path.startswith('tests/')", "'/tests/' in '/' + path"),
    ('a folder whose name ends with `tests` holds tests', "path.startswith('tests/')", "'tests/' in path"),
    ('the board is known in the file of its line only', "out.append((alias, 'board', n, ALWAYS, 'board'))", "out.append((alias, 'board', n, next([(a, b)] for _, a, b in self.reach() if a <= n <= b), 'board'))"),
    ('a project may name two boards', "if k: self.mistakes.append((n, 'R20203'))", "if k: pass"),
    ('an item that is not `pub` can be used', "if item not in items: raise Refused('Q26702')", "pass"),
    ('any item of a package can be bound', "raise Refused('R20201')\n        if item not in items", "return package + ' ' + item\n        if item not in items"),
    ('`std` itself has no items', "if path[0] == 'std' and path[1:2] and", "if False and"),
    ('a package that nobody has is told as a name that nothing has', "if items is None: raise Refused('M00117')", "if items is None: raise Refused('R20201')"),
    ('a package that ships goes before one of the project', "self.packages.get(package, self.ships.get(package))", "self.ships.get(package, self.packages.get(package))"),
    ('a header may show what is not `pub`', "self.mistakes.append((n, 'Q26702'))", "pass"),
    ('two packages may use each other', "self.mistakes.append((n, 'Q26701'))", "pass"),
    ('a ring of packages through a third is not found', "more += [q for p, q in self.needs if p == x]", "more += [b] * ((x, b) in self.needs)"),
    ('a run line in a package is passed over', "if w[2] in ONE_PROGRAM: self.mistakes", "if False: self.mistakes"),
    ('a run line in a test is passed over', "if a_test(path) and w[1] in ONE_PROGRAM: wrong", "if False: wrong"),
    ('two policies are accepted', "elif w[1] in ONCE and w[1] in once", "elif False"),
    ('a program has one run line', "ONCE = ('runtime',", "ONCE = ('run', 'arrow', 'runtime',"),
    ('two tests may have one name', "('all', 'test') if", "(part, 'test') if"),
    ('two expectations of a program differ', "else (part, w[1])", "else ('all', w[1])"),
    ('an expectation and a requirement differ', "else (part, w[1])", "else (part, 'any')"),
    ('a block goes before a thing on the board', "if path[1] in things and not (path[1] in chips and len(path) > 2):", "if path[1] in things and path[1] not in sum(chips.values(), []) and not (path[1] in chips and len(path) > 2):"),
    ('a block cannot be reached through its processor', "rest = path[2:] if path[1] == chip else path[1:]", "rest = path[1:]"),
    ('any word may stand behind the board', "            raise Refused('R20201')\n        return what", "            return 'thing ' + path[1]\n        return what"),
    ('the name of a handle that is gone stays taken', "if d and k >= later: blocks[k][0].remove(d); d[3][0] = (d[3][0][0], n)", "if d and k >= later: pass"),
    ('the name of a handle that is gone is still known', "if d and k >= later: blocks[k][0].remove(d); d[3][0] = (d[3][0][0], n)", "if d and k >= later: blocks[k][0].remove(d)"),
    ('a handle that goes in an inner block stays taken behind it', "if d and k >= later:", "if d and k < len(blocks) - 1 and not blocks[-1][1]: pass\n                        elif d and k >= later:"),
    ('a handle that goes in a cleanup is gone behind it', "if blocks[k][1]), 0)", "if False), 0)"),
    ('a handle that goes in a cleanup is there in its last lines', "[(end + 1, b), (a, n)]", "[(a, b)]"),
    ('a name is known behind the end of its block', "elif w[0] == 'shut': close(blocks.pop(), n)", "elif w[0] == 'shut': blocks[-2][0].extend(blocks[-1][0]); blocks.pop()"),
    ('the names of a body are known in the next one', "while blocks: close(blocks.pop(), n - 1)", "while blocks: close(blocks.pop(), last)"),
    ('a parameter is known in its line only', "out += blocks[0][0]", "out += [(*d[:3], [(n, n)], d[4]) for d in blocks[0][0]]"),
    ('one error may not stand in two sets', "for s, n, known in self.sets:\n            for e, m, too in self.errors:\n                if s == e and", "for s, n, known in self.sets + self.errors:\n            for e, m, too in self.errors:\n                if s == e and n != m and"),
    ('a layout may not be called like an error', "for s, n, known in self.sets:", "for s, n, known in [(d[0], d[2], d[3]) for d in found]:"),
    ('a set may be called like an error', "if s == e and meet(", "if False and meet("),
    ('a set that a `use` line binds may be called like an error', "for s, n, known in self.sets:", "for s, n, known in [x for x in self.sets if self.lines[x[1] - 1].split()[0] != 'use']:"),
    ('the errors of the language are not known', "self.errors += [(e, 0, ALWAYS) for e in self.known_errors]", "pass"),
    ('the errors of a test are known in the program', "sets(n, w[1:], n, everywhere)", "sets(n, w[1:], n, ALWAYS)"),
    ('the errors of a set that a `use` line binds are not known', "sets(('package ' if w[1]", "if False: sets(('package ' if w[1]"),
    ('an error that stands in no set is accepted', "else: wrong.append((n, 'Q25813'))", "else: answers.append('error ' + w[1])"),
    ('the first of two places is named', "wrong.append((max(a[2], b[2]), 'R20203'))", "wrong.append((min(a[2], b[2]), 'R20203'))"),
    ('the last mistake is named', "code = min(wrong)", "code = max(wrong)"),
    ('of two mistakes in one line the one with the greater code is told', "line, code = min(wrong)", "line, code = min(wrong, key=lambda x: (x[0], [-ord(c) for c in x[1]]))"),
]


def main():
    n = sys.argv[1] if len(sys.argv) > 1 else '1500'
    source = open(os.path.join(HERE, 'names.py'), encoding='utf-8').read(); missed = 0
    with tempfile.TemporaryDirectory() as d:
        for k, (name, old, new) in enumerate(WRONG):
            if source.count(old) != 1: missed += 1; print('%-68s the text to exchange is there %d times' % (name, source.count(old))); continue
            path = os.path.join(d, 'wrong_%d.py' % k); open(path, 'w', encoding='utf-8').write(source.replace(old, new))
            run = lambda *a: subprocess.run([sys.executable, '-I', *a], capture_output=True, text=True)
            a = run(os.path.join(HERE, 'names_attack.py'), n, '--seed', str(50 + k), '--with', path)
            m = re.search(r'(\d+) judged otherwise by the walk; (\d+) accepted', a.stdout); walk, moved = (int(m.group(1)), int(m.group(2))) if m else (-1, -1)
            c = run(path, '--check', os.path.join(HERE, 'names.txt')); m = re.search(r', (\d+) wrong', c.stdout); by = int(m.group(1)) if m else -1
            ok = by >= 5 or by < 0; missed += not ok
            print('%-68s judged otherwise %5s, changed by a later version %4s; %3s projects%s' % (name, *('stops' if x < 0 else x for x in (walk, moved, by)), '' if ok else '   MISSED'), flush=True)
    print('%d wrong versions, %d missed' % (len(WRONG), missed))
    return missed > 0


if __name__ == '__main__': sys.exit(main())
