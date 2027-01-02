#!/usr/bin/env python3
"""Wrong versions of stored_modes.py, one plausible mistake each: the attack has to see every one, and at least five answers of stored_modes.txt have to change.
A version marked `answers` changes only what is refused.
usage: python3 -I stored_modes_wrong.py [first] [last]"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("one store fewer is enough", "    return int(n)\n", "    return int(n) - 1\n"),
    ("a new value counts from the second store on", "        c = c + 1 if v != s else 0\n", "        c = c + 1 if v != s and out else 0\n"),
    ("the old value in between does not start the row again", "        c = c + 1 if v != s else 0\n", "        c = c + 1 if v != s else c\n"),
    ("one store more is needed", "        if c == n: s, c = v, 0\n", "        if c > n: s, c = v, 0\n"),
    ("the row is not started again after a change", "        if c == n: s, c = v, 0\n", "        if c >= n: s = v\n"),
    ("the first value is always false", "    s, c, out = first, 0, []\n", "    s, c, out = False, 0, []\n"),
    ("an edge looks at the number itself", "    holds = (lambda k: bounds.end(x, True).at(k) * x.unit < t) if side == \"hi\" else (lambda k: bounds.end(x, False).at(k) * x.unit > t)\n", "    holds = (lambda k: k * x.unit < t) if side == \"hi\" else (lambda k: k * x.unit > t)\n"),
    ("an edge looks at the end that is near", "bounds.end(x, True).at(k) * x.unit < t) if side == \"hi\" else (lambda k: bounds.end(x, False)", "bounds.end(x, False).at(k) * x.unit < t) if side == \"hi\" else (lambda k: bounds.end(x, True)"),
    ("the edge itself counts", "at(k) * x.unit < t) if side", "at(k) * x.unit <= t) if side"),
    ("the certain point lies one bound from the edge", "    k += 1 if side == \"hi\" else -1\n", ""),
    ("the certain point lies at the edge", "    return v - bounds.bound(x.band, v) if side == \"hi\" else v + bounds.bound(x.band, v)\n", "    return v\n"),
    ("the certain point lies on the other side", "    return v - bounds.bound(x.band, v) if side == \"hi\" else v + bounds.bound(x.band, v)\n", "    return v + bounds.bound(x.band, v) if side == \"hi\" else v - bounds.bound(x.band, v)\n"),
    ("the certain point is rounded to the side that harms", "lines.show(Q(ceil(p * 10 ** 4) if up else floor(p * 10 ** 4), 10 ** 4))", "lines.show(Q(floor(p * 10 ** 4) if up else ceil(p * 10 ** 4), 10 ** 4))"),
    ("between the edges the value falls back", "False if (v >= off if low else v <= off) else s", "False"),
    ("a number at the edge `off` keeps the value", "(v >= off if low else v <= off)", "(v > off if low else v < off)"),
    ("crossed edges are taken", "(c1.lo * c1.unit < c2.lo * c2.unit) != (s1 == \"hi\") or c1.lo * c1.unit == c2.lo * c2.unit: raise", "False: raise"),
    ("an edge that no number reaches is taken", "    if None in k: raise No(", "    if None in k: return [0 if z is None else z for z in k], [None, None]\n    if False: raise No("),
    ("a missing `trip_within` is taken", "        if within is None: raise", "        if within is None: return k, sure\n        if False: raise", "answers"),
    ("`trip_within` is never asked", "abs(p - c.lo * c.unit) > within: raise", "False: raise", "answers"),
    ("any part of a period is taken", "    if n.denominator != 1 or n < 2: raise No(\"Q27206\", \"%s is %s stores\" % (lines.show(d), n))\n", "", "answers"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    source = open(os.path.join(HERE, "stored_modes.py")).read()
    for k, (name, old, new, *mark) in enumerate(WRONG):
        if not first <= k <= last: continue
        assert source.count(old) == 1, (name, source.count(old))
        work = os.path.join(HERE, "wrong_stored_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in ("lines.py", "number_law.py", "floats.py", "quantities.py", "bounds.py"): shutil.copy(os.path.join(HERE, f), work)
        path = os.path.join(work, "stored_modes.py")
        open(path, "w").write(source.replace(old, new))
        got = subprocess.run([sys.executable, "-I", path, "--check", os.path.join(HERE, "stored_modes.txt")], capture_output=True, text=True)
        differ, seen = int((re.search(r"(\d+) differ", got.stdout) or [0, 999])[1]), 0
        for mode, n in (("contacts", "1500"), ("edges", "150")):
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "stored_modes_attack.py"), mode, str(300 + k), n, path], capture_output=True, text=True)
            seen += int((re.search(r"wrong (\d+)", got.stdout) or [0, 1 if got.stderr else 0])[1])
        bad = differ < 5 or seen < 1 and "answers" not in mark
        blind += bad
        print("%-62s attack %s, answers %s%s" % (name, seen, differ, "   <<<" if bad else ""), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
