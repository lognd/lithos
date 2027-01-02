#!/usr/bin/env python3
"""Which thing a name means: the rules of 01_programs.md, sections 1.2 to 1.6.

Usage: python3 -I names.py FILE ..               prints the answer for each project of the files
       python3 -I names.py --check names.txt     compares the answers with those in the file

A project is a block of lines; an empty line ends it. A line that begins with `#` is a note.

  language <name> ..                 the names that need no path and no `use`; `!<error>` is an error of the language
  ships <package> <item> ..          a package that comes with lithos, a name of two words such as `std.control`, or `std`
                                     itself; `-item` is one that it does not mark `pub`
  package <package> <item> ..        a package of the project
  shows <package> <item> <item> ..   the header of the first item shows the others
  needs <package> <package>          the first uses the second
  inside <package> <kind>            a file of the package has a line of this kind: `run`, `const` ..
  board <alias> <name> ..            the things on the board; `<name>=<block>,<block>` is its processor with its blocks
  `<name>=<error>,<error>` in place of a name is a set of errors, in the lines above and as an item
  file <path>                        a file of the program, or a test when its path begins with `tests/`
    cuprite <alias>                  the line `use cuprite:.. as <alias>;`. Without it the alias of the head counts
    use <package> <item> ..          binds the items in this file
    line <kind>                      a line of this kind: `run`, `arrow`, `runtime`, `policy`, `mode`, or `claim` at the top level
    item <name>                      a task, function, constant, mode, layout ..
    place <name>                     a `let`, `shared`, `event` or ring of the top level
    body <name>                      an item with a body; the names behind it are its parameters: body blink led
      name <name>                    a `let`, `var` or `static` of the body
      open  /  shut                  a block begins, ends; `open later` begins that of a `defer` or `errdefer`
      gone <name>                    the handle of this name is gone, a later `let` may fill it again
      ask <path>                     what does it mean here?
      commit <name>                  what does it mean behind `commit at`?
    ask <path>                       the same between two items, as on a run line
    fails <name>                     what does it mean behind the `!` of a type?
    label <kind> <name>              the word behind `test`, `expect`, `require` or `step`

The answer: for an accepted project `= <answer to each ask>, ..`, such as `item blink`, `place fan`, `std.control pid`,
`name x 7` (with its line in the project), `thing led`, `block u2 tim1`, `set StoreError`, `error Crc`; for a refused one
`= <code> <line>` for the first mistake, in the order of the lines. The use of a name that is declared twice is no second
mistake. Whether a body may use what a name means is another question (`Q34018`).
"""
import sys

ALWAYS = [(0, 10 ** 9)]
ONE_PROGRAM = ('run', 'arrow', 'runtime', 'policy', 'budget', 'fuses', 'watchdog', 'mode', 'claim')     # not in a test, not in a package
ONCE = ('runtime', 'policy', 'budget', 'fuses', 'watchdog')


class Refused(Exception): pass


def projects(path):
    block = []
    for line in open(path, encoding='utf-8'):
        text = line.split('#')[0].strip()
        if text: block.append(text)
        elif not line.strip() and block: yield block; block = []
    if block: yield block


def a_test(path): return path.startswith('tests/')


def meet(p, q): return any(x <= v and u <= y for x, y in p for u, v in q)


class Project:
    def __init__(self, lines):
        self.language, self.ships, self.packages, self.files = [], {}, {}, []
        self.board, self.alias, self.known_errors, self.mistakes = None, None, [], []
        self.lines, self.inside, self.sets, self.errors, self.needs, self.bodies = lines, {}, [], [], [], []
        for n, line in enumerate(lines, 1):
            w = line.split()
            if w[0] in ('language', 'ships', 'package', 'item'):
                where = n if w[0] == 'item' else ' '.join(w[:1 if w[0] == 'language' else 2])
                self.inside.setdefault(where, {}).update(x.split('=') for x in w if '=' in x); w = [x.split('=')[0] for x in w]
            if w[0] == 'language': self.language += [x for x in w[1:] if x[0] != '!']; self.known_errors += [x[1:] for x in w[1:] if x[0] == '!']
            elif w[0] in ('ships', 'package'): (self.ships if w[0] == 'ships' else self.packages)[w[1]] = w[2:]
            elif w[0] == 'shows':
                if any('-' + x in self.packages[w[1]] for x in w[3:]) and w[2] in self.packages[w[1]]: self.mistakes.append((n, 'Q26702'))
            elif w[0] == 'needs':
                self.needs.append((w[1], w[2]))
                if self.leads(w[2], w[1]): self.mistakes.append((n, 'Q26701'))
            elif w[0] == 'inside':
                if w[2] in ONE_PROGRAM: self.mistakes.append((n, 'R10218'))
            elif w[0] == 'board': self.alias = w[1]; self.board = ([x.split('=')[0] for x in w[2:]], {x.split('=')[0]: x.split('=')[1].split(',') for x in w[2:] if '=' in x})
            elif w[0] == 'file': self.files.append((w[1], n, []))
            else: self.files[-1][2].append((n, w))

    def leads(self, a, b):
        """whether package a needs package b, itself or through others"""
        seen, more = set(), [a]
        while more:
            x = more.pop()
            if x == b: return True
            if x not in seen: seen.add(x); more += [q for p, q in self.needs if p == x]
        return False

    # ---- every declaration with the stretch of lines in which its name is known ----
    def declarations(self):
        """(name, answer, line, [(first line, last line), ..], kind)"""
        def sets(where, names, n, known):                              # the sets among these names, and their errors
            for x in names:
                if x in self.inside.get(where, {}): self.sets.append((x, n, known)); self.errors += [(e, n, known) for e in self.inside[where][x].split(',')]
        out = [(x, 'language ' + x, 0, ALWAYS, 'language') for x in self.language]; sets('language', self.language, 0, ALWAYS)
        self.errors += [(e, 0, ALWAYS) for e in self.known_errors]
        out += [(x, 'package ' + x, 0, ALWAYS, 'package') for x in sorted({p.split('.')[0] for p in ('std', 'lib', *self.packages)})]
        own = [(a, b) for path, a, b in self.reach() if not a_test(path)]
        boards = [(n, w[1]) for _, _, l in self.files for n, w in l if w[0] == 'cuprite']
        if self.board and not boards: out.append((self.alias, 'board', 0, ALWAYS, 'board'))
        for k, (n, alias) in enumerate(boards):
            if k: self.mistakes.append((n, 'R20203'))                  # a project has one board
            else: self.alias = alias; out.append((alias, 'board', n, ALWAYS, 'board'))
        for path, first, last in self.reach():
            everywhere = [(first, last)] if a_test(path) else own + [(a, b) for p, a, b in self.reach() if a_test(p)]
            lines = next(l for p, a, l in self.files if a == first)
            mine = ()                                                  # the parameters of the body
            blocks = []                                                # open blocks: (the names that end with it, runs later)
            def close(block, end):
                for d in block[0]: d[3][0] = (d[3][0][0], end)
            for n, w in lines:
                if w[0] in ('use', 'item', 'place', 'body', 'cuprite', 'line') and blocks:
                    self.bodies[-1] = (self.bodies[-1][0], n - 1, mine); mine = ()
                    while blocks: close(blocks.pop(), n - 1)
                if w[0] == 'use':
                    sets(('package ' if w[1] in self.packages else 'ships ') + w[1], w[2:], n, [(first, last)])
                    out += [(x, w[1] + ' ' + x, n, [(first, last)], 'use') for x in w[2:]]
                elif w[0] == 'item': sets(n, w[1:], n, everywhere); out.append((w[1], 'item ' + w[1], n, everywhere, 'item'))
                elif w[0] == 'place': out.append((w[1], 'place ' + w[1], n, everywhere, 'place'))
                elif w[0] == 'body':
                    mine = w[2:]; self.bodies.append((n, last, mine))
                    out.append((w[1], 'item ' + w[1], n, everywhere, 'item'))
                    blocks = [([(x, 'name %s %d' % (x, n), n, [(n, last)], 'parameter') for x in w[2:]], False)]
                    out += blocks[0][0]
                elif w[0] == 'name': blocks[-1][0].append((w[1], 'name %s %d' % (w[1], n), n, [(n, last)], 'parameter' if w[1] in mine else 'name')); out.append(blocks[-1][0][-1])
                elif w[0] == 'open': blocks.append(([], w[1:] == ['later']))
                elif w[0] == 'shut': close(blocks.pop(), n)
                elif w[0] == 'gone':
                    # in a cleanup it is gone to the end of the cleanup only: the lines behind it run before
                    later = next((k for k in range(len(blocks) - 1, -1, -1) if blocks[k][1]), 0)
                    for k in range(len(blocks) - 1, -1, -1):
                        d = next((d for d in reversed(blocks[k][0]) if d[0] == w[1]), None)
                        if d and k >= later: blocks[k][0].remove(d); d[3][0] = (d[3][0][0], n)
                        elif d:
                            end = self.end_of_block(lines, n, len(blocks) - later)
                            blocks[k][0].remove(d); out.remove(d); a, b = d[3][0]
                            # known in front of this line and behind the cleanup; the second stretch ends like the first one did
                            whole = (d[0], d[1], d[2], [(end + 1, b), (a, n)] + d[3][1:], d[4]); blocks[k][0].append(whole); out.append(whole)
                        if d: break
            while blocks: close(blocks.pop(), last)
        return out

    @staticmethod
    def end_of_block(lines, n, depth):
        for m, w in lines:
            if m > n: depth += (w[0] == 'open') - (w[0] == 'shut')
            if m > n and depth == 0: return m
        return lines[-1][0]

    def reach(self):
        """(path, first line, last line) of each file"""
        ends = [n - 1 for p, n, l in self.files[1:]] + [len(self.lines)]
        return [(p, n, e) for (p, n, l), e in zip(self.files, ends)]

    # ---- the rules ----
    def judge(self):
        found = self.declarations(); wrong = list(self.mistakes); twice = set()
        for i, a in enumerate(found):
            for b in found[:i]:
                if a[0] != b[0]: continue
                if {a[4], b[4]} == {'parameter', 'place'}: continue    # a body reaches a place through its parameters
                if a[4] == b[4] == 'use' and a[1] != b[1] or meet(a[3], b[3]): wrong.append((max(a[2], b[2]), 'R20203')); twice.add(a[0])
        for s, n, known in self.sets:
            for e, m, too in self.errors:
                if s == e and meet(known, too): wrong.append((max(n, m), 'R20203')); twice.add(s)
        answers, once, labels = [], set(), {}
        for path, first, lines in self.files:
            part = first                                               # the test or the body in which a label stands
            for n, w in lines:
                if w[0] in ('item', 'body', 'place') or w[:2] in (['label', 'test'], ['label', 'bringup']): part = n
                if w[0] == 'label':
                    key = ('all', 'test') if w[1] in ('test', 'bringup') else (part, w[1])
                    if w[2] in labels.setdefault(key, set()): wrong.append((n, 'R20203'))
                    labels[key].add(w[2])
                if w[0] == 'line':
                    if a_test(path) and w[1] in ONE_PROGRAM: wrong.append((n, 'R10218'))
                    elif w[1] in ONCE and w[1] in once: wrong.append((n, 'M00125' if w[1] == 'runtime' else 'R20203'))
                    once.add(w[1])
                if w[0] == 'use':
                    for x in w[2:]:
                        try: self.of_package(w[1], x)
                        except Refused as e: wrong.append((n, str(e)))
                if w[0] in ('ask', 'commit') and w[1].split('.')[0] not in twice:
                    try: answers.append(self.meaning(w[1].split('.'), n, [d for d in found if d[4] == 'place' or w[0] == 'ask'], w[0] == 'commit'))
                    except Refused as e: wrong.append((n, str(e)))
                if w[0] == 'fails' and w[1] not in twice:
                    kinds = [kind for kind, l in (('set', self.sets), ('error', self.errors)) for x, _, known in l if x == w[1] and any(a <= n <= b for a, b in known)]
                    if kinds: answers.append(kinds[0] + ' ' + w[1])
                    else: wrong.append((n, 'Q25813'))
        if wrong: line, code = min(wrong); return '%s %d' % (code, line)
        return ', '.join(answers)

    def of_package(self, package, item):
        items = self.packages.get(package, self.ships.get(package))    # a package of the project goes before one that ships
        if items is None: raise Refused('M00117')
        if item not in items and '-' + item not in items: raise Refused('R20201')
        if item not in items: raise Refused('Q26702')
        return package + ' ' + item

    def meaning(self, path, line, found, timer):
        known = [d for d in found if d[0] == path[0] and any(a <= line <= b for a, b in d[3])]
        if not timer and any(a <= line <= b and path[0] in names for a, b, names in self.bodies): known = [d for d in known if d[4] != 'place']
        if not known: raise Refused('R20201')
        what = known[0][1]
        if what.startswith('package '):
            if path[0] == 'std' and path[1:2] and path[1] in self.ships.get('std', []): return self.of_package('std', path[1])
            if len(path) < 3: raise Refused('R20201')
            return self.of_package('.'.join(path[:2]), path[2])
        if what == 'board' and len(path) > 1:
            things, chips = self.board
            if path[1] in things and not (path[1] in chips and len(path) > 2): return 'thing ' + path[1]
            for chip, blocks in chips.items():
                rest = path[2:] if path[1] == chip else path[1:]
                if rest and rest[0] in blocks: return 'block %s %s' % (chip, rest[0])
            raise Refused('R20201')
        return what


def main():
    check = sys.argv[1] == '--check'; n = wrong = 0
    for f in sys.argv[2 if check else 1:]:
        for lines in projects(f):
            want = [l[1:].strip() for l in lines if l.startswith('=')]; got = Project([l for l in lines if not l.startswith('=')]).judge(); n += 1
            if not check: print(got)
            elif [got] != want: wrong += 1; print('project %d of %s: %s, wanted %s' % (n, f, got, want))
    if check: print('%d projects, %d wrong' % (n, wrong))
    return wrong > 0


if __name__ == '__main__': sys.exit(main())
