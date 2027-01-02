#!/usr/bin/env python3
"""Reference for page 06 of cuprite 1.0: how much time, range and margin the parts of a board need. Python 3, exact fractions.

usage: python3 -I times.py <file>            answers each line
       python3 -I times.py --check <file>    compares with what stands behind `=>`, prints the lines that differ

A line is a question; `#` starts a comment. A number has its unit (12 5pF 1kohm 0.5us 20kHz 62nC 27uH 9V/us 88%), a RANGE is lo..=hi or one number.
  converter bits: csh: rain: rsrc: c:RANGE sample: every:     the greatest c_sh, r_ain and r_src, all capacitance at the pin (trace and capacitor), the
                                                              least sample time, the least time between two samples of this channel
      => fits <e> | weak <needed sample time>                 e: by how many counts the sample can be wrong
  bus v:RANGE r:RANGE c:RANGE [leak:]                         an open-drain line: its supply, all pulls together, all capacitance, all leakage
      => <longest time from 30 to 70 percent> | never
  chain bits: vref: step: r: gain: slew: t1: [margin:]        an amplifier behind a shunt: step, the largest one at its output; t1, its settling
      => valid <time after an edge> range <current>           time to one percent; margin, what is added to a typical time
  bridge qg: ioff: skew: [margin:]                            => <least dead time> fall <gate_fall> | missing <key> ..
  window f: max: dead: valid: end:                            the greatest f, max and dead time; end: from the middle of the low time to the end of
      => fits | early <time that is there> | late <..>        the last sample
  ripple v: f: l:                                             the greatest supply, the least f and l => <how far a phase current goes from its mean>
  ntc side:low|high bits: off: r:RANGE count: rows:T/RANGE,T/RANGE ..    a thermistor on the side of ground or of the reference, r the other resistor,
      => <T> <T> | none                                       its table with rising T; between which two temperatures it is for this count
  divider top:RANGE bottom:RANGE leak: bits: vref: off:       what stands in front of a divider: share * v_ref * scale, plus or minus offset; off,
      => scale <s> <s> offset <V> rsrc <R>                    the counts of `converter`; rsrc, the greatest resistance that the converter sees
  amplifier r:RANGE gain:RANGE voff: bits: vref: off:         a current, (share - zero) * v_ref * scale, plus or minus offset
      => scale <A/V> <A/V> offset <A>
"""
import math
import re
import sys
from fractions import Fraction as F

SCALE = {"": F(1), "p": F(1, 10**12), "n": F(1, 10**9), "u": F(1, 10**6), "m": F(1, 1000), "k": F(1000), "M": F(10**6), "%": F(1, 100)}
UNIT = "V/us|Hz|ohm|degC|V|A|F|H|C|s|"
UP = 1 + F(1, 10**12)                                                # a logarithm is rounded up by this


def num(t):
    m = re.fullmatch(r"([-+]?[0-9.]+)([pnumkM%%]?)(%s)" % UNIT, t)
    return F(m[1]) * SCALE[m[2]] * (10**6 if m[3] == "V/us" else 1)


def span(t):
    lo, _, hi = t.partition("..=")
    return num(lo), num(hi or lo)


def ln(x):
    return F(math.log(x)) * UP


def show(x, unit=""):
    """five digits, rounded away from zero"""
    p = next((p for p in ("M", "k", "", "m", "u", "n", "p") if abs(x) >= SCALE[p]), "") if unit else ""
    y = abs(x) / SCALE[p]
    d = next((d for d in (10000, 1000, 100, 10) if y * d < 100000), 1)
    return ("-" if x < 0 else "") + ("%.4f" % (math.ceil(y * d) / d)).rstrip("0").rstrip(".") + p + unit


def converter(bits, csh, rain, rsrc, c, sample, every):
    """Without a large capacitor every charge comes through r_src within the sample time: the slowest time constant of the two capacitors is at most
    the sum r_src * (c + c_sh) + r_ain * c_sh. With one, a sample takes a little out of it, and the source brings that back before the next."""
    k = max(F(10), (bits + 2) * ln(2))
    slow = k * (rsrc[1] * (c[1] + csh[1]) + rain[1] * csh[1])
    if sample[0] >= slow:
        return "fits 0.25"
    if c[0] >= 2 ** (bits + 1) * csh[1] and every[0] >= 2 ** (bits + 1) * rsrc[1] * csh[1] and sample[0] >= k * rain[1] * csh[1]:
        return "fits 1.25"
    return "weak " + show(slow, "s")


def bus(v, r, c, leak=(F(0), F(0))):
    drop = r[1] * leak[1] / v[0]                                     # the share of the supply that the leakage takes at the pull
    return "never" if drop >= F(3, 10) else show(r[1] * c[1] * ln((F(7, 10) - drop) / (F(3, 10) - drop)), "s")


def chain(bits, vref, step, r, gain, slew, t1, margin=(F(0), F(0))):
    count = vref[0] / 2 ** bits
    settle = step[1] / slew[0] + t1[1] * ln(step[1] / count) / F(math.log(100)) * UP
    return "valid %s range %s" % (show(settle * (1 + margin[1]), "s"), show_down(step[0] / (r[1] * gain[1]), "A"))


def show_down(x, unit=""):
    """five digits, rounded towards zero"""
    p = next((p for p in ("M", "k", "", "m", "u", "n", "p") if x >= SCALE[p]), "") if unit else ""
    y = x / SCALE[p]
    d = next((d for d in (10000, 1000, 100, 10) if y * d < 100000), 1)
    return ("%.4f" % (math.floor(y * d) / d)).rstrip("0").rstrip(".") + p + unit


def bridge(qg=None, ioff=None, skew=None, margin=(F(20, 10**9),) * 2):
    lack = [k for k, x in (("qg", qg), ("ioff", ioff), ("skew", skew)) if x is None]
    if lack:
        return "missing " + " ".join(lack)
    fall = qg[1] / ioff[0] + skew[1]                                 # from the command to an empty gate, as the other channel would see it
    return "%s fall %s" % (show(fall + margin[1], "s"), show(fall, "s"))


def window(f, max, dead, valid, end):
    there = (1 - max[1]) / (2 * f[1]) - dead[1]                      # from the last edge to the middle, and from there to the next one
    if there < valid[1]:
        return "early " + (show_down(there, "s") if there > 0 else "0s")
    return "fits" if there >= end[1] else "late " + show_down(there, "s")


def ripple(v, f, l):
    return show(v[1] / (8 * f[0] * l[0]), "A")


def ntc(side, bits, off, r, count, rows):
    """The voltage of a row moves one way when the temperature rises. It is surely warmer than every row whose whole range lies on the cold side of
    the count, and surely colder than every one that lies on the warm side. Some sheets put the step to a count half a count in front of it."""
    table = [(num(t), span(x)) for t, x in (row.split("/") for row in rows.split(","))]
    at, a, b = lambda x, y: x / (x + y), (count[0] - F(1, 2) - off[1]) / 2 ** bits, (count[0] + 1 + off[1]) / 2 ** bits
    if side == "low":                                                # the share falls with the temperature
        ends = [(t, at(lo, r[1]), at(hi, r[0])) for t, (lo, hi) in table]
        warmer, colder = [t for t, lo, hi in ends if lo > b], [t for t, lo, hi in ends if hi < a]
    else:
        ends = [(t, at(r[0], hi), at(r[1], lo)) for t, (lo, hi) in table]
        warmer, colder = [t for t, lo, hi in ends if hi < a], [t for t, lo, hi in ends if lo > b]
    return "%s %s" % (show(max(warmer), "degC"), show(min(colder), "degC")) if warmer and colder else "none"


def divider(top, bottom, leak, bits, vref, off):
    scale = 1 + top[0] / bottom[1], 1 + top[1] / bottom[0]
    wrong = top[1] * leak[1] + off[1] * vref[1] / 2 ** bits * scale[1]      # a leaking pin takes its current through the upper resistor
    return "scale %s %s offset %s rsrc %s" % (show_down(scale[0]), show(scale[1]), show(wrong, "V"), show(1 / (1 / top[1] + 1 / bottom[1]), "ohm"))


def amplifier(r, gain, voff, bits, vref, off):
    scale = 1 / (r[1] * gain[1]), 1 / (r[0] * gain[0])
    wrong = voff[1] / r[0] + off[1] * vref[1] / 2 ** bits * scale[1]
    return "scale %s %s offset %s" % (show_down(scale[0]), show(scale[1]), show(wrong, "A"))


ASKS = {f.__name__: f for f in (converter, bus, chain, bridge, window, ripple, ntc, divider, amplifier)}


def answer(line):
    kind, *words = line.split()
    keys = {}
    for w in words:
        k, _, t = w.partition(":")
        keys[k] = True if not t else t if k in ("side", "rows") else span(t) if k != "bits" else int(t)
    return ASKS[kind](**keys)


def main():
    check = "--check" in sys.argv
    if len(sys.argv) != 2 + check:
        sys.exit(__doc__)
    lines = [x for x in (re.sub(r"\s*#.*", "", x) for x in open(sys.argv[-1]).read().splitlines()) if x.strip()]
    wrong = 0
    for line in lines:
        ask, _, want = (x.strip() for x in line.partition("=>"))
        got = answer(ask)
        wrong += got != want
        if not check or got != want:
            print(ask, "=>", got)
    if check:
        print("%d lines, %d differ" % (len(lines), wrong))
    sys.exit(bool(check and wrong))


if __name__ == "__main__":
    main()
