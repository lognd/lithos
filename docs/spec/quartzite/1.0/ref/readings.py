#!/usr/bin/env python3
"""Reference for the readings of a converter, page 9a of quartzite 1.0: what a count says, when it says nothing, which measurement a `read()` gives, and
how long a task that a trigger starts may take. Python 3, standard library only, exact fractions.

usage: python3 -I readings.py <file>             prints every question of the file with its answer
       python3 -I readings.py --check <file>     compares every answer with the one that stands behind the question (`= ..`)

A question is two lines, the second one asks; a blank line ends it, `#` starts a comment. A range is `lo..hi`.

  chain bits 12 off 7.25 vref 3.234..3.366 scale 1.98..2.02 zero 0 offset 0.0126 share 0..0.95 [beyond above]
    `off`: by how many counts the count itself can be wrong, the error of the converter and of the sample; `offset`: what this and all else adds at the
    source, in its unit; `share`: between which shares of the reference the pin follows what is measured; `beyond below`, `above` or `both`: there what
    is measured can go on while the pin stays
  count 1234                     = 1.948486 to 2.06416, nominal 2.006323          or none
  wiper bits 12 off 7            the share itself, of a potentiometer on the reference
  ntc low bits 12 off 7 r 9900..10100 rows 0/31100..34300 25/9900..10100 50/3500..3700          a thermistor to ground (`high`: to the reference)
  count 2048                     = 0 to 50, nominal 25
    `leak 1 vref 3.234..3.366` in front of `rows`: the leakage of the pin in microampere, either way, and the reference in volts

  trigger clock 170MHz off 1% period 8500 channels 2 convert 148        in clocks; one event in each period, one channel behind the other
  deadline                       = 47.7985us                            the time of the task when nothing is written
  deadline 40us                  = fits | refused: 47.7985us
  read 8400                      = 1 0                                  the event of each result when it is read so many clocks behind the last one

  continuous turn 10 sleep 32 50                         a result every 10 clocks; from 32 to 50 the converter stands, then it begins anew
  read 4 12 13 36                = 1@10 2@20 3@30 timeout@46             which result each call gives, and when; a call at 36 would be one in the sleep

  release reads count 3 deadline 40 period 50            a task that reads a group of a trigger, or `duties`: that stores duties, or `plain`: neither.
  lasts 30 45 30                 = ok panic@40           `count`: so many errors in a row are a panic; without it each late release is one.
                                                         For `plain` it is `ok error ok`; the moment counts from the start of the release
"""
import sys
from fractions import Fraction as F
from math import ceil, floor

HALF = F(1, 2)


def span(t):
    a, _, b = t.partition("..")
    return F(a), F(b or a)


def show(lo, hi):
    """Six digits behind the point, the ends rounded to the outside, the nominal value to nearest."""
    six = lambda n: ("%.6f" % (n / 10**6)).rstrip("0").rstrip(".") if n else "0"
    return "%s to %s, nominal %s" % (six(floor(lo * 10**6)), six(ceil(hi * 10**6)), six(floor((lo + hi) / 2 * 10**6 + HALF)))


def shares(count, bits, off=0):
    """Some sheets put the step to count n in front of n by half a count, others at n. A count stands for all that either of them means."""
    return F(count - HALF - off) / 2 ** bits, F(count + 1 + off) / 2 ** bits


def times(x, factor):
    return (x * factor[0], x * factor[1])[x < 0], (x * factor[1], x * factor[0])[x < 0]


def chain(has, count):
    bits, off, (first, last), beyond = int(has["bits"]), F(has["off"]), span(has["share"]), has.get("beyond", "")
    low, high = shares(count, bits, off)
    if beyond in ("below", "both") and low <= first or beyond in ("above", "both") and high >= last:
        return "none"                                                        # what is measured may lie beyond what the pin can show
    vref, scale, zero, offset = span(has["vref"]), span(has["scale"]), F(has["zero"]), F(has["offset"])
    factor = vref[0] * scale[0], vref[1] * scale[1]
    low, high = shares(count, bits)
    lo, hi = times(low - zero, factor)[0] - offset, times(high - zero, factor)[1] + offset
    if beyond not in ("below", "both"):
        lo = max(lo, times(first - zero, factor)[0])                         # it cannot lie there
    if beyond not in ("above", "both"):
        hi = min(hi, times(last - zero, factor)[1])
    return show(lo, hi) if lo <= hi else "none"


def wiper(has, count):
    low, high = shares(count, int(has["bits"]), F(has["off"]))
    return show(max(low, F(0)), min(high, F(1)))


def ntc(side, has, rows, count):
    """All that is used of the curve is that it falls."""
    low, high = shares(count, int(has["bits"]), F(has["off"]))
    r, at = span(has["r"]), lambda x, y: x / (x + y)
    push = F(has.get("leak", 0)) / 10**6 / span(has.get("vref", "1"))[0]     # it goes through both resistors side by side
    warmer, colder = [], []
    for row in rows:
        t, x = row.split("/")
        x = span(x)
        cold, warm = (x[0], r[1]), (x[1], r[0])
        a, b = (at(*cold), at(*warm)) if side == "low" else (at(*warm[::-1]), at(*cold[::-1]))
        a, b = a - push * (cold if side == "low" else warm)[0] * at(*(cold if side == "low" else warm)[::-1]), b + push * (warm if side == "low" else cold)[0] * at(*(warm if side == "low" else cold)[::-1])
        if a > high:
            (warmer if side == "low" else colder).append(F(t))
        if b < low:
            (colder if side == "low" else warmer).append(F(t))
    return show(max(warmer), min(colder)) if warmer and colder else "none"


def trigger(has, ask):
    mega = F(has["clock"][:-3]) * 10**6
    off, period, channels, convert = F(has["off"].rstrip("%")) / 100, int(has["period"]), int(has["channels"]), int(has["convert"])
    sequence = channels * convert
    room = F(period - sequence) / mega / (1 + off) * 10**6                   # the event and the converter have one clock: the fast end is the worse one
    if period <= sequence:
        return "refused: the results need %d clocks and the events come every %d" % (sequence, period)
    if ask[0] == "read":
        t = sequence + int(ask[1])
        return " ".join(str(max(0, (t - (c + 1) * convert) // period)) for c in range(channels))
    if len(ask) == 1:
        return "%.6gus" % float(room)
    return "fits" if F(ask[1][:-2]) <= room else "refused: %.6gus" % float(room)


def continuous(has, sleep, calls):
    """Each call takes the newest result that no call has taken; if there is none it waits for the next one, for one turn at most."""
    turn, free, taken, out = int(has["turn"]), 0, 0, []
    ends = [k * turn for k in range(1, 400)]                                 # the moment of each result
    if sleep:
        ends = [t for t in ends if t <= sleep[0]] + [sleep[1] + t for t in ends]
    begun = len([t for t in ends if sleep and t <= sleep[0]])
    for t in calls:
        t = max(t, free)
        here = len([e for e in ends if e <= t])
        if sleep and t >= sleep[1]:
            taken = max(taken, begun)                                        # what is older than the sleep is thrown away
        if here > taken:
            taken, free = here, t
        elif ends[taken] <= t + turn:
            taken, free = taken + 1, ends[taken]
        else:
            free = t + turn
            out.append("timeout@%d" % free)
            continue
        out.append("%d@%d" % (taken, free))
    return " ".join(out)


def release(kind, has, lasts):
    """Each deadline that passes is an error. What a group gives and where a duty lands is wrong behind the next event, so there late is a panic."""
    limit, period, row, out = int(has["deadline"]), int(has["period"]), 0, []
    left = int(has["count"]) if "count" in has and kind == "plain" else 1
    for n in lasts:
        passed = 1 + (n - limit - 1) // period if n > limit else 0
        if row + passed >= left:
            return " ".join(out + ["panic@%d" % (limit + (left - row - 1) * period)])
        row = row + passed if passed else 0
        out.append("error" if passed == 1 else "%d errors" % passed if passed else "ok")
    return " ".join(out)


def answer(lines):
    kind, *words = lines[0].split()
    what, *ask = lines[1].split()
    if kind == "ntc":
        k = words.index("rows")
        return ntc(words[0], dict(zip(words[1:k:2], words[2:k:2])), words[k + 1:], int(ask[0]))
    if kind == "continuous":
        return continuous({"turn": words[1]}, [int(w) for w in words[3:]], [int(w) for w in ask])
    if kind == "release":
        return release(words[0], dict(zip(words[1::2], words[2::2])), [int(w) for w in ask])
    has = dict(zip(words[::2], words[1::2]))
    return {"chain": chain, "wiper": wiper}[kind](has, int(ask[0])) if kind != "trigger" else trigger(has, [what] + ask)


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
