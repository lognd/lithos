#!/usr/bin/env python3
"""Holds library.py against library_attack.c: makes calls, asks the reference, and lets the second program judge each answer.
Python 3, standard library only; gcc.

usage: python3 -I library_attack.py [small] [angles] [random] [long]    every small type completely, every angle, random calls of the
                                                       real types, the long runs of library_attack.c; without a word all four
       python3 -I library_attack.py --vectors          prints the lines of library.txt
       python3 -I library_attack.py --floats <n>       the f32 functions on every f32 of their range, in n runs one after the other
"""
import os
import random
import struct
import subprocess
import sys
import tempfile
from fractions import Fraction as Q

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import library as ref

REAL = [("i16/256", "i16/2048"), ("i16/256", "i16/10000"), ("i16/32", "u16/10000"), ("u16/100", "i16/512")]
SMALL = [("i4/4", "i4/8"), ("i4/1", "u4/1"), ("i5/2", "i4/10"), ("u4/8", "i5/16")]
PERIODS = ["50us", "100us", "1ms", "2.5ms", "20ms", "1s"]

# ---- lines ----

def dec(v, digits=4):
    """a number of a few digits, as a person writes it"""
    return ("%.*g" % (digits, v)) if 1e-4 <= abs(v) < 1e6 or v == 0 else "%.*f" % (12, v)

def ends(t):
    n = ref.Num(t)
    return n.lo, n.hi

def walk(r, t, near=None):
    """a count: an end, something near the last one, or anything"""
    lo, hi = ends(t)
    k = r.random()
    if k < 0.12: return r.choice((lo, hi, 0 if lo <= 0 else lo, lo + 1, hi - 1))
    if k < 0.7 and near is not None: return min(max(near + r.randint(-(hi - lo) // 60 - 2, (hi - lo) // 60 + 2), lo), hi)
    return r.randint(lo, hi)

def settings(r, q, u, ts):
    """gains that move the output between a hundredth of a step and twenty steps for one step of the measurement"""
    a, b = ref.Num(q), ref.Num(u)
    g = lambda lo, hi: Q(dec(float(b.step / a.step) * 10 ** r.uniform(lo, hi), r.choice((2, 3, 5))))
    s = r.choice((1, 1, 1, -1))
    kp = g(-2, 1.3) * s if r.random() < 0.9 else Q(0)
    ki = Q(dec(float(g(-4, 0) / ref.time(ts)), 3)) * s if r.random() < 0.85 else Q(0)
    tau = r.choice(("0s", "%dus" % (r.randint(1, 40) * int(ref.time(ts) * 10 ** 6)), "%dus" % r.randint(1, 90000)))
    kd = Q(dec(float(g(-1.5, 1) * (ref.time(ts) + ref.time(tau))), 3)) * s if r.random() < 0.6 else Q(0)
    lo, hi = sorted(r.sample(range(b.lo, b.hi + 1), 2))
    if r.random() < 0.7: lo, hi = (max(b.lo, -hi), hi) if hi > 0 else (lo, hi)
    if lo >= hi: hi = lo + 1
    f = lambda n: dec(float(n * b.step), 6)
    return {"kp": kp, "ki": ki, "kd": kd, "d_filter": tau, "limits": "%s..=%s" % (f(lo), f(hi))}

def text(v):
    """a decimal number without an exponent"""
    if isinstance(v, str): return v
    n = 0
    while (v * 10 ** n).denominator > 1: n += 1
    s = "%0*d" % (n + 1, abs(v.numerator * 10 ** n // v.denominator))
    return "-" * (v < 0) + (s[:-n] + "." + s[-n:] if n else s)

def g_pid(r, types, calls, every=False):
    q, u = types
    ts = r.choice(PERIODS)
    c = settings(r, q, u, ts)
    room = r.random() < 0.3 and Q(c["limits"].split("..=")[0]) <= 0 <= Q(c["limits"].split("..=")[1])
    out, a, b = [], None, None
    pairs = [(x, y) for x in range(ends(q)[0], ends(q)[1] + 1) for y in range(ends(q)[0], ends(q)[1] + 1)] if every else []
    r.shuffle(pairs)
    for _ in range(len(pairs) or calls):
        if r.random() < 0.02: out.append("zero")
        if r.random() < 0.03: out.append("%s=%s" % (lambda k, d: (k, text(d[k])))(r.choice(("kp", "ki", "kd", "d_filter")), dict(settings(r, q, u, ts), kp=c["kp"], kd=c["kd"], ki=c["ki"] / 2)))
        a, b = pairs.pop() if every else (walk(r, q, a) if r.random() < 0.3 or a is None else a, walk(r, q, b))
        out.append("%d,%d" % (a, b) + (",%d" % walk(r, u, 0) if room else ""))
    return "%s %s %s %s %s : %s" % ("pid_within" if room else "pid", q, u, ts, " ".join("%s=%s" % (k, text(v)) for k, v in c.items()), " ".join(out))

def g_lowpass(r, t, calls):
    ts = r.choice(PERIODS)
    tau = r.choice(("0s", "%dus" % r.randint(1, 3000000), "%dus" % (r.randint(1, 60) * int(ref.time(ts) * 10 ** 6))))
    out, x = [], None
    for _ in range(calls):
        if r.random() < 0.03: out.append("zero")
        x = x if x is not None and r.random() < 0.6 else walk(r, t, x)
        out.append(str(x))
    return "lowpass %s %s tau=%s : %s" % (t, ts, tau, " ".join(out))

def g_rate(r, t, calls):
    ts, n = r.choice(PERIODS), ref.Num(t)
    f = lambda: dec(float(n.step / ref.time(ts)) * 10 ** r.uniform(-4.4, 2.5), 3)
    out, x = [], None
    for _ in range(calls):
        if r.random() < 0.02: out.append("zero")
        x = x if x is not None and r.random() < 0.8 else walk(r, t, x)
        out.append(str(x))
    return "rate_limit %s %s up=%s down=%s : %s" % (t, ts, f(), f(), " ".join(out))

def g_table(r, calls, every=False):
    n = r.randint(2, 7)
    lo, hi = (-8, 7) if every else r.choice(((-32768, 32767), (0, 120000)))
    xs = sorted(r.sample(range(lo, hi + 1), n))
    ys = [r.randint(-8, 7) if every else r.randint(-32768, 32767) for _ in xs]
    if r.random() < 0.5: ys.sort(reverse=r.random() < 0.5)
    at = range(lo, hi + 1) if every else [r.choice((r.randint(lo, hi), r.choice(xs), r.choice(xs) + 1, r.choice(xs) - 1, r.randint(xs[-2], xs[-1]))) for _ in range(calls)]
    return "interp xs=%s ys=%s : %s" % (",".join(map(str, xs)), ",".join(map(str, ys)), " ".join(map(str, at)))

def g_number(r):
    t = r.choice(("u16/1", "i16/1", "u16/1024", "i16/256", "i32/1", "u8/10", "i32/4096"))
    n = ref.Num(t)
    s = "%s%d" % (r.choice(("", "", "", "-", "-" if n.lo < 0 else "", "+")), r.choice((r.randint(0, 9), r.randint(0, int(n.hi * n.step) + 2), n.hi, n.hi + 1, r.randint(0, 10 ** r.randint(1, 12)))))
    if r.random() < (0.7 if n.step < 1 else 0.1): s += "." + "".join(r.choice("0123456789") for _ in range(r.choice((0, 1, 1, 2, 3, 5, 9, 10, 11))))
    if r.random() < 0.15:
        k = r.randint(0, len(s))
        s = s[:k] + r.choice(" .-+ax0,") + s[k + r.randint(0, 1):]
    return 'number %s : "%s"' % (t, s)

def real(r, top):
    k = r.random()
    if k < 0.08: return ref.F(r.choice((0, 1, -1, Q(1, 2), top, -top)))
    if k < 0.2: return ref.F(Q(r.uniform(-1, 1)) * Q(10) ** r.randint(-12, 0) * top)
    return ref.F(Q(r.uniform(-1, 1)) * top)

def show(xs): return ",".join("%.9g" % float(x.v) for x in xs)
def vector(r, top): return [real(r, top) for _ in range(3)]

def rotation(r):
    q = [ref.F(Q(r.gauss(0, 1))) for _ in range(4)] if r.random() < 0.9 else [ref.F(k) for k in r.choice(((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, -1)))]
    n = ref.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
    return [ref.one(x / n) for x in q]

def g_float(r, name):
    if name in ("sin", "cos"): return "%s : %s" % (name, show([real(r, r.choice((1, 7, 100)))]))
    if name == "atan2":
        y, x = real(r, r.choice((1, 10, 1000))), real(r, r.choice((1, 10, 1000)))
        if r.random() < 0.1: x = r.choice((y, -y, ref.ZERO))
        return "atan2 : %s" % show([y, x])
    if name == "sqrt": return "sqrt : %s" % show([ref.F(abs(real(r, 10 ** 6).v))])
    if name == "length": return "length : %s" % show(vector(r, 100))
    if name == "direction": return "direction : %s;%s" % (show(vector(r, r.choice((1, 100)))), show([ref.F(r.choice((Q(1, 10), 1, 50)))]))
    if name == "add": return "add : %s;%s" % (show(vector(r, 100)), show(vector(r, 100)))
    if name == "scale": return "scale : %s;%s" % (show(vector(r, 1)), show([real(r, 100)]))
    if name in ("dot", "cross"): return "%s : %s;%s" % (name, show(vector(r, 100)), show(rotation(r)[1:]))
    if name == "join": return "join : %s;%s" % (show(rotation(r)), show(rotation(r)))
    if name in ("inverse", "angles"): return "%s : %s" % (name, show(rotation(r)))
    if name == "rotate": return "rotate : %s;%s" % (show(rotation(r)), show(vector(r, 100)))
    ts = r.choice(("1ms", "2ms", "500us"))
    return "turn %s : %s;%s" % (ts, show(rotation(r)), show(vector(r, int(Q(1, 2) / ref.time(ts)) // 2)))

FLOATS = ["sin", "cos", "atan2", "sqrt", "join", "turn", "rotate", "angles", "length", "dot", "cross"]

# ---- for the second program: one row for each call ----

def bits(x): return struct.unpack("<I", struct.pack("<f", float(x)))[0]
def frac(v): return [Q(v).numerator, Q(v).denominator]

def rows(line, answer):
    head, calls = line.split(" : ", 1) if " : " in line else (line, "")
    name, *words = head.split()
    if answer.startswith("refused") or name in ("direction", "add", "scale", "inverse"): return
    if name == "number":
        t, data = ref.Num(words[0]), calls.strip()[1:-1].encode()
        ok = answer != "BadNumber"
        yield "N %d %d %d %d %s %d %d" % (1 / t.step, t.lo, t.hi, len(data), " ".join(map(str, data)), ok, int(answer) if ok else 0)
        return
    c = dict(ref.setting(w) for w in words if "=" in w)
    if name.startswith("crc"):
        data = bytes.fromhex(calls)
        yield "%s %d %d %d %s %d" % (("8", c["poly"], c["init"]) + (len(data), " ".join(map(str, data)), int(answer, 16)) if name == "crc8" else ("M", 0, 0, len(data), " ".join(map(str, data)), int(answer, 16)))
        return
    t = [ref.Num(w) for w in words if w[0] in "iu" and "/" in w and "=" not in w]
    ts = next((ref.time(w) for w in words if w[0].isdigit()), None)
    res, st = iter(answer.split()), (0, 0, 0)
    for call in calls.split():
        if call == "zero": st = (0, 0, 0); continue
        if "=" in call: c.update([ref.setting(call)]); continue
        a = next(res)
        if name in ("pid", "pid_within"):
            u, i, f = a.split(":")
            new = (int(i), st[1] if f == "-" else int(f), f != "-")
            k = [1 / t[0].step, 1 / t[1].step, *frac(ts), *frac(c["kp"]), *frac(c["ki"]), *frac(c["kd"]), *frac(c["d_filter"]), *frac(c["limits"][0]), *frac(c["limits"][1])]
            r, y, *room = ref.ints(call)
            yield "P %s" % " ".join("%d" % v for v in (*k, *st, r, y, len(room), *(room or [0]), int(u), *new))
            st = new
        elif name in ("lowpass", "rate_limit"):
            y, f = map(int, a.split(":"))
            if name == "lowpass": yield "L %s" % " ".join("%d" % v for v in (*frac(ts), *frac(c["tau"]), st[1], st[2], int(call), y, f))
            else: yield "R %s" % " ".join("%d" % v for v in (1 / t[0].step, *frac(ts), *frac(c["up"]), *frac(c["down"]), st[1], int(call), y, f))
            st = (0, f, 1)
        elif name == "circle_rest": yield "C %s %s" % (call.replace(",", " "), a)
        elif name == "isqrt": yield "Q %s %s" % (call, a)
        elif name in ("clarke_park", "inv_park"): yield "%s %d %d %s %s" % ("K" if name == "clarke_park" else "V", t[0].lo, t[0].hi, call.replace(",", " "), a.replace(",", " "))
        elif name == "svm": yield "S %d %d %d %s %s" % (1 / t[0].step, *frac(c["bus"]), call.replace(",", " "), a.replace(",", " "))
        elif name == "interp": yield "I %d %s %s %s %s" % (len(c["xs"]), " ".join(map(str, c["xs"])), " ".join(map(str, c["ys"])), call, "0 0" if a == "none" else "1 " + a)
        elif name in FLOATS:
            args = [x for part in ref.reals(call) for x in part] + ([ref.F(ts / 2)] if name == "turn" else [])
            yield "F %d %s" % (FLOATS.index(name), " ".join(str(bits(x.v)) for x in args + [ref.F(Q(w)) for w in a.split(",")]))

# ---- what is run ----

def small(r):
    """every input of the small types"""
    for types in SMALL:
        for _ in range(12): yield g_pid(r, types, 0, every=True)
        for _ in range(12): yield g_lowpass(r, types[0], 60)
        for _ in range(12): yield g_rate(r, types[0], 60)
    for _ in range(400): yield g_table(r, 0, every=True)
    for a in range(-128, 128): yield "circle_rest : " + " ".join("%d,%d" % (a, b) for b in range(-128, 128))
    for n in range(0, 65536, 256): yield "isqrt : " + " ".join(map(str, range(n, n + 256)))
    for bus in ("24", "12.6", "5"):
        for a in range(-32, 32): yield "svm i6/2 bus=%s : %s" % (bus, " ".join("%d,%d" % (a, b) for b in range(-32, 32)))
    for a in range(256): yield "crc8 poly=0x31 init=0xFF : %02x" % a; yield "crc16_modbus : %02x" % a
    letters = "019.-+a "
    for n in range(8 ** 4):
        s, k = "", n
        while k: s, k = s + letters[k % 8], k // 8
        yield 'number %s : "%s"' % (("i16/256", "u16/1")[n % 2], s)

def angles(r):
    """every angle, with three vectors"""
    for name in ("clarke_park", "inv_park"):
        for a, b in ((20480, -10240), (-32768, 32767), (1000, 3)):
            for n in range(0, 65536, 1024): yield "%s %s : %s" % (name, "i16/256" if name == "clarke_park" else "i16/2048", " ".join("%d,%d,%d" % (a, b, th) for th in range(n, n + 1024)))

def chance(r, n):
    """random calls of the real types"""
    for _ in range(n):
        yield g_pid(r, r.choice(REAL), 30)
        yield g_lowpass(r, r.choice(REAL)[0], 12)
        yield g_rate(r, r.choice(REAL)[1], 12)
        yield g_table(r, 8)
        yield g_number(r); yield g_number(r)
        yield "circle_rest : " + " ".join("%d,%d" % (r.randint(0, 32767), r.randint(-32768, 32767)) for _ in range(8))
        k = r.randint(0, 65535)
        yield "isqrt : %d %d %d %d" % (k * k, max(k * k - 1, 0), k * k + 2 * k, r.randrange(2 ** 32))
        yield "svm i16/2048 bus=%s : %s" % (r.choice(("24", "12.6", "48", "7.4")), " ".join("%d,%d" % (r.randint(-32768, 32767), r.randint(-32768, 32767)) for _ in range(8)))
        t = r.choice(("i16/256", "i8/4"))
        for name in ("clarke_park", "inv_park"): yield "%s %s : %s" % (name, t, " ".join("%d,%d,%d" % (walk(r, t), walk(r, t), r.randrange(65536)) for _ in range(8)))
        yield "crc8 poly=0x%02X init=0x%02X : %s" % (r.randrange(256), r.choice((0, 255)), r.randbytes(r.randint(0, 40)).hex())
        yield "crc16_modbus : %s" % r.randbytes(r.randint(1, 60)).hex()
        for name in FLOATS: yield g_float(r, name)

def judge(lines, program, answer=ref.answer):
    """the second program over the calls of these lines"""
    with tempfile.TemporaryFile("w+") as f:
        for line in lines:
            for row in rows(line, answer(line)): f.write(row + "\n")
        f.seek(0)
        return subprocess.run([program, "cases"], stdin=f, capture_output=True, text=True)

def build(folder):
    out = os.path.join(folder, "library_attack")
    subprocess.run(["gcc", "-O2", "-ffp-contract=off", "-o", out, os.path.join(HERE, "library_attack.c"), "-lm"], check=True)
    return out

HAND = """# pid: the gains of a motor at 20 kHz; the first call, the clamp, the held integral, the way back
pid i16/256 i16/2048 50us kp=0.22 ki=600 kd=0 d_filter=0s limits=-10.5..=10.5 : 256,0 256,4 2560,0 2560,-2560 2560,-2560 0,13 0,13 zero 0,0
pid i16/32 u16/10000 1s kp=0.04 ki=0.002 kd=0 d_filter=0s limits=0..=1 : 1920,640 1920,640 1920,1900 1920,2000 1920,1920
pid i16/256 i16/10000 1ms kp=0.0008 ki=0.004 kd=0.00002 d_filter=2ms limits=-0.2..=0.2 : 0,0 0,100 0,200 0,200 0,200 0,200 5000,200 kd=0 0,200 kd=0.00002 0,300 0,300
pid i16/256 i16/10000 1ms kp=0.0008 ki=0.004 kd=0.00002 d_filter=0s limits=-0.2..=0.2 : 0,0 0,100 0,100 0,99 zero 0,5000 0,5000
pid i16/1 i16/1 1s kp=0 ki=3 kd=0 d_filter=0s limits=-10..=10 : 2,0 2,0 2,0 2,0 -1,0 -1,0 -9,0 -9,0
pid i16/1 i16/1 1s kp=0.1 ki=1 kd=0 d_filter=0s limits=-10..=10 : 9,0 9,0 9,0 -1,0 -30,0 -30,0 4,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=3 d_filter=1s limits=-10..=10 : 0,9 0,2 0,1 0,1 0,-9 0,-2 0,-1 0,0
pid i16/1 i16/1 1s kp=0.5 ki=0.5 kd=5 d_filter=0s limits=-20..=20 : 0,20 0,14 0,8 0,8 0,-20 0,-14 0,-8 0,-8
pid i16/1 i16/1 1s kp=0 ki=0.00002 kd=0 d_filter=0s limits=-5..=5 : 1,0 1,0 1,0 -1,0
pid i16/1 i16/1 1s kp=0.5 ki=0 kd=0 d_filter=0s limits=-5..=5 : 1,0 -1,0 3,0 -3,0 20,0 -20,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=2..=5 : 0,0 1,0 0,9 0,9
pid i16/1 i16/1 1s kp=-1 ki=-1 kd=0 d_filter=0s limits=-5..=5 : 1,0 1,0 9,0 9,0 0,1
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=5..=-5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=-1 kd=0 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=0.00001 kd=0 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-40000..=5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=0.2..=0.8 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=0.2..=1.2 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=0.2..=2.2 : 1,0 9,0 0,9
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-32768..=32767 : 32767,-32768 -32768,32767
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-32768.5..=0 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=0..=32768 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=5..=5 : 1,0
pid i16/1 i16/1 1s kp=-1 ki=0 kd=1 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=0 ki=1 kd=-1 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=0 ki=-1 kd=-1 d_filter=0s limits=-5..=5 : 1,0 0,1
pid i16/1 i16/1 1s kp=0 ki=0.0000152587890625 kd=0 d_filter=0s limits=-5..=5 : 1,0 1,0 -1,0
pid i16/1 i16/1 1s kp=0 ki=0.00001525878906 kd=0 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=-1ms limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1.0000000001 ki=1 kd=0 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1.123456789012345 ki=1 kd=0 d_filter=0s limits=-5..=5 : 1,0
pid i16/1 i16/1 1s kp=1 ki=1 kd=0.123456789 d_filter=0s limits=-5..=5 : 1,0
pid i32/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-5..=5 : 1,0 100000,-100000
pid i32/1 i16/1 1s kp=1 ki=1 kd=1 d_filter=0s limits=-5..=5 : 1,0
pid_within i16/256 i16/2048 50us kp=0.22 ki=600 kd=0 d_filter=0s limits=-10.5..=10.5 : 2560,0,30000 2560,0,3000 2560,0,3000 2560,0,1000 0,13,1000 0,13,-5 256,0,0 256,0,21504
pid_within i16/1 i16/1 1s kp=0 ki=2 kd=0 d_filter=0s limits=-50..=50 : 9,0,50 9,0,50 9,0,50 0,0,7 0,0,50 -9,0,50 -9,0,50 0,0,-3 0,0,50
pid_within i16/1 i16/1 1s kp=0 ki=1 kd=0 d_filter=0s limits=-100..=100 : 30,0,100 30,0,100 1,0,40 0,0,100 2,0,10 5,0,100
pid_within i16/256 i16/2048 50us kp=0.22 ki=6000 kd=0 d_filter=0s limits=-10.5..=10.5 : 1125,0,21504 1125,0,21504 1125,0,21504 0,0,900 0,0,21504
pid_within i16/1 i16/1 1s kp=0.5 ki=1 kd=0 d_filter=0s limits=-100..=100 : -30,0,100 -30,0,100 -30,0,100 -4,0,5 0,0,100 4,0,100
pid_within i5/1 i6/1 1s kp=0 ki=2 kd=1 d_filter=1s limits=-30..=30 : 9,0,31 9,0,31 1,0,0 0,0,31 0,3,31 0,3,31
pid_within i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-50..=50 : 20,0,50 20,0,50 1,0,10 0,0,50 -20,0,50 -20,0,50 -20,0,50 -1,0,5 0,0,50
pid_within i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=1..=5 : 1,0,3
pid_within i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=-5..=-1 : 1,0,3
pid_within i16/1 i16/1 1s kp=1 ki=1 kd=0 d_filter=0s limits=0..=5 : 1,0,3 0,1,3
# lowpass: the first call, the last step of the way, no filter at all
lowpass i16/256 1ms tau=5ms : 0 256 256 256 zero 256 -256 -256
lowpass i16/1 1ms tau=2s : 0 1 1 1 1 1 1 1 1
lowpass i16/1 1ms tau=60s : 0 1 1 1 -1 -1 -1
lowpass i16/1 1ms tau=0s : 5 -7 32767 -32768
lowpass i16/1 1ms tau=-1ms : 5
lowpass i32/1 1ms tau=5ms : 5
# rate_limit: less than a step in a period, a goal nearer than a step, a rate too small to count
rate_limit i16/256 50us up=50 down=100 : 2560 2560 2560 2560 0 0 0 0
rate_limit i16/32 20ms up=0.1 down=0.1 : 320 320 320 320 320 320 320 320 320 320 320 320 320 320 320 320 320 0 0
rate_limit i16/1 1s up=40 down=40 : 100 100 100 100 -100 -100 -100 -100 -100
rate_limit i16/1 1s up=0.00001 down=1 : 5
rate_limit i16/1 1s up=1 down=0 : 5
rate_limit i16/1 1s up=0.000030517578125 down=1 : 5 5 5
rate_limit i16/1 1s up=0.0000305175781 down=1 : 5
rate_limit i16/1 1s up=-1 down=1 : 5
rate_limit i32/1 1s up=1 down=1 : 5
circle_rest : 21504,0 21504,21503 21504,21504 21504,21505 21504,-20000 5,3 5,4 0,0 0,1 1,0
isqrt : 0 1 2 3 4 8 9 10 4294836225 4294836224 4294967295
# the third harmonic and the edge of the circle: 24 V make 13.86 V between the axes
svm i16/2048 bus=24 : 0,0 21504,0 0,21504 28377,0 0,28377 32767,32767 -21504,0 0,-21504 10000,-3000
clarke_park i16/256 : 10240,-5120,0 10240,-5120,16384 10240,-5120,32768 10240,-5120,49152 32767,32767,0 32767,32767,49152 -32768,-32768,0 0,8868,16384
inv_park i16/2048 : 0,20000,0 0,20000,16384 6144,8192,8192 32767,32767,8192 -32768,-32768,8192 6144,8192,65535
sin_turn : 0 1 8192 16384 24576 32767 32768 49152 65535
cos_turn : 0 1 8192 16384 24576 32767 32768 49152 65535
# interp: the ends, the points, a half, a last piece that is shorter, a column that falls
interp xs=0,10,20,23 ys=0,100,150,160 : 0 5 9 10 11 20 21 22 23 24 -1
interp xs=0,2 ys=0,1 : 0 1 2
interp xs=0,2 ys=0,-1 : 0 1 2
interp xs=0,2 ys=1,0 : 0 1 2
interp xs=89875,101325 ys=1000,0 : 89875 95600 101324 101325 101326
interp xs=0,10,10,23 ys=0,100,150,160 : 5
interp xs=0,10,20 ys=0,100 : 5
interp xs=7 ys=7 : 7
interp xs=0,10,5 ys=0,100,150 : 5
interp xs=0,10 ys=0,100,150 : 5
crc8 poly=0x31 init=0xFF : 313233343536373839
crc8 poly=0xD5 init=0 : 313233343536373839
crc8 poly=0x31 init=0xFF : beef
crc16_modbus : 313233343536373839
crc16_modbus : 010300000001
number u16/1 : "1200"
number u16/1 : "65535"
number u16/1 : "65536"
number u16/1 : "-1"
number u16/1 : "-0"
number i16/1 : "-32768"
number i16/1 : "+5"
number i16/1 : "1.5"
number u16/1024 : "0.25"
number u16/1024 : "0.1"
number i16/256 : "-0.001953125"
number i16/256 : "-0.5"
number i16/256 : "-0.25"
number i16/256 : "-0.999"
number i16/256 : "-12.75"
number i16/256 : "-7.3"
number u8/10 : "12.36"
number u8/10 : "0.05"
number u16/1024 : "3.14159"
number i32/4096 : "2.7182818"
number i16/256 : "-0.00195312"
number u16/1024 : ".5"
number u16/1024 : "5."
number u16/1 : ""
number u16/1 : "-"
number u16/1 : "12a"
number u16/1 : " 12"
number u16/1 : "12 "
number u16/1 : "0x10"
number u16/1 : "1-2"
number u16/1 : "7,5"
number u16/1024 : "1.2.3"
number i16/1 : "--5"
number u16/1 : "0000000000012"
number u16/1024 : "0.00000000001"
number i32/1 : "9999999999"
number i32/1 : "2147483647"
# atan2: the seam, the axes, the diagonals; a quaternion after a turn and at pitch 90 degrees
atan2 : 0,-1 1e-30,-1 -1e-30,-1 0,1 1,0 -1,0 0,0 1,1 1,-1 -1,-1 -1,1 3e38,-3e38 1e-45,1e-45
sin : 0 0.785398185 1.57079637 3.14159274 -3.14159274 100 -100 1e-20
cos : 0 0.785398185 1.57079637 3.14159274 -3.14159274 100 -100 1e-20
sqrt : 0 1 2 3 1e-45 3.40282347e+38
turn 1ms : 1,0,0,0;0,0,0 1,0,0,0;35,0,0 1,0,0,0;0,-35,250 0.70710678,0,0.70710678,0;1,2,3
join : 1,0,0,0;0.6,0.8,0,0 0.70710678,0.70710678,0,0;0.70710678,0,0.70710678,0
inverse : 0.6,0.8,0,0
rotate : 0.70710678,0,0,0.70710678;1,0,0 0.70710678,0,0,0.70710678;0,0,1 0,1,0,0;1,2,3
angles : 1,0,0,0 0.70710678,0,0.70710678,0 0.965925813,0.258819044,0,0 0.923879504,0,0,-0.382683426
direction : 3,4,0;1 0,0.1,0;1 0,0,0;0 0,0,-9.81;5
add : 1,2,3;4,5,6
scale : 0.6,0.8,0;2
dot : 3,4,0;0.6,0.8,0
cross : 3,4,0;0,0,1 0,0,1;1,0,0
length : 3,4,12 0,0,0"""

def vectors():
    r = random.Random(21)
    yield from HAND.split("\n")
    yield "# random lines of the same kinds"
    for n in range(26):
        yield g_pid(r, REAL[n % 4], 8)
        yield g_pid(r, SMALL[n % 4], 10)
        yield g_lowpass(r, (REAL + SMALL)[n % 8][0], 8)
        yield g_rate(r, (REAL + SMALL)[n % 8][1], 8)
        yield g_table(r, 6)
        yield g_number(r); yield g_number(r)
        yield "circle_rest : " + " ".join("%d,%d" % (r.randint(0, 32767), r.randint(-32768, 32767)) for _ in range(4))
        for name in ("clarke_park", "inv_park"): yield "%s i16/256 : %s" % (name, " ".join("%d,%d,%d" % (walk(r, "i16/2048"), walk(r, "i16/2048"), r.randrange(65536)) for _ in range(4)))
        yield "svm i16/2048 bus=%s : %s" % (r.choice(("24", "12.6")), " ".join("%d,%d" % (r.randint(-32768, 32767), r.randint(-32768, 32767)) for _ in range(4)))
        for k in range(3): yield g_float(r, FLOATS[(3 * n + k) % len(FLOATS)])
        yield g_float(r, ("direction", "add", "scale", "turn", "rotate", "atan2")[n % 6])
    for n in range(4): yield "crc8 poly=0xD5 init=0 : %s" % r.randbytes(8 + n).hex(); yield "crc16_modbus : %s" % r.randbytes(8 + n).hex()

def main(args):
    if args[:1] == ["--vectors"]:
        for line in vectors(): print(line if line.startswith("#") else "%s => %s" % (line, ref.answer(line)))
        return 0
    with tempfile.TemporaryDirectory() as folder:
        program = build(folder)
        if args[:1] == ["--floats"]: return max(subprocess.run([program, "floats", args[1], str(k)]).returncode for k in range(int(args[1])))
        wrong = 0
        for name, lines in (("small", small(random.Random(1))), ("angles", angles(None)), ("random", chance(random.Random(2), 2500))):
            if args and name not in args: continue
            p = judge(lines, program)
            print("%s: %s" % (name, p.stdout.strip()), flush=True)
            wrong += p.returncode
        for run in (["promises", "7", "100000"], ["floats", "101", "0"]) if not args or "long" in args else ():
            p = subprocess.run([program, *run], capture_output=True, text=True)
            print(p.stdout.strip(), flush=True)
            wrong += p.returncode
        return wrong > 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
