#!/usr/bin/env python3
"""Wrong versions of quantities.py and of the table of units, one plausible mistake each: the attack has to see every one, and at least five answers of
quantities.txt have to change. A version marked `answers` changes only which lines are refused, and with which code, not what an accepted line means.
usage: python3 -I quantities_wrong.py [first] [last]"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("two points of a scale are added", "if both and (x.point != y.point or op != \"-\") or y.point", "if y.point"),
    ("the difference of two points is a point", "            if both: scale = False\n", ""),
    ("a point is taken from a distance", " or y.point and not x.point and op != \"+\": raise", ": raise"),
    ("a point and a distance are compared, chosen and stored", "    if x.kind == y.kind and x.point != y.point: raise", "    if False: raise"),
    ("a point is multiplied", "        else: raise No(\"R25303\", \"`%s`: a point of a scale is not", "        elif False: raise No(\"R25303\", \"`%s`: a point of a scale is not"),
    ("turns beside radians have the code of any other two kinds", "    if x.kind != y.kind and without_angle(x.kind) == without_angle(y.kind) and not bare(x) and not bare(y): raise", "    if False: raise", "answers"),
    ("a radian is a turn", '"rad": (0,) * 5 + (1,)', '"rad": (0,) * 6 + (1,)', "lines"),
    ("turns become radians the wrong way round", "    return t.kind[5] - x.kind[5]", "    return x.kind[5] - t.kind[5]"),
    ("the factor from turns to radians is not rounded first", "        f = floats.near(x.unit / t.unit * TWO_PI ** p)\n", "        f = x.unit / t.unit * TWO_PI ** p\n"),
    ("pi is 3.1416", "TWO_PI = 2 * (16 * arctan_of(5) - 4 * arctan_of(239))", "TWO_PI = Q(62832, 10000)"),
    ("an hour has 60 seconds", '"h": (Q(3600), KIND["s"])', '"h": (Q(60), KIND["s"])', "lines"),
    ("a watt hour is 1000 joule", '("Wh", Q(3600), "J")', '("Wh", Q(1000), "J")', "lines"),
    ("a turn in a minute is a turn in a second", '"rpm": (Q(1, 60), ', '"rpm": (Q(1), ', "lines"),
    ("a degree is a hundredth of a turn", '"deg": (Q(1, 360), KIND["rev"])', '"deg": (Q(1, 100), KIND["rev"])', "lines"),
    ("henry and farad are one kind", '"H": (2, 1, -2, -2)', '"H": (-2, -1, 4, 2)', "lines"),
    ("milli and micro are exchanged", '"u": Q(1, 10 ** 6), "m": Q(1, 1000)', '"m": Q(1, 10 ** 6), "u": Q(1, 1000)', "lines"),
    ("a gram counts as a kilogram", '("g", Q(1, 1000), "kg")', '("g", Q(1), "kg")', "lines"),
    ("a wait counts no tick for its phase", "n = ceil(d * f * (1 + tol)) + 1", "n = ceil(d * f * (1 + tol))"),
    ("a wait trusts the clock", "n = ceil(d * f * (1 + tol)) + 1", "n = ceil(d * f) + 1"),
    ("a wait takes the slow end of the clock", "n = ceil(d * f * (1 + tol)) + 1", "n = ceil(d * f * (1 - tol)) + 1"),
    ("angles that go round have an order", "    raise No(\"R25214\"", "    if op in whole.TRUTH: return truth(lambda v: whole.TRUTH[op](x.at(v), y.at(v)))\n    raise No(\"R25214\""),
    ("the sum of two angles does not go round", "(q.at(v) if op == \"+\" else -q.at(v))) % TURN", "(q.at(v) if op == \"+\" else -q.at(v)))"),
    ("the short way is the long way", "(x.at(v) + TURN // 2) % TURN - TURN // 2", "x.at(v) - TURN"),
    ("an angle that goes round rounds a constant without a word", "[r] if r else [], op)", "[r or \".round\"], op)"),
    ("a constant beside radians in f32 stays in turns", "    return const(x.lo * x.unit * TWO_PI ** p, t.kind)", "    return const(x.lo * x.unit, t.kind)"),
    ("a unit alone is a type for a name", '            if t.how == "any": raise No("R20102"', '            if False: raise No("R20102"', "lines", "answers"),
    ("behind `/` everything stands below the line", 're.findall(r"([*/]?)([A-Za-z]+|1|%)(?:\\^(-?\\d+))?", text):\n', 're.findall(r"([*/]?)([A-Za-z]+|1|%)(?:\\^(-?\\d+))?", text.replace("*", "/") if "/" in text else text):\n', "lines", "answers"),
    ("a unit of the program hides one of the table", "            if a[1] in UNIT or a[1] in ALIAS or a[1] in (\"bits\", \"cycles\"): raise", "            if False: raise", "lines", "answers"),
    ("a period between two ticks is cut", '        if (d * f).denominator != 1: raise No("Q34808"', '        if False: raise No("Q34808"', "answers"),
    ("a unit is changed by one product with the rounded factor", "    v, p, q = near(v), near(Q(s.numerator)), near(Q(s.denominator))\n", "    v, p, q = near(v), near(s), Q(1)\n", "floats"),
    ("the product on the way into another unit is not rounded", "    w = near(v * p)\n", "    w = v * p\n", "floats"),
    ("a product that is too great on the way is forgotten", "    if abs(w) == INF and q != 1: raise", "    if False: raise", "floats", "answers"),
    ("an Instant takes any part of a tick", "% TICK: raise No(\"R25009\"", "% TICK and False: raise No(\"R25009\"", "answers"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    for k, (name, old, new, *mark) in enumerate(WRONG):
        if not first <= k <= last: continue
        work = os.path.join(HERE, "wrong_quantities_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in ("lines.py", "number_law.py", "floats.py", "quantities.py"): shutil.copy(os.path.join(HERE, f), work)
        path = os.path.join(work, "lines.py" if "lines" in mark else "floats.py" if "floats" in mark else "quantities.py")
        source = open(path).read()
        assert source.count(old) == 1, (name, source.count(old))
        open(path, "w").write(source.replace(old, new))
        path = os.path.join(work, "quantities.py")
        got = subprocess.run([sys.executable, "-I", path, "--check", os.path.join(HERE, "quantities.txt")], capture_output=True, text=True)
        differ, seen = int((re.search(r"(\d+) differ", got.stdout) or [0, 999])[1]), 0
        for mode, n in (("lines", "8000"), ("angles", "300"), ("units", "300"), ("waits", "60")):
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "quantities_attack.py"), mode, str(300 + k), n, path], capture_output=True, text=True)
            seen += int((re.search(r"wrong (\d+)", got.stdout) or [0, 1 if got.stderr else 0])[1])
        bad = differ < 5 or seen < 1 and "answers" not in mark
        blind += bad
        print("%-62s attack %s, answers %s%s" % (name, seen, differ if differ < 999 else "stopped", "   <<<" if bad else ""), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
