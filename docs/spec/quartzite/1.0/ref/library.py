#!/usr/bin/env python3
"""Reference for chapter 21: the functions of the library, each with the integers and the f32 values that compiled code has to give.
Python 3, standard library only.

usage: python3 -I library.py <file>            answers every line of the file
       python3 -I library.py --check <file>    compares each answer with the one that stands behind `=>`
       python3 -I library.py -e '<line>'       answers one line

A line is   <function> <types> <period> <settings> : <calls> => <results>      `#` starts a comment.
  type      i16/2048: the counts of an i16, each 1/2048 of the unit. For pid and pid_within first the type of the measurement, then the
            type of the output.      period   50us, 1ms, 0.5s      setting   kp=0.22, limits=-10.5..=10.5, in the units of the types
  call      the arguments as counts of their types, with commas and no blanks. A function with a state has many calls in a line, one
            state for all of them. Between them `zero` puts the state back to its first value, `kp=0.4` changes a setting.
  result    pid, pid_within: output:integral:filter, the last two in fine steps, `-` for a filter that has not begun
            lowpass, rate_limit: output:state       a function without a state: its values with commas; `none`; `BadNumber`
  An f32 is written with nine digits, a vector x,y,z, a quaternion w,x,y,z, two of them with `;`. Bytes are written as in 31320a,
  a text for `number` as in "12.5". A call that is refused when the program is built gives `refused:` and why: the name of a `require`
  in the function (Q26201), `16 bits` for a type that is too wide (R25001), `64 bits` for a count that does not fit (R25101).
"""
import re
import sys
from fractions import Fraction as Q
from math import ceil, floor, isqrt

FINE = 32768                                           # fine steps in one step of a type: a state keeps 15 bits more than its type

class Refused(Exception):
    """the program is refused when it is built"""

class Num:
    """a type: its least and greatest count, its step, and one unit counted in it"""
    def __init__(self, text):
        m = re.fullmatch(r"([iu])(\d+)/(\d+)", text)
        w, self.text, self.step = int(m[2]), text, Q(1, int(m[3]))
        self.lo, self.hi = (-2 ** (w - 1), 2 ** (w - 1) - 1) if m[1] == "i" else (0, 2 ** w - 1)

def near(v):
    """to the nearest whole number, a half away from zero"""
    return floor(v + Q(1, 2)) if v >= 0 else -floor(Q(1, 2) - v)

def clamp(v, lo, hi):
    return min(max(v, lo), hi)

def fits(most, *factors):
    """what is counted before a rounding, at most `most` times the numerator of the factor, has to stay inside 64 bits"""
    if any(most * abs(f.numerator) >= 2 ** 63 or f.denominator >= 2 ** 63 for f in factors): raise Refused("64 bits")

def narrow(*types):
    if any(t.hi - t.lo >= 2 ** 16 for t in types): raise Refused("16 bits")

def require(**rules):
    for name, holds in rules.items():
        if not holds: raise Refused(name)

# ---- std.control ----

class State:
    """.zero"""
    def __init__(self):
        self.i, self.f, self.on = 0, 0, False

def toward(f, x, tau, ts):
    """one step of a low-pass from f to x: at least one fine step, never past x"""
    way = (x - f) * ts / (tau + ts)
    return f + (ceil(way) if way > 0 else floor(way))

def filter_rules(tau, ts):
    k = ts / (tau + ts)
    fits(1, (2 ** 31 + 2 ** 32 * k) * k.denominator)

def limits(c, u):
    """the limits in whole steps of the output, rounded to the inside"""
    return ceil(c["limits"][0] / u.step), floor(c["limits"][1] / u.step)

def gains(q, u, ts, c):
    """fine steps of the output for one step of the error, for one that lasts a period, for one step that the measurement moves"""
    unit = q.step / u.step * FINE
    return c["kp"] * unit, c["ki"] * ts * unit, c["kd"] / (c["d_filter"] + ts) * unit

def pid_rules(q, u, ts, c, room):
    (least, most), (lo, hi) = c["limits"], limits(c, u)
    require(limits_in_order=least < most, limits_in_type=u.lo * u.step <= least and most <= u.hi * u.step, limits_a_step_apart=lo < hi,
            limits_around_zero=not room or least <= 0 <= most, filter_not_negative=c["d_filter"] >= 0)
    narrow(q, u)
    a, b, k = gains(q, u, ts, c)
    require(gains_of_one_sign=a * b >= 0 and a * k >= 0 and b * k >= 0, integral_moves=b == 0 or abs(b) >= Q(1, 2))
    filter_rules(c["d_filter"], ts)
    fits(q.hi - q.lo, a, b)
    fits(2 ** 32, k / FINE)
    fits(1, Q(near(abs(k) * 2 ** 32 / FINE) * 4), Q(near(abs(a) * (q.hi - q.lo)) + 2 ** 31 + 2 ** 61))      # the D part has 62 bits, and p + i + d fits

def pid(q, u, ts, c, st, r, y, room=None):
    """the output for the reference r and the measurement y, as a count of u"""
    lo, hi = (n * FINE for n in limits(c, u))
    if room is not None: lo, hi = max(lo, -max(room, 0) * FINE), min(hi, max(room, 0) * FINE)
    a, b, k = gains(q, u, ts, c)
    i = clamp(st.i, lo, hi)
    p = near(a * (r - y))
    d = 0
    if k == 0:
        st.on = False
    else:
        x = y * FINE
        if not st.on: st.f, st.on = x, True
        d = near(k * (st.f - x) / FINE)
        st.f = toward(st.f, x, c["d_filter"], ts)
    v = p + i + d
    g = near(b * (r - y))
    held = v > hi and g > 0 or v < lo and g < 0
    st.i = i if held else clamp(i + g, lo, hi)
    return near(Q(clamp(v, lo, hi), FINE))

def lowpass(t, ts, c, st, x):
    if not st.on: st.f, st.on = x * FINE, True
    st.f = toward(st.f, x * FINE, c["tau"], ts)
    return near(Q(st.f, FINE))

def rate_rules(t, ts, c):
    require(ramp_moves=min(c["up"], c["down"]) * ts / t.step * FINE >= 1)
    narrow(t)

def rate_limit(t, ts, c, st, x):
    up, down = (floor(c[k] * ts / t.step * FINE) for k in ("up", "down"))
    st.f += clamp(x * FINE - st.f, -down, up)
    return near(Q(st.f, FINE))

def circle_rest(r, x):
    return isqrt(max(r * r - x * x, 0))

# ---- the motor ----

INV_SQRT3, HALF_SQRT3 = Q(9686330, 2 ** 24), Q(14529495, 2 ** 24)      # 1 / sqrt(3) and sqrt(3) / 2, to 24 bits behind the point

def sin_turn(a):
    """the sine of a / 65536 of a turn, in steps of 1/32768"""
    half = lambda n: (n + 8192) >> 14                  # a half goes up
    x = 16384 - (a & 16383) if a & 16384 else a & 16383
    s, t = half(x * x), -284
    for c in (5207, -42330, 102943): t = c + half(s * t)
    return ((x * t + 16384) >> 15) * (-1 if a & 32768 else 1)

def cos_turn(a):
    return sin_turn(a + 16384 & 65535)

def turned(t, a, b, angle):
    """(a, b) seen from axes that stand at the angle"""
    c, s = Q(cos_turn(angle), 32768), Q(sin_turn(angle), 32768)
    return [clamp(near(v), t.lo, t.hi) for v in (a * c + b * s, b * c - a * s)]

def clarke_park(t, ia, ib, angle):
    return turned(t, ia, (ia + 2 * ib) * INV_SQRT3, angle)

def inv_park(t, vd, vq, angle):
    return turned(t, vd, vq, -angle & 65535)

def svm(t, bus, alpha, beta):
    w = beta * HALF_SQRT3
    u = (Q(alpha), w - Q(alpha, 2), -w - Q(alpha, 2))
    mid = (max(u) + min(u)) / 2
    return [clamp(near((Q(1, 2) + (x - mid) * t.step / bus) * 10000), 0, 10000) for x in u]

# ---- std.tables, std.crc, std.text ----

def interp(xs, ys, x):
    require(columns_alike=len(xs) == len(ys) >= 2, first_column_rises=all(a < b for a, b in zip(xs, xs[1:])))
    if not xs[0] <= x <= xs[-1]: return None
    i = next(i for i in range(1, len(xs)) if x <= xs[i])
    return ys[i - 1] + near(Q((x - xs[i - 1]) * (ys[i] - ys[i - 1]), xs[i] - xs[i - 1]))

def crc8(data, poly, c):
    for b in data:
        c ^= b
        for _ in range(8): c = (c << 1 & 255) ^ (poly if c & 128 else 0)
    return c

def crc16_modbus(data):
    c = 0xFFFF
    for b in data:
        c ^= b
        for _ in range(8): c = c >> 1 ^ (0xA001 if c & 1 else 0)
    return c

def number(t, text):
    m = re.fullmatch(rb"([+-]?)([0-9]+)(?:\.([0-9]+))?", text)
    if not m or m[3] and (t.step == 1 or len(m[3]) > 10) or int(m[2] + (m[3] or b"")) > 9_999_999_999: return None
    n = near(Q(int(m[2] + (m[3] or b"")), 10 ** len(m[3] or b"")) / t.step * (-1 if m[1] == b"-" else 1))
    return n if t.lo <= n <= t.hi else None

# ---- std.math: every operation gives the f32 next to the exact result, a tie the even one; the order is the order of the text ----

def f32(v):
    v = Q(v)
    a = abs(v)
    if a == 0: return Q(0)
    e = a.numerator.bit_length() - a.denominator.bit_length()
    e -= Q(2) ** e > a
    unit = Q(2) ** (max(e, -126) - 23)
    n = floor(a / unit)
    n += (a / unit - n, n % 2) > (Q(1, 2), 0)
    if n * unit >= 2 ** 128: raise Refused("finite")
    return n * unit if v > 0 else -n * unit

class F:
    """an f32: each operator rounds once"""
    def __init__(self, v): self.v = f32(v)
    def __add__(a, b): return F(a.v + b.v)
    def __sub__(a, b): return F(a.v - b.v)
    def __mul__(a, b): return F(a.v * b.v)
    def __truediv__(a, b): return F(a.v / b.v)
    def __neg__(a): return F(-a.v)
    def __lt__(a, b): return a.v < b.v

def sqrt(a):
    """the f32 next to the root: 80 bits of it, and one more when something is left"""
    n, k = a.v.numerator * a.v.denominator << 160, a.v.denominator << 80
    return F(Q(2 * isqrt(n) + (isqrt(n) ** 2 != n), 2 * k))

ONE, HALF, ZERO, PI, PI_2, PI_4 = F(1), F(Q(1, 2)), F(0), F(Q("3.14159274")), F(Q("1.57079637")), F(Q("0.785398185"))

def poly(s, *c):
    """((c0 s + c1) s + c2) s + .."""
    p = F(Q(c[0]))
    for k in c[1:]: p = p * s + F(Q(k))
    return p

def quarter(x, k):
    """the sine of x + k quarter turns, for x from -100 to 100"""
    n = near((x * F(Q("0.636619747"))).v)
    r = x - F(n) * F(Q("1.57078552")) - F(n) * F(Q("1.08043341e-05"))
    s = r * r
    if n + k & 1: a = ONE - (HALF * s - s * s * poly(s, "2.44377297e-05", "-0.00138873619", "0.0416666456"))
    else: a = r + r * s * poly(s, "-0.00019514632", "0.00833215564", "-0.166666552")
    return -a if n + k & 2 else a

def sin(x): return quarter(x, 0)
def cos(x): return quarter(x, 1)

def atan2(y, x):
    ax, ay = F(abs(x.v)), F(abs(y.v))
    top, low = (ay, ax) if ax < ay else (ax, ay)
    if top.v == 0: return ZERO
    z, base = low / top, ZERO
    if F(Q("0.414213568")) < z: z, base = (z - ONE) / (z + ONE), PI_4
    s = z * z
    a = base + (z + z * s * poly(s, "0.0805347711", "-0.138776079", "0.199777037", "-0.333329499"))
    if ax < ay: a = PI_2 + a if x < ZERO else PI_2 - a
    elif x < ZERO: a = PI - a
    return -a if y < ZERO else a

def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def cross(a, b): return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
def add(a, b): return [x + y for x, y in zip(a, b)]
def scale(a, k): return [x * k for x in a]
def length(a): return sqrt(dot(a, a))
def one(x): return F(clamp(x.v, -1, 1))

def direction(a, least):
    n = length(a)
    return None if n < least or n.v == 0 else [one(x / n) for x in a]

def whole(w, x, y, z):
    """brings the length back to 1: one step of Newton"""
    k = F(Q("1.5")) - HALF * (w * w + x * x + y * y + z * z)
    return [one(p * k) for p in (w, x, y, z)]

def join(a, b):
    (aw, ax, ay, az), (bw, bx, by, bz) = a, b
    return whole(aw * bw - (ax * bx + ay * by + az * bz), aw * bx + bw * ax + (ay * bz - az * by),
                 aw * by + bw * ay + (az * bx - ax * bz), aw * bz + bw * az + (ax * by - ay * bx))

def inverse(a): return [a[0]] + [-x for x in a[1:]]

def rotate(a, v):
    t = scale(cross(a[1:], v), F(2))
    return add(add(v, scale(t, a[0])), cross(a[1:], t))

def turn(a, w, ts):
    """follows the rate w, in axes of the body, for one period"""
    (aw, ax, ay, az), (hx, hy, hz) = a, scale(w, F(ts / 2))
    return whole(aw - (ax * hx + ay * hy + az * hz), ax + (aw * hx + (ay * hz - az * hy)),
                 ay + (aw * hy + (az * hx - ax * hz)), az + (aw * hz + (ax * hy - ay * hx)))

def angles(a):
    """roll, pitch and yaw; (c, s) is where the x axis of the body points, seen from above"""
    (w, x, y, z), two = a, F(2)
    c, s = ONE - two * (y * y + z * z), two * (w * z + x * y)
    return [atan2(two * (w * x + y * z), ONE - two * (x * x + y * y)), atan2(two * (w * y - z * x), sqrt(c * c + s * s)), atan2(s, c)]

# ---- reading a line ----

def time(text):
    n, u = re.fullmatch(r"(-?[\d.]+)(s|ms|us)", text).groups()
    return Q(n) / {"s": 1, "ms": 1000, "us": 10 ** 6}[u]

def setting(text):
    k, v = text.split("=", 1)
    if k in ("xs", "ys"): return k, [int(n) for n in v.split(",")]
    if k in ("poly", "init"): return k, int(v, 0)
    if ".." in v: return k, [Q(n) for n in v.split("..=")]
    return k, time(v) if v[-1] == "s" else Q(v)

def ints(t): return [int(n) for n in t.split(",")]
def reals(t): return [[F(Q(n)) for n in part.split(",")] for part in t.split(";")]

def show(r):
    if r is None: return "none"
    return ",".join("%.9g" % float(x.v) if isinstance(x, F) else str(x) for x in (r if isinstance(r, list) else [r]))

PURE = {"sin": sin, "cos": cos, "atan2": atan2, "sqrt": sqrt}
LISTS = {"dot": dot, "cross": cross, "join": join, "rotate": rotate, "angles": angles, "inverse": inverse}

def answer(line):
    """what stands behind => for this line"""
    head, calls = line.split(" : ", 1) if " : " in line else (line, "")
    name, *words = head.split()
    types = [Num(w) for w in words if re.fullmatch(r"[iu]\d+/\d+", w)]
    c = dict(setting(w) for w in words if "=" in w)
    ts = next((time(w) for w in words if re.fullmatch(r"[\d.]+(s|ms|us)", w)), None)
    try:
        if name == "number":
            n = number(types[0], calls.strip()[1:-1].encode())
            return "BadNumber" if n is None else str(n)
        if name in ("crc8", "crc16_modbus"):
            data = bytes.fromhex(calls)
            return "0x%02X" % crc8(data, c["poly"], c["init"]) if name == "crc8" else "0x%04X" % crc16_modbus(data)
        out, st = [], State()
        for call in calls.split():
            if call == "zero": st = State()
            elif "=" in call: c.update([setting(call)])
            elif name in ("pid", "pid_within"):
                pid_rules(*types, ts, c, name == "pid_within")
                u = pid(*types, ts, c, st, *ints(call))
                out.append("%d:%d:%s" % (u, st.i, st.f if st.on else "-"))
            elif name == "lowpass":
                require(filter_not_negative=c["tau"] >= 0)
                filter_rules(c["tau"], ts)
                narrow(types[0])
                out.append("%d:%d" % (lowpass(types[0], ts, c, st, int(call)), st.f))
            elif name == "rate_limit":
                rate_rules(types[0], ts, c)
                out.append("%d:%d" % (rate_limit(types[0], ts, c, st, int(call)), st.f))
            elif name in ("isqrt", "circle_rest", "sin_turn", "cos_turn"):
                out.append(show({"isqrt": isqrt}.get(name, globals()[name])(*ints(call))))
            elif name in ("clarke_park", "inv_park"): out.append(show(globals()[name](types[0], *ints(call))))
            elif name == "svm": out.append(show(svm(types[0], c["bus"], *ints(call))))
            elif name == "interp": out.append(show(interp(c["xs"], c["ys"], int(call))))
            elif name in PURE: out.append(show(PURE[name](*reals(call)[0])))
            elif name in LISTS: out.append(show(LISTS[name](*reals(call))))
            elif name in ("add", "scale", "length", "direction"):
                a, *b = reals(call)
                out.append(show(globals()[name](a, *(b if name == "add" else [k[0] for k in b]))))
            elif name == "turn": out.append(show(turn(*reals(call), ts)))
            else: raise SyntaxError("no function `%s`" % name)
        return " ".join(out)
    except Refused as e:
        return "refused: %s" % e

def main(args):
    if args[:1] == ["-e"]: return print(answer(args[1]))
    check = args[0] == "--check"
    n = bad = 0
    for raw in open(args[-1], encoding="ascii"):
        line = raw.split("#")[0].strip()
        if not line: continue
        text, _, want = (s.strip() for s in line.partition("=>"))
        got, n = answer(text), n + 1
        if not check: print(text, "=>", got)
        elif got != want:
            bad += 1
            print("DIFFERENT  %s\n  file       %s\n  reference  %s" % (text, want, got))
    if check: print("%d lines, %d differ" % (n, bad))
    return bad > 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
