#!/usr/bin/env python3
"""Wrong versions of library.py, each with one mistake that a person could make: the second program has to find each of them, and at
least five lines of library.txt have to show it. Python 3, standard library only; gcc.

usage: python3 -I library_wrong.py [<name>...]
"""
import fractions                                       # before the path is set: numbers.py of chapter 3 hides a module that it needs
import os
import random
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import library_attack as attack

SOURCE = open(os.path.join(HERE, "library.py"), encoding="ascii").read()
PID, POOL = ("pid", "pid_within"), {}
WRONG = [  # the functions that it hits, the mistake, the text, the text in its place
    (PID, "the integral goes on while the output is clamped", "st.i = i if held else clamp(i + g, lo, hi)", "st.i = clamp(i + g, lo, hi)"),
    (PID, "the integral stands still in both directions", "held = v > hi and g > 0 or v < lo and g < 0", "held = v > hi or v < lo"),
    (PID, "held by the sign of the error, not by the way of the integral", "held = v > hi and g > 0 or v < lo and g < 0", "held = v > hi and r > y or v < lo and r < y"),
    (PID, "the integral has no limits of its own", "clamp(i + g, lo, hi)", "i + g"),
    (PID, "the output takes the new integral", "    v = p + i + d\n    g = near(b * (r - y))\n", "    g = near(b * (r - y))\n    v = p + i + g + d\n"),
    (PID, "the integral counts in whole steps", "g = near(b * (r - y))", "g = near(b * (r - y) / FINE) * FINE"),
    (PID, "the output is cut, not rounded", "    return near(Q(clamp(v, lo, hi), FINE))", "    return int(Q(clamp(v, lo, hi), FINE))"),
    (PID, "the P part is rounded to whole steps", "p = near(a * (r - y))", "p = near(a * (r - y) / FINE) * FINE"),
    (PID, "a jump of the reference reaches the D part", "        x = y * FINE\n", "        x = (y - r) * FINE\n"),
    (PID, "the first call has a D part", "        if not st.on: st.f, st.on = x, True\n        d", "        st.on = True\n        d"),
    (PID, "the filter moves before the D part is taken", "        d = near(k * (st.f - x) / FINE)\n        st.f = toward(st.f, x, c[\"d_filter\"], ts)", "        st.f = toward(st.f, x, c[\"d_filter\"], ts)\n        d = near(k * (st.f - x) / FINE)"),
    (PID, "the D part forgets its filter", 'c["kd"] / (c["d_filter"] + ts) * unit', 'c["kd"] / ts * unit'),
    (PID, "the limits are rounded to the outside", 'ceil(c["limits"][0] / u.step), floor(c["limits"][1] / u.step)', 'floor(c["limits"][0] / u.step), ceil(c["limits"][1] / u.step)'),
    (("pid_within",), "the room does not reach the integral", "    i = clamp(st.i, lo, hi)", "    i = clamp(st.i, *(n * FINE for n in limits(c, u)))"),
    (("pid_within",), "a room below zero turns the limits round", "max(lo, -max(room, 0) * FINE), min(hi, max(room, 0) * FINE)", "max(lo, -room * FINE), min(hi, room * FINE)"),
    (PID, "ki without the period", 'c["ki"] * ts * unit', 'c["ki"] * Q(1, 1000) * unit'),
    (("lowpass",) + PID, "the filter rounds to nearest and stops short", "    return f + (ceil(way) if way > 0 else floor(way))", "    return f + near(way)"),
    (("lowpass",) + PID, "the filter always rounds down", "    return f + (ceil(way) if way > 0 else floor(way))", "    return f + floor(way)"),
    (("lowpass",), "k = ts / tau", "    way = (x - f) * ts / (tau + ts)", "    way = (x - f) * min(ts / tau if tau else Q(1), Q(1))"),
    (("lowpass",), "the filter starts at zero", "    if not st.on: st.f, st.on = x * FINE, True\n    st.f = toward(st.f, x * FINE, c[\"tau\"], ts)", "    st.on = True\n    st.f = toward(st.f, x * FINE, c[\"tau\"], ts)"),
    (("lowpass",), "the filter keeps whole steps", "    st.f = toward(st.f, x * FINE, c[\"tau\"], ts)\n    return", "    st.f = near(Q(toward(st.f, x * FINE, c[\"tau\"], ts), FINE)) * FINE\n    return"),
    (("rate_limit",), "a ramp counts in whole steps", "floor(c[k] * ts / t.step * FINE)", "floor(c[k] * ts / t.step) * FINE"),
    (("rate_limit",), "a rate is rounded up", "floor(c[k] * ts / t.step * FINE)", "ceil(c[k] * ts / t.step * FINE)"),
    (("rate_limit",), "up and down are exchanged", 'for k in ("up", "down"))\n', 'for k in ("down", "up"))\n'),
    (("rate_limit",), "a ramp passes its goal", "st.f += clamp(x * FINE - st.f, -down, up)", "st.f += up if x * FINE > st.f else -down if x * FINE < st.f else 0"),
    (("rate_limit",), "the output of a ramp is cut", "    st.f += clamp(x * FINE - st.f, -down, up)\n    return near(Q(st.f, FINE))", "    st.f += clamp(x * FINE - st.f, -down, up)\n    return floor(Q(st.f, FINE))"),
    (("circle_rest",), "the rest is rounded to nearest", "return isqrt(max(r * r - x * x, 0))", "return near(Q(isqrt(4 * max(r * r - x * x, 0)), 2))"),
    (("circle_rest",), "a square in place of the circle", "return isqrt(max(r * r - x * x, 0))", "return r if abs(x) < r else 0"),
    (("clarke_park",), "the second current is taken with the wrong sign", "(ia + 2 * ib) * INV_SQRT3", "(ia - 2 * ib) * INV_SQRT3"),
    (("clarke_park",), "beta is rounded first", "(ia + 2 * ib) * INV_SQRT3", "near((ia + 2 * ib) * INV_SQRT3)"),
    (("clarke_park", "inv_park"), "the axes turn the other way", "Q(sin_turn(angle), 32768)", "Q(-sin_turn(angle), 32768)"),
    (("clarke_park", "inv_park"), "too great a current wraps", "clamp(near(v), t.lo, t.hi) for v in", "(near(v) - t.lo) % (t.hi - t.lo + 1) + t.lo for v in"),
    (("svm",), "no third harmonic", "mid = (max(u) + min(u)) / 2", "mid = 0"),
    (("svm",), "the lowest phase stays at zero", "mid = (max(u) + min(u)) / 2", "mid = min(u) + bus / t.step / 2"),
    (("svm",), "a duty outside is not clamped", "clamp(near((Q(1, 2) + (x - mid) * t.step / bus) * 10000), 0, 10000)", "near((Q(1, 2) + (x - mid) * t.step / bus) * 10000)"),
    (("interp",), "every piece has the width of the first", "xs[i] - xs[i - 1]))", "xs[1] - xs[0]))"),
    (("interp",), "the line is cut, not rounded", "ys[i - 1] + near(Q(", "ys[i - 1] + floor(Q("),
    (("interp",), "outside the table its ends hold", "    if not xs[0] <= x <= xs[-1]: return None\n", "    x = clamp(x, xs[0], xs[-1])\n"),
    (("interp",), "the last point is outside", "if not xs[0] <= x <= xs[-1]", "if not xs[0] <= x < xs[-1]"),
    (("crc8",), "the lowest bit first", "c = (c << 1 & 255) ^ (poly if c & 128 else 0)", "c = c >> 1 ^ (poly if c & 1 else 0)"),
    (("crc16_modbus",), "starts at zero", "c = 0xFFFF", "c = 0"),
    (("crc16_modbus",), "the polynomial is not turned round", "0xA001", "0x8005"),
    (("number",), "the sign holds only for the part before the point", '    n = near(Q(int(m[2] + (m[3] or b"")), 10 ** len(m[3] or b"")) / t.step * (-1 if m[1] == b"-" else 1))', '    n = near((int(m[1] + m[2]) + Q(int(m[3] or b"0"), 10 ** len(m[3] or b""))) / t.step)'),
    (("number",), "a value outside the range wraps", "return n if t.lo <= n <= t.hi else None", "return (n - t.lo) % (t.hi - t.lo + 1) + t.lo"),
    (("number",), "stops at the first strange byte", 'm = re.fullmatch(rb"([+-]?)([0-9]+)(?:\\.([0-9]+))?", text)', 'm = re.match(rb"([+-]?)([0-9]+)(?:\\.([0-9]+))?", text)'),
    (("number",), "the digits behind the point are cut", '    n = near(Q(int(', '    n = floor(Q(int('),
    (("atan2", "angles"), "below the axis the angle keeps its sign", "    return -a if y < ZERO else a\n", "    return a\n"),
    (("atan2", "angles"), "the angle is taken from the quotient y / x", "    elif x < ZERO: a = PI - a\n", ""),
    (("atan2", "angles"), "a multiplication and an addition are joined", "def __mul__(a, b): return F(a.v * b.v)", "def __mul__(a, b): p = F(a.v * b.v); p.w = a.v * b.v; return p\n    def __radd__(a, b): return a + b"),
    (("sin", "cos"), "a quarter turn in one piece", ' - F(n) * F(Q("1.08043341e-05"))', ""),
    (("join", "turn"), "the length is not brought back", "    return [one(p * k) for p in (w, x, y, z)]", "    return [one(p) for p in (w, x, y, z)]"),
    (("join",), "first a, then b", "(aw, ax, ay, az), (bw, bx, by, bz) = a, b", "(bw, bx, by, bz), (aw, ax, ay, az) = a, b"),
    (("turn",), "the whole angle in place of the half", "scale(w, F(ts / 2))", "scale(w, F(ts))"),
    (("turn",), "one sign of the cross product is wrong", "(aw * hx + (ay * hz - az * hy))", "(aw * hx + (az * hy - ay * hz))"),
    (("rotate",), "the way back", "t = scale(cross(a[1:], v), F(2))", "t = scale(cross(v, a[1:]), F(2))"),
]

def variant(old, new):
    text = SOURCE.replace(old, new)
    if old == new or text == SOURCE: raise SystemExit("the text of a wrong version is not in library.py: %s" % old)
    if "__radd__" in new: text = text.replace("    def __add__(a, b): return F(a.v + b.v)", "    def __add__(a, b): return F(getattr(a, 'w', a.v) + b.v) if not hasattr(b, 'w') else F(a.v + b.w)")
    m = types.ModuleType("wrong")
    exec(compile(text, "wrong", "exec"), m.__dict__)
    return m

def lines_for(names, r):
    """lines of the small types and of the real ones that call one of these functions"""
    if not POOL:
        for line in list(attack.small(random.Random(3))) + list(attack.chance(random.Random(4), 150)): POOL.setdefault(line.split()[0], []).append(line)
    return [line for n in names for line in r.sample(POOL.get(n, []), min(2000 if n == "number" else 200, len(POOL.get(n, []))))]

def safely(m):
    def answer(line):
        try: return m.answer(line)
        except (ArithmeticError, ValueError, TypeError, m.Refused): return "refused: it broke"
    return answer

def main(names):
    table = [tuple(s.strip() for s in raw.split("#")[0].partition("=>"))[::2] for raw in open(os.path.join(HERE, "library.txt"), encoding="ascii") if "=>" in raw]
    r, missed = random.Random(5), 0
    with tempfile.TemporaryDirectory() as folder:
        program = attack.build(folder)
        for hits, name, old, new in WRONG:
            if names and name not in names: continue
            answer = safely(variant(old, new))
            p = attack.judge(lines_for(hits, r), program, answer)
            found = p.stdout.strip().split(", ")[-1].split()[0]
            shown = sum(answer(text) != want for text, want in table)
            missed += found == "0" or shown < 5
            print("%s  %7s calls wrong, %3d lines of the file  %s: %s" % ("ok    " if found != "0" and shown >= 5 else "MISSED", found, shown, hits[0], name), flush=True)
    print("%d wrong versions, %d missed" % (len(names or WRONG), missed))
    return missed > 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
