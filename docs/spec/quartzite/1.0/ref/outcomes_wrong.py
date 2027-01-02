#!/usr/bin/env python3
"""Runs wrong versions of outcomes.py: the second program has to come to another answer for each, and so have at least five of the vectors.
usage: python3 -I outcomes_attack.py 1 10000 random.txt            random programs with the answers of the second program
       python3 -I outcomes_wrong.py random.txt [<from> <to>]"""
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
FILES = "outcomes.py outcomes_read.py outcomes_check.py".split()
R, C, D = "outcomes.py", "outcomes_check.py", "outcomes_read.py"
WRONG = [
    ("cleanups in the order of the text", R, "for s in reversed(cleanups):", "for s in cleanups:"),
    ("errdefer runs on none", R, 'way.value[0] == "err")', 'way.value[0] != "ok")'),
    ("errdefer does not run when a limit stops a wait", R, 'bad = way and (way.kind == "stop" or way', "bad = way and (way"),
    ("errdefer runs on every return", R, 'way.kind == "return" and way.value[0] == "err")', 'way.kind == "return")'),
    ("a panic runs the cleanups", R, '        if way and way.kind == "panic":\n            raise way\n', ""),
    ("`continue` runs no cleanup", R, 'if way and way.kind == "panic":', 'if way and way.kind in ("panic", "continue"):'),
    ("`break` runs no cleanup", R, 'if way and way.kind == "panic":', 'if way and way.kind in ("panic", "break"):'),
    ("a limit stops a cleanup", R, "self.under(None, lambda: self.block(s.body, here))", "self.block(s.body, here)"),
    ("a cleanup counts from the start of its block", R, "        here, cleanups, way = names + [{}], [], None\n", '        here, cleanups, way = names + [{}], [s for s in b.body if s.kind == "cleanup"], None\n        b = type("B", (), {"body": [s for s in b.body if s.kind != "cleanup"]})\n'),
    ("both sides of `and` and `or` run", R, "return self.ev(e.b, names) if a[1] == (k == \"and\") else a", 'b = self.ev(e.b, names)\n            return ("ok", a[1] and b[1] if k == "and" else a[1] or b[1])'),
    ("the count of a loop is one round more", R, 'if k == "loop" and i == s.n:', 'if k == "loop" and i > s.n:'),
    ("the count is asked before the condition", R, '''                if k == "loop" and s.c and not self.ev(s.c, names)[1]:
                    break
                if k == "loop" and i == s.n:
                    self.block(s.rest, names)
                    break
''', '''                if k == "loop" and i == s.n:
                    self.block(s.rest, names)
                    break
                if k == "loop" and s.c and not self.ev(s.c, names)[1]:
                    break
'''),
    ("the part behind `orelse` runs after a break too", R, '''                    if w.kind == "break":
                        break
''', '''                    if w.kind == "break":
                        if k == "loop":
                            self.block(s.rest, names)
                        break
'''),
    ("what stands behind `orelse` and `catch` always runs", R, 'return v if v[0] == "ok" else self.side(e.h, names)', 'h = self.side(e.h, names)\n        return v if v[0] == "ok" else h'),
    ("the inner limit answers for the outer one", R, "                if w.to is not limit:\n                    raise\n                return", '                if w.kind != "stop":\n                    raise\n                return'),
    ("the last arm that fits", R, "        for arm in e.arms:\n", "        for arm in reversed(e.arms):\n"),
    ("a range lacks its last number", D, "set(range(lo, hi + 1))", "set(range(lo, hi)) or {lo}"),
    ("a value is computed after the cleanups of its block", R,
     'raise Way(k, self.ev(s.e, names) if s.e else ("ok", None))', 'raise Way(k, lambda: self.ev(s.e, names) if s.e else ("ok", None))',
     'way.value[0] == "err")', 'not callable(way.value) and way.value[0] == "err")',
     "        if way:\n            raise way\n", "        if way and callable(way.value):\n            way.value = way.value()\n        if way:\n            raise way\n"),
    ("none and errors of a chain leave the body", R, 'return self.ev(e.then, names + [{"%": v}]) if v[0] == "ok" else v', 'if v[0] == "ok":\n                return self.ev(e.then, names + [{"%": v}])\n            raise Way("return", v)'),
    ("an outcome is asked for at the end of its block only", C, "            self.go(ways)\n", '            self.go({c: f for c, f in ways.items() if c != "ok"})\n'),
    ("a `try` is no way out", C, '                self.go({c: f for c, f in e.e.ways.items() if c != "ok"})\n', ""),
    ("`try` goes on with all that is open", C, '                self.flow = e.e.ways.get("ok")\n', "                self.flow = joined(e.e.ways.values())\n"),
    ("a wait that a limit stops is no way out", C, "        if e.name in self.c.waits:\n            self.may_stop()\n", ""),
    ("a limit behind an expression ends it at its end only", C, 'Timeout=join(e.e.ways.get("Timeout"), B.rec.stops))', "Timeout=joined(e.e.ways.values()))"),
    ("a limit takes back what its expression has taken", C, '            B = Block("within", N("rec", e.at, stops=None))\n', '            start, B = self.flow, Block("within", N("rec", e.at, stops=None))\n',
     'Timeout=join(e.e.ways.get("Timeout"), B.rec.stops))', "Timeout=start)"),
    ("what stands behind `catch` begins with all that is open", C, '        self.flow = joined(f for c, f in x.ways.items() if c != "ok")\n', "        self.flow = joined(x.ways.values())\n"),
    ("the value goes on with all that was open for `catch`", C, 'good, h, void = x.ways.get("ok"), e.h,', "good, h, void = joined(x.ways.values()), e.h,"),
    ("each arm begins with all that is open", C, "joined(ways.get(c) for c in takes) if outcome else start", "start"),
    ("only a direct call can be stopped", C, '            self.stopped |= {g for f in self.stopped & set(p.order) for g, how in where[f] if how == "free"}\n', "            pass\n"),
    ("a public function is stopped only by a call that is seen", C, " | {f for f in p.order if p.fns[f].pub}", ""),
    ("a function that calls a waiting one does not wait", C, "            self.waits |= {f for f in p.order if any(g in self.waits for g, _ in where[f])}\n", "            pass\n"),
    ("`break` and `continue` are no ways out", C, "setattr(left[-1].rec, k, join(getattr(left[-1].rec, k), self.out(left)))", "setattr(left[-1].rec, k, join(getattr(left[-1].rec, k), self.flow))"),
    ("taken in one branch is taken", C, "return b if a is None else a if b is None else a | b", "return b if a is None else a if b is None else a & b"),
    ("a loop runs at least one round", C, "        self.flow = asked\n        if s.kind == \"loop\" and s.rest:", '        self.flow = asked = join(self.flow, getattr(rec, "continue"))\n        if s.kind == "loop" and s.rest:'),
    ("a cleanup takes no outcome", C, "                    self.blocks = blocks[:blocks.index(B) + 1]\n                    self.block(s.body, Block(\"cleanup\"))\n", "                    pass\n"),
    ("the right side of `and` always runs", C, "self.flow = join(short, self.flow)\n        elif k == \"not\"", "self.flow = self.flow\n        elif k == \"not\""),
    ("the step of a chain always runs", C, "                e.ways[c] = join(e.ways.get(c), e.e.ways[c])\n", "                e.ways[c] = self.flow\n"),
    ("a parameter need not be taken", C, "            self.fill(B, name, t, at)\n", "            self.fill(B, name, t, at, False)\n"),
    ("`_ = f();` takes an outcome", C, "            self.effect(s.e, s.drop)\n", "            self.ty(s.e) if s.drop else self.effect(s.e)\n"),
    ("a value that goes nowhere is accepted", C, "            elif not drop:\n                self.find(\"Q20328\", x.at)\n", ""),
    ("`_ =` does not take a plain value either", C, "            elif not drop:\n", "            else:\n"),
    ("an error is gone behind `_ = f() catch 0;`", C, "                self.find(\"Q34123\", x.word)\n", "                pass\n"),
    ("a way out behind `catch` drops the error", C, "x.h.kind not in LEAVES + (\"block\",) and not list(calls(x.h))", "x.h.kind != \"block\" and not list(calls(x.h))"),
    ("a second name for an outcome takes it for good", C, "            self.fill(self.blocks[-1], s.name, t, s.e.at)", '            self.fill(self.blocks[-1], s.name, t, s.e.at, s.e.kind != "name")'),
    ("`error(x)` has every error of the outcome", C, "T(None, False, errors or {\"?\"})", 'T(None, False, t.errs or {"?"})'),
    ("a match may forget none", C, "        if left and outcome != t.plain():", '        if [c for c in left if c != ("none",)] and outcome != t.plain():'),
    ("an arm for an error that cannot come is accepted", C, "            if not takes and outcome != t.plain():", '            if not takes and outcome != t.plain() and not any(p[0] == "error" for p in arm.pats):'),
    ("`_` may do nothing with an error", C, "            if stmt and errors and arm.way.kind == \"block\"", '            if stmt and errors and arm.pats[0][0] != "rest" and arm.way.kind == "block"'),
    ("a step that adds no new error has the plain mark", C, '        elif not f.plain() and e.m == "|>":', '        elif (f.errs - t.errs or f.none > t.none) and e.m == "|>":'),
    ("every step behind a value that can fail has the other mark", C, "        if e.first and not t.plain():", "        if not t.plain():"),
    ("the absent value is asked for before the errors", C, '''        elif t.errs - g.errs:
            self.find("Q25805", at)
        elif t.none and not g.none:
            self.find("Q25806", at)
''', '''        elif t.none and not g.none:
            self.find("Q25806", at)
        elif t.errs - g.errs:
            self.find("Q25805", at)
'''),
    ("a limit adds no error", C, 'return T(t.ok, t.none, t.errs | {"Timeout"})', "return T(t.ok, t.none, t.errs)"),
    ("`!auto` forgets what `return` gives", C, "            self.errs |= t.errs\n", "            self.errs |= t.errs if tried else set()\n"),
    ("a block behind `catch` may end without a value", C, "            if value and self.flow is not None:\n                self.find(\"Q25833\", x.end)\n", ""),
    ("the end of a function is not asked for", C, '            self.find("Q25833", f.body.end)\n', "            pass\n"),
    ("`orelse return none` is accepted", C, '            self.find("Q25829", e.word)\n', "            pass\n"),
    ("a match that only hands on is accepted", C, '            self.find("Q25829", e.at)\n', "            pass\n"),
]


DRIVER = """import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import outcomes
most = int(sys.argv[3])
for k, (text, want) in enumerate(outcomes.programs(sys.argv[2])):
    try:
        got = outcomes.results(text)
    except Exception as e:
        got = [str(e)]
    if got != want:
        print(k)
        most -= 1
        if not most:
            break
"""


def changed(source, *pairs):
    """The source with each pair of texts, the old one and the new one, exchanged."""
    for old, new in zip(pairs[::2], pairs[1::2]):
        assert source.count(old) == 1, (source.count(old), old)
        source = source.replace(old, new)
    return source


def differ(d, vectors, most=10 ** 6):
    """The programs of a file on which the version in the directory d comes to another answer, or stops; only the first `most` of them."""
    got = subprocess.run([sys.executable, "-I", "-c", DRIVER, d, vectors, str(most)], capture_output=True, text=True)
    assert not got.stderr, got.stderr
    return [int(x) for x in got.stdout.split()]


def main():
    missed = 0
    some = WRONG[int(sys.argv[2]):int(sys.argv[3])] if len(sys.argv) > 3 else WRONG
    for name, file, *pairs in some:
        with tempfile.TemporaryDirectory() as d:
            for f in FILES:
                shutil.copy(os.path.join(HERE, f), d)
            open(os.path.join(d, file), "w").write(changed(open(os.path.join(HERE, file)).read(), *pairs))
            seen, by = len(differ(d, os.path.abspath(sys.argv[1]), 20)), len(differ(d, os.path.join(HERE, "outcomes.txt")))
        bad = seen == 0 or by < 5
        missed += bad
        print("%-62s %s random programs, %3d vectors%s" % (name, "20 or more" if seen == 20 else "%10d" % seen, by, "  MISSED" if bad else ""), flush=True)
    print("%d wrong versions, %d missed" % (len(some), missed))


if __name__ == "__main__":
    main()
