#!/usr/bin/env python3
"""Runs wrong versions of rates.py: rates_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I rates_wrong.py <questions>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
FIRST = "first = max(least, ceil(clock * (1 + off[1]) / high / d))"
LAST = "last = min(most, floor(clock * (1 - off[0]) / low / d))"
KEY = "key = abs(clock / (d * n) - mid), d, -n\n"
NEAREST = "for n in {min(max(floor(exact), first), last), min(max(ceil(exact), first), last)}:"
FIT = "return [c for c in lengths if c >= least * clock * (1 + off[1]) and (most is None or c <= most * clock * (1 - off[0]))]"
ALLOWED = "allowed = min(F(min(before - 2, p2), 2 * (13 * n - p2)), F(j, 20 * n))"
OWN = "own = max(abs(clock * f / (d * n) / want - 1) for f in (1 - off[0], 1 + off[1]))"
MOST = "key = own - allowed, d, -p2"
GOOD = "return plain(min(good, key=near)) if good"
WRONG = [
    ("the clock counts as exact", FIRST, FIRST.replace(" * (1 + off[1])", ""), LAST, LAST.replace(" * (1 - off[0])", "")),
    ("the clock counts at its fast end only", LAST, LAST.replace("1 - off[0]", "1 + off[1]")),
    ("the ends of the clock are changed over", FIRST, FIRST.replace("1 + off[1]", "1 - off[0]"), LAST, LAST.replace("1 - off[0]", "1 + off[1]")),
    ("the nearest period in place of the nearest rate", KEY, "key = abs(d * n - clock / mid), d, -n\n"),
    ("of equal rates the largest divider", KEY, KEY.replace(", d,", ", -d,"), "            break  ", "            pass   ", "return best and (best[1], -best[2])", "return best and (-best[1], -best[2])"),
    ("the first divider that fits", "if best and (duties or best[0] == 0):", "if best:"),
    ("duties too take the nearest rate", "for d in dividers if duties else ():", "for d in ():", "(duties or best[0] == 0)", "(best[0] == 0)"),
    ("duties take the largest divider that fits", "for d in dividers if duties else ():", "for d in dividers[::-1] if duties else ():"),
    ("duties stop the counter at its end beside the rate", "for d in dividers if duties else ():", "for d in ():"),
    ("duties look only for a count that fits, not whether it is right enough", " and clock * (1 + off[1]) / (d * n) <= high and clock * (1 - off[0]) / (d * n) >= low:", ":"),
    ("a count nearest to the rate may be below the least one", "if least <= n <= most and clock", "if n <= most and clock"),
    ("an interval does not hold its upper end", "ceil(clock * (1 + off[1]) / high / d)", "floor(clock * (1 + off[1]) / high / d) + 1", "/ (d * n) <= high", "/ (d * n) < high"),
    ("an interval does not hold its lower end", "floor(clock * (1 - off[0]) / low / d)", "ceil(clock * (1 - off[0]) / low / d) - 1", "/ (d * n) >= low", "/ (d * n) > low"),
    ("a least time that is met exactly is too short", "c >= least * clock", "c > least * clock"),
    ("a band of the clock is taken as even", "(off[0], off[-1])", "(off[0], off[0])"),
    ("the counter goes one too far", LAST, LAST.replace("min(most,", "min(most + 1,")),
    ("the counter ends one too early", LAST, LAST.replace("min(most,", "min(most - 1,")),
    ("the nearest count, and only then a look whether it fits", NEAREST, "for n in {n for n in (floor(exact), ceil(exact)) if first <= n <= last}:"),
    ("of two rates that are equally near the higher one", KEY, KEY.replace("-n", "n"), "return best and (best[1], -best[2])", "return best and (best[1], best[2])"),
    ("an interval counts from its lower end", "return a, (a + b) / 2, b", "return a, a, b"),
    ("a rate without an interval may be off by 1 percent", "x, off = value(words[0]), value(words[2]) if len(words) > 1 else FREE", "x, off = value(words[0]), value(words[2]) if len(words) > 1 else F(1, 100)"),
    ("a least time counts at the slow end of the clock", FIT, FIT.replace("1 + off[1]", "1 - off[0]")),
    ("a least time counts at the exact clock", FIT, FIT.replace(" * (1 + off[1])", "")),
    ("a least time takes the nearest length", 'return plain(good[0]) if good', 'return plain(min(good, key=lambda c: -c)) if good'),
    ("a dead time counts at the exact clock", FIT, FIT.replace(" * (1 + off[1])", "").replace(" * (1 - off[0])", "")),
    ("the shortest dead time that fits", GOOD, "return plain(good[0]) if good"),
    ("of two lengths that are equally near the shorter one", "near = lambda c: (abs(c / clock - mid), -c)", "near = lambda c: (abs(c / clock - mid), c)"),
    ("the bits behind the sample are added in the allowed error", ALLOWED, ALLOWED.replace("13 * n - p2", "13 * n + p2")),
    ("the jump plays no part", ALLOWED, ALLOWED.replace(", F(j, 20 * n))", ", 1)")),
    ("ten bits between two edges are eleven", ALLOWED, ALLOWED.replace("20 * n", "22 * n")),
    ("the first of the two bounds plays no part", ALLOWED, "allowed = F(j, 20 * n)"),
    ("the jump is not held at the segment", "j = min(p2, jump)", "j = jump"),
    ("the sample is counted without the start", "sample[0] <= F(before, n) <= sample[1]", "sample[0] <= F(before - 1, n) <= sample[1]"),
    ("the tolerance of the clock is left out", OWN, OWN.replace(" * f ", " ")),
    ("the least error of its own in place of the most room", MOST, "key = own, d, -p2"),
    ("the most room, and of equal ones the largest divider", MOST, "key = own - allowed, -d, -p2"),
    ("of equal ones the fewest quanta behind the sample", MOST, "key = own - allowed, d, p2"),
]


def main(args):
    source, missed = open(os.path.join(HERE, "rates.py")).read(), 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "rates.txt"))
    for name, *pairs in WRONG:
        text = source
        for old, new in zip(pairs[::2], pairs[1::2]):
            assert text.count(old) == 1, (name, old, text.count(old))
            text = text.replace(old, new)
        wrong = types.ModuleType("wrong")
        exec(text, wrong.__dict__)
        seen = 0
        for lines, want in vectors:
            try:
                seen += [wrong.answer(lines)] != want
            except Exception:
                seen += 1
        with tempfile.NamedTemporaryFile("w", suffix=".py") as f:
            f.write(text)
            f.flush()
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "rates_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-68s %4d vectors, %6s of %s questions" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0]), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
