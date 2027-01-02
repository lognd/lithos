#!/usr/bin/env python3
"""Reference for 9.3 of quartzite 1.0 and all claims that rest on it (pages 9, 9a, 9b): which setting a claim takes for a rate, a time or the bits of a CAN bus, and when none is good.
Python 3, standard library only, exact fractions.

usage: python3 -I rates.py <file>             prints every question of the file with its answer
       python3 -I rates.py --check <file>     compares every answer with the one that stands behind the question (`= ..`)

A question is a few lines; a blank line ends it, `#` starts a comment. The first lines say what the block has:
  clock 170MHz +/- 1%                    the clock of the block; alone it is exact
  clock 16MHz -1.9% +1.6% | clock 29.5kHz..34kHz        other bands; where only the ends are given the middle counts as its value
  divide 1..65536 | divide 1 8 64        the dividers in front of the counter; `1/4` is one that multiplies
  count 2..65536                         how far the counter can count: a period is divider times count, in clocks
  clocks 0..127 128..254/2 6.5           the lengths in clocks that the block can make; `/2`: in steps of two
  can divide 1..512 seg1 2..256 seg2 2..128 jump 128
The last line asks:
  rate 20kHz | rate 20kHz +/- 1.5% | rate 19kHz..21kHz        without an interval 2 percent on either side
  pwm 20kHz                              the same for duties: there the steps go before the nearest rate, but not
                                         so far that the counter is at its end beside the rate
  time 95ns..105ns                       a dead time
  at least 0.5us                         a sample time, or the pause between two edges
  bitrate 500kHz sample 75%..87.5%
The answer is the setting with what comes out of it at both ends of the clock, or `refused:` and why.
"""
import re
import sys
from fractions import Fraction as F
from math import ceil, floor

UNIT = {"Hz": 1, "kHz": 10**3, "MHz": 10**6, "s": 1, "ms": F(1, 10**3), "us": F(1, 10**6), "ns": F(1, 10**9), "%": F(1, 100)}
FREE = F(2, 100)                                                             # what a rate without an interval may be off


def value(t):
    n, unit = re.fullmatch(r"([0-9.]+(?:/[0-9]+)?)([A-Za-z%]*)", t).groups()
    top, _, bottom = n.partition("/")
    return F(top) / int(bottom or 1) * (UNIT[unit] if unit else 1)


def show(x, unit):
    """A rate or a time with six digits, and a share with two behind the point."""
    if unit == "%":
        return "%.2f%%" % float(x * 100)
    names = {"Hz": [("MHz", 10**6), ("kHz", 10**3), ("Hz", 1)], "s": [("s", 1), ("ms", F(1, 10**3)), ("us", F(1, 10**6)), ("ns", F(1, 10**9))]}[unit]
    name, size = next(((n, s) for n, s in names if x >= s), names[-1])
    return "%.6g%s" % (float(x / size), name)


def around(words):
    """`20kHz +/- 1.5%`, `19kHz..21kHz` or `20kHz`: (least, middle, greatest)."""
    if ".." in words[0]:
        a, b = map(value, words[0].split(".."))
        return a, (a + b) / 2, b
    x, off = value(words[0]), value(words[2]) if len(words) > 1 else FREE
    return x * (1 - off), x, x * (1 + off)


def band(words):
    """The clock: (its value, (by what share it can be below, above))."""
    if ".." in words[0]:
        low, mid, high = around(words)
        return mid, (1 - low / mid, high / mid - 1)
    off = [value(w.lstrip("+-")) for w in words[1:] if w != "+/-"] or [F(0)]
    return value(words[0]), (off[0], off[-1])


# ---- the three rules --------------------------------------------------------------------------------------------------------------------------------

def rate(clock, off, dividers, least, most, want, duties=False):
    """Of all settings whose rate stays in the interval with the clock at either end, the one with the rate nearest to the middle; of equal ones the
    smallest divider, because the counter then has the most steps; then the longer period. For duties it is the first
    divider whose nearest count of all is such a setting; only if there is none, the first that has a setting at all."""
    low, mid, high = want
    for d in dividers if duties else ():
        n = min(max(1, floor(clock / mid / d)), max(1, ceil(clock / mid / d)), key=lambda n: (abs(clock / (d * n) - mid), -n))
        if least <= n <= most and clock * (1 + off[1]) / (d * n) <= high and clock * (1 - off[0]) / (d * n) >= low:
            return d, n
    best = None
    for d in dividers:
        first = max(least, ceil(clock * (1 + off[1]) / high / d))               # the shortest period that is slow enough at the fast end
        last = min(most, floor(clock * (1 - off[0]) / low / d))                 # the longest that is fast enough at the slow end
        exact = clock / mid / d
        for n in {min(max(floor(exact), first), last), min(max(ceil(exact), first), last)}:
            if first <= last:
                key = abs(clock / (d * n) - mid), d, -n
                if best is None or key < best:
                    best = key
        if best and (duties or best[0] == 0):
            break                                                            # every divider behind this one is larger
    return best and (best[1], -best[2])


def times(lengths, clock, off, least, most):
    """All lengths that last long enough at the fast end of the clock and not too long at the slow end."""
    return [c for c in lengths if c >= least * clock * (1 + off[1]) and (most is None or c <= most * clock * (1 - off[0]))]


def can(clock, off, dividers, seg1, seg2, jump, want, sample):
    """Of all settings within 2 percent of the rate the one that leaves the most room between the error that it allows and its own; of equal ones the
    smallest divider, then the most quanta behind the sample. Allowed is, for every node on the bus, the smaller of min(p1, p2) / (2 (13 n - p2)) and
    j / (20 n), with n quanta in a bit, p2 of them behind the sample, p1 in front of it without the start and one for the way over the bus, and a jump
    of j (ISO 11898-1)."""
    best = None
    for d in dividers:
        for n in range(ceil(clock / want / d / (1 + FREE)), floor(clock / want / d / (1 - FREE)) + 1):
            for p2 in range(seg2[0], min(seg2[1], n - 1 - seg1[0]) + 1):
                before = n - p2                                              # the start and segment 1
                if before - 1 > seg1[1] or not sample[0] <= F(before, n) <= sample[1]:
                    continue
                j = min(p2, jump)
                allowed = min(F(min(before - 2, p2), 2 * (13 * n - p2)), F(j, 20 * n))
                own = max(abs(clock * f / (d * n) / want - 1) for f in (1 - off[0], 1 + off[1]))
                key = own - allowed, d, -p2
                if best is None or key < best[0]:
                    best = key, (d, n, before, j, allowed, own)
    return best and best[1]


# ---- questions ----------------------------------------------------------------------------------------------------------------------------------------

def numbers(words):
    """`1..65536`, `128..254/2`, `1/4`, `6.5`: all numbers of a list, the smallest first."""
    out = []
    for w in words:
        if ".." in w:
            a, b, step = re.fullmatch(r"([0-9]+)\.\.([0-9]+)(?:/([0-9]+))?", w).groups()
            out += range(int(a), int(b) + 1, int(step or 1))
        else:
            out.append(value(w))
    return sorted(set(out))


def answer(lines):
    has = {}
    for line in lines[:-1]:
        word, *rest = line.split()
        has[word] = rest
    word, *ask = lines[-1].split()
    clock, off = band(has["clock"])
    ends = lambda period: "%s to %s" % (show(clock * (1 - off[0]) / period, "Hz"), show(clock * (1 + off[1]) / period, "Hz")) if any(off) else show(clock / period, "Hz")
    if word in ("rate", "pwm"):
        want, dividers = around(ask), numbers(has["divide"])
        least, most = map(int, has["count"][0].split(".."))
        found = rate(clock, off, dividers, least, most, want, word == "pwm")
        if found:
            d, n = found
            return "divide %s, count %d: %s" % (d, n, ends(d * n))
        if want[0] * (1 + off[1]) > want[2] * (1 - off[0]):                        # even a period of any length would not do
            return "refused: the clock alone is off by up to %s" % show(max(off), "%")
        near = min((abs(clock / (d * n) - want[1]), d, -n) for d in dividers
                   for n in {min(max(f(clock / want[1] / d), least), most) for f in (floor, ceil)})
        return "refused: the nearest is divide %s, count %d: %s" % (near[1], -near[2], ends(near[1] * -near[2]))
    if word in ("time", "at"):
        lengths = numbers(has["clocks"])
        lasts = lambda c: "%s to %s" % (show(c / clock / (1 + off[1]), "s"), show(c / clock / (1 - off[0]), "s")) if any(off) else show(c / clock, "s")
        plain = lambda c: "%s clocks: %s" % (c if c == int(c) else float(c), lasts(c))
        if word == "at":
            good = times(lengths, clock, off, value(ask[1]), None)
            return plain(good[0]) if good else "refused: the longest is " + plain(lengths[-1])
        low, mid, high = around(ask)
        near = lambda c: (abs(c / clock - mid), -c)                          # of two that are equally near the longer one
        good = times(lengths, clock, off, low, high)
        return plain(min(good, key=near)) if good else "refused: the nearest is " + plain(min(lengths, key=near))
    c = has["can"]
    pair = lambda name: tuple(map(int, c[c.index(name) + 1].split("..")))
    sample = tuple(map(value, ask[2].split("..")))
    found = can(clock, off, numbers([c[1]]), pair("seg1"), pair("seg2"), int(c[c.index("jump") + 1]), value(ask[0]), sample)
    if not found:
        return "refused: no setting has this rate and its sample there"
    d, n, before, j, allowed, own = found
    text = "divide %s, %d quanta, %d before the sample, jump %d: allows %s, is off by %s" % (d, n, before, j, show(allowed, "%"), show(own, "%"))
    return ("" if own <= allowed else "refused: the best is ") + text


def read(path):
    """The questions of a file: (their lines, their answer)."""
    out, cur = [], ([], [])
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            cur[line.startswith("= ")].append(line[2:] if line.startswith("= ") else line)
        elif cur[0]:
            out.append(cur)
            cur = ([], [])
    return out


def main(args):
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    questions, bad = read(args[-1]), 0
    for lines, want in questions:
        got = answer(lines)
        if args[0] != "--check":
            print("\n".join(lines + ["= " + got]) + "\n")
        elif [got] != want:
            bad += 1
            print("\n".join(lines) + "\n  expected: %s\n  computed: %s" % ("; ".join(want), got))
    if args[0] == "--check":
        print("%d questions, %d differ" % (len(questions), bad))
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
