#!/usr/bin/env python3
"""Wrong versions of facts.py, one plausible mistake each: the attack has to see every one, and at least five answers of facts.txt have to change.
A version marked `answers` knows less than it could, which harms nobody, or changes what the attack does not have, such as headers of functions.
usage: python3 -I facts_wrong.py [first] [last]       (facts_attack has to be compiled)"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("the branch goes on behind its end", "join(self.part(yes, a, breaks), self.part(no, b, breaks) if no else b))", "join(self.part(yes, a, breaks), self.part(no, b, breaks) if no else None))"),
    ("the else branch knows what the branch knows", "a, b = self.after(c, True, s), self.after(c, False, s)\n        return", "a, b = self.after(c, True, s), self.after(c, True, s)\n        return"),
    ("an assignment keeps what was known", "            s = self.forget(s, [k])\n", ""),
    ("a loan keeps what was known", "return self.forget(s, self.lends(text))", "return s"),
    ("`<` takes its end in", 'hi = beside(high, False, op == "<", t)', "hi = beside(high, False, False, t)", "answers"),
    ("`>` takes its end in", 'lo = beside(low, True, op == ">", t)', "lo = beside(low, True, False, t)", "answers"),
    ("`or` proves both of its sides", 'if holds == (c.op == "and"): return', "if holds: return"),
    ("where `and` does not hold neither side does", 'if holds == (c.op == "and"): return', 'if holds or c.op == "and": return'),
    ("`not` proves the same", 'if c.op == "not": return self.after(c.a[0], not holds, s)', 'if c.op == "not": return self.after(c.a[0], holds, s)'),
    ("the wrong end of the other number", "low, high = sorted((z * e.unit - d) / p / t.unit for z in (e.lo, e.hi))", "high, low = sorted((z * e.unit - d) / p / t.unit for z in (e.lo, e.hi))"),
    ("a negative factor keeps the direction", "law.FLIP[op] if p < 0 else op\n", "op\n"),
    ("the term beside the name is forgotten", "(z * e.unit - d) / p", "z * e.unit / p"),
    ("`!=` cuts the range anywhere", "if low == f.lo: lo =", "if low < f.hi: lo ="),
    ("every constant is remembered as zero", "nz = nz or low == 0", "nz = True"),
    ("behind a branch the narrower range counts", "Fact(min(a[k].lo, b[k].lo), max(a[k].hi, b[k].hi),", "Fact(max(a[k].lo, b[k].lo), min(a[k].hi, b[k].hi),"),
    ("not zero on one way is enough", "a[k].without_zero() and b[k].without_zero()", "a[k].without_zero() or b[k].without_zero()"),
    ("a loop keeps what was known before it", "s, mine = self.forget(s, self.assigned(part[1])), []\n        c = c and", "s, mine = s, []\n        c = c and"),
    ("a loan in a loop is forgotten at its head", 'out |= self.lends(a[0]) | {', "out |= {"),
    ("a loop forgets what its inner blocks assign", "                if isinstance(x, tuple): out |= self.assigned(x[1])\n", "                pass\n"),
    ("behind a loop its test still holds", "self.after(c, False, s) if c else None\n        self.part(part, go", "self.after(c, True, s) if c else None\n        self.part(part, go"),
    ("a break adds nothing behind the loop", "        for b in mine: out = join(out, b)\n", ""),
    ("behind `orelse` the test does not hold", "self.part(late, go, breaks)", "self.part(late, self.after(c, False, s) if c else s, breaks)"),
    ("the part behind `orelse` never runs", "        if late: out = join(out, self.part(late, go, breaks))\n", "        if late: self.part(late, go, breaks)\n"),
    ("a break in the part behind `orelse` leaves this loop", "self.part(late, go, breaks)", "self.part(late, go, mine)"),
    ("an arm of a match knows that it did not hold", "a, s = self.after(c, True, s), self.after(c, False, s)\n            out", "a, s = self.after(c, False, s), self.after(c, False, s)\n            out"),
    ("a range of one number counts as empty", "if new.lo <= new.hi: return s.but(never,", "if new.lo < new.hi: return s.but(never,"),
    ("the counter of a `for` ends one early", "Fact(x.lo, max(y.hi - last, x.lo))", "Fact(x.lo, max(y.hi - last - 1, x.lo))"),
    ("a `for` keeps what was known before it", "        s = self.forget(s, self.assigned(part[1]))\n        if m:\n", "        if m:\n"),
    ("a lock knows what the last one knew", """        for k in names: s = self.new(k, self.types[k], s)
        s = self.part(part, s, mine)
        self.kept |= set(names)
        breaks += [b.without(names) for b in mine]
        return self.behind(end, s and s.without(names))
""", """        for k in names: s = s if k in s else self.new(k, self.types[k], s)
        s = self.part(part, s, mine)
        self.kept |= set(names)
        breaks += mine
        return self.behind(end, s)
"""),
    ("a limit passes only at the end of its block", "self.part(late, self.forget(s, self.assigned(part[1])), breaks)", "self.part(late, a, breaks)"),
    ("a limit passes only at the start of its block", "self.part(late, self.forget(s, self.assigned(part[1])), breaks)", "self.part(late, s, breaks)"),
    ("a cleanup knows what holds at its line", "self.part(part, self.forget(s, self.assigned(rest)), [])", "self.part(part, s, [])"),
    ("a cleanup leaves the names as they were", "return None if s is None else self.forget(s, late)", "return s"),
    ("a cleanup is forgotten on the way of a break", "breaks += [self.forget(b, late) for b in mine]", "breaks += mine"),
    ("what is done after a failed call is forgotten", "join(s, self.part(part, s, breaks)))\n\n    def behind", "self.part(part, s, breaks) and s)\n\n    def behind"),
    ("the right side does not know the left one", 'self.inside(n.a[1], self.after(n.a[0], n.op != "or", s))', "self.inside(n.a[1], s)", "answers"),
    ("a value does not remember that it is not zero", "Fact(v.lo, v.hi, v.nz)", "Fact(v.lo, v.hi)", "answers"),
    ("the type of a name is what a test has proved of its value", "w = v if self.wide.how == \"const\" else self.wide ", "w = v ", "answers"),
    ("a parameter that is passed on counts as a copy", " or a in self.lent and (i >= len(takes) or takes[i][:5] == \"&mut \")", "", "answers"),
    ("a test of constants proves nothing", "if known is not None: return s.but(known != holds)", "if known is not None: return s", "answers"),
    ("a place that nothing reaches is judged like others", "if not s.never or no.args[0] not in JUDGED: self.codes", "if True: self.codes", "answers"),
    ("a place that nothing reaches is not looked at", "if not s.never or no.args[0] not in JUDGED: self.codes", "if not s.never: self.codes", "answers"),
    ("a wait ends what was known", 'elif w not in ("sleep", "await"): s =', 'elif w in ("sleep", "await"): s = self.forget(s, list(s))\n        else: s =', "answers"),
    ("a shared object is narrowed like a name", "        if n.op == \"name\" and n.text in self.kept: raise No(\"Q34101\", n.text)\n".replace("'", '"'), "", "answers"),
    ("the counter of one slice is an index of every slice", "n.a[0].text == self.tied.get(base.text, [0])[0] and d", "base.text in self.tied and d", "answers"),
    ("a counter reaches the end of a slice", "base.text[:-5], -d - bool(m[2])", "base.text[:-5], -d + 1 - bool(m[2])", "answers"),
    ("a counter to `..=s.len` stays below the end", "base.text[:-5], -d - bool(m[2])", "base.text[:-5], -d", "answers"),
    ("a slice has one element at least", 'Num(0, s[k + "__len"].lo, how', 'Num(0, max(1, s[k + "__len"].lo), how', "answers"),
    ("a test of the length says nothing", 'Num(0, s[k + "__len"].lo, how', "Num(0, 0, how", "answers"),
    ("the index of a store is not looked at", 'if k[-1] == "]": floats.into(self.number(e, s), self.number(k, s).type, [], "=")', 'if k[-1] == "]": self.number(e, s)', "answers"),
    ("an untyped name has the type that its range makes", "type=w.type or False)", "type=w.type or Num(int(w.lo), int(w.hi), w.unit, kind=w.kind))", "answers"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    source = open(os.path.join(HERE, "facts.py")).read()
    for k, (name, old, new, *mark) in enumerate(WRONG):
        if not first <= k <= last: continue
        assert source.count(old) == 1, (name, source.count(old))
        work = os.path.join(HERE, "wrong_facts_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in ("lines.py", "bodies.py", "number_law.py", "floats.py"): shutil.copy(os.path.join(HERE, f), work)
        path = os.path.join(work, "facts.py")
        open(path, "w").write(source.replace(old, new))
        got = subprocess.run([sys.executable, "-I", path, "--check", os.path.join(HERE, "facts.txt")], capture_output=True, text=True)
        differ = int((re.search(r"(\d+) differ", got.stdout) or [0, 0])[1]) if not got.stderr else 999
        got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "facts_attack.py"), "random", str(300 + k), "1200", path], capture_output=True, text=True)
        seen = int((re.search(r"wrong (\d+)", got.stdout) or [0, -1])[1])
        bad = differ < 5 or seen < 1 and not mark
        blind += bad
        print("%-52s attack %s, answers %s%s" % (name, seen if seen >= 0 else "stopped: " + got.stderr.strip().split("\n")[-1][:80], differ if differ < 999 else "stopped", "   <<<" if bad else ""), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
