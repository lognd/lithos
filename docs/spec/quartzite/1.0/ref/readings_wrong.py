#!/usr/bin/env python3
"""Runs wrong versions of readings.py: readings_attack.py has to find each of them, and at least five vectors have to see it.
usage: python3 -I readings_wrong.py <questions>"""
import os
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("only a count at an end of the converter says nothing", 'low <= first or', 'low <= 0 or', 'high >= last:', 'high >= 1:'),
    ("the error of the count plays no part at the end of the range", "low, high = shares(count, bits, off)\n    if", "low, high = shares(count, bits)\n    if"),
    ("a count that meets the end of the range is a value", "low <= first or", "low < first or", "high >= last:", "high > last:"),
    ("the lower end is not looked at", 'beyond in ("below", "both") and low <= first or ', ""),
    ("both ends are looked at where one is marked", 'beyond in ("below", "both") and', "beyond and", 'beyond in ("above", "both") and', "beyond and"),
    ("a count stands for half a step on either side", "F(count + 1 + off)", "F(count + HALF + off)"),
    ("a count stands for the step behind it", "F(count - HALF - off)", "F(count - off)"),
    ("there is one count less in the range", "/ 2 ** bits, F(count + 1", "/ (2 ** bits - 1), F(count + 1"),
    ("below zero the factors are not changed over", "(x * factor[0], x * factor[1])[x < 0], (x * factor[1], x * factor[0])[x < 0]", "x * factor[0], x * factor[1]"),
    ("the offset only widens one end", "[0] - offset, ", "[0], "),
    ("a reading goes below what can be", "        lo = max(lo, times(first - zero, factor)[0])", "        lo = lo", ),
    ("a reading goes above what can be", "        hi = min(hi, times(last - zero, factor)[1])", "        hi = hi"),
    ("a count that the net cannot give is a value", 'return show(lo, hi) if lo <= hi else "none"', "return show(min(lo, hi), max(lo, hi))"),
    ("the ends are rounded to nearest", "six(floor(lo * 10**6)), six(ceil(hi * 10**6))", "six(round(lo * 10**6)), six(round(hi * 10**6))"),
    ("the nominal value is the lower end", "(lo + hi) / 2 * 10**6", "lo * 10**6"),
    ("a share can lie above 1", "min(high, F(1))", "high"),
    ("a share does not know the error of the converter", 'shares(count, int(has["bits"]), F(has["off"]))\n    return show(max', 'shares(count, int(has["bits"]))\n    return show(max'),
    ("the table does not know the error of the converter", 'shares(count, int(has["bits"]), F(has["off"]))\n    r, at', 'shares(count, int(has["bits"]))\n    r, at'),
    ("the table takes the far rows", "show(max(warmer), min(colder))", "show(min(warmer), max(colder))"),
    ("beside the table the last row counts", 'if warmer and colder else "none"', 'if warmer and colder else show(*[(warmer or colder)[0]] * 2)'),
    ("the other resistor is exact", "r, at = span(has[\"r\"])", "r, at = [sum(span(has[\"r\"])) / 2] * 2"),
    ("a thermistor to the reference is read like one to ground", 'if side == "low" else (at(*warm[::-1]), at(*cold[::-1]))', 'if True else None'),
    ("without a deadline the whole period is there", "room = F(period - sequence)", "room = F(period)"),
    ("the time counts at the exact clock", " / mega / (1 + off) ", " / mega "),
    ("the time counts at the slow end of the clock", " / mega / (1 + off) ", " / mega / (1 - off) "),
    ("the first result of the next event comes one conversion early", "(t - (c + 1) * convert)", "(t - c * convert)"),
    ("a converter that runs gives a result twice", "        if here > taken:", "        if here:"),
    ("a converter that runs gives the oldest result", "            taken, free = here, t", "            taken, free = taken + 1, t"),
    ("a call waits for two turns", "elif ends[taken] <= t + turn:", "elif ends[taken] <= t + 2 * turn:"),
    ("a task that reads a group goes on when it is late and counts", 'if "count" in has and kind == "plain"', 'if "count" in has and kind != "duties"'),
    ("a task that stores duties goes on when it is late and counts", 'if "count" in has and kind == "plain"', 'if "count" in has and kind != "reads"'),
    ("a release that ends at its deadline is late", "1 + (n - limit - 1) // period if n > limit", "1 + (n - limit) // period if n >= limit"),
    ("a good release does not begin the count again", "row = row + passed if passed else 0", "row = row + passed"),
    ("a result from before the sleep counts as new", "            taken = max(taken, begun)", "            pass"),
    ("the leakage of the pin plays no part at a thermistor", "/ 10**6 / span(has.get(\"vref\", \"1\"))[0]", "* 0"),
    ("the leakage of the pin goes through one resistor alone", "a, b = a - push", "push = push * (1 + r[1] / 10**4)\n        a, b = a - push"),
]


def main(args):
    source, missed = open(os.path.join(HERE, "readings.py")).read(), 0
    right = types.ModuleType("right")
    exec(source, right.__dict__)
    vectors = right.read(os.path.join(HERE, "readings.txt"))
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
            found = subprocess.run([sys.executable, "-I", os.path.join(HERE, "readings_attack.py"), "5", args[0], f.name], capture_output=True, text=True)
        missed += seen < 5 or found.returncode == 0
        print("%-64s %4d vectors, %6s of %s questions" % (name, seen, found.stdout.strip().rsplit(" ", 2)[-2] if found.stdout else "stumbles", args[0]), flush=True)
    print("%d wrong versions, %d missed" % (len(WRONG), missed))
    return missed > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["4000"]))
