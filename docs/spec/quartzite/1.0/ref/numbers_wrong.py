#!/usr/bin/env python3
"""Wrong versions of number_law.py and floats.py, one plausible mistake each: the attack has to see every one of them, and at least five vectors
have to change. One marked `answers` does no harm: a range is wider than it had to be, or more is refused. usage: python3 -I numbers_wrong.py [first] [last]       (numbers_attack and floats_attack have to be compiled)"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
N, F, L = "number_law.py", "floats.py", "lines.py"
WRONG = [
    ("the finer step of the two instead of the common one", N, "return Q(gcd(p.numerator, q.numerator), p.denominator * q.denominator // gcd(p.denominator, q.denominator)) if p and q else p or q", "return min(p, q) if p and q else p or q"),
    ("a common step finer than needed", N, "p.denominator * q.denominator // gcd(p.denominator, q.denominator)) if", "p.denominator * q.denominator) if"),
    ("raw counts are added without scaling", N, "f = x.unit / u if x.unit else Q(1)", "f = Q(1)"),
    ("a difference has the range of a sum", N, '"-": operator.sub, "*"', '"-": lambda a, b: a - b if isinstance(a, int) else a + b, "*"'),
    ("a product looks at two corners only", N, "c = [f(*e) for e in every(*((x.lo, x.hi) for x in xs))]", "c = [f(*(x.lo for x in xs)), f(*(x.hi for x in xs))]"),
    ("x * x has the range of x * y", N, "return square(x, op) if twice(n) else", "return"),
    ("a square starts at zero", N, "c = [x.lo ** 2, x.hi ** 2] + [x.nz ** 2] * (x.lo <= 0 <= x.hi)", "c = [x.lo ** 2, x.hi ** 2, 0]"),
    ("minus keeps the range", N, 'if op == "neg": return product(x, const(Q(-1)), op)', 'if op == "neg": return Num(x.lo, x.hi, x.unit, lambda v: -x.at(v), kind=x.kind, pct=x.pct) if x.how == "step" else product(x, const(Q(-1)), op)'),
    ("abs of the smallest value stays in the type", N, "least, most = sorted(abs(z) for z in (operand(x, op).lo, x.hi))", "least, most = sorted(abs(z) for z in (max(operand(x, op).lo, -x.hi), x.hi))"),
    ("a divisor that may be zero is accepted", N, "return x.nz if x.lo <= 0 <= x.hi else", "return x.nz or int(x.lo < x.hi) if x.lo <= 0 <= x.hi else"),
    ("a quotient ends at the ends of the divisor", N, "for b in {y.lo, y.hi, -gap(y), gap(y)} if y.lo <= b <= y.hi]", "for b in {y.lo, y.hi} if b]"),
    ("the count next to zero is one after scaling", N, "near=x.near, nz=x.nz * f))", "near=x.near, nz=x.nz and 1))"),
    ("a quotient is cut before the next factor", N, 'if p.how == "over": return divide(product(p.over[0], q, op), p.over[1], op)', 'if p.how == "over": r = divide(product(p.over[0], q, op), p.over[1], op); r.at = lambda v: floor(p.at(v)) * q.at(v); return r'),
    ("nearest, a tie goes up", N, 'if v >= 0 else -floor(Q(1, 2) - v), ".floor"', 'if True else 0, ".floor"'),
    ("nearest, a tie goes to the even number", N, '".round": lambda v: floor(v + Q(1, 2)) if v >= 0 else -floor(Q(1, 2) - v)', '".round": round'),
    ("floor of a negative number goes to zero", N, '".floor": floor, ".ceil"', '".floor": lambda v: floor(v) if v >= 0 else ceil(v), ".ceil"'),
    ("/_ goes to zero", N, 'WHOLE = {"/_": floor,', 'WHOLE = {"/_": lambda v: floor(v) if v >= 0 else ceil(v),'),
    ("% has the sign of the left side", N, "lambda v: p.at(v) % q.at(v), p.unit", "lambda v: abs(p.at(v)) % q.at(v) * (1 if p.at(v) >= 0 else -1), p.unit"),
    ("% reaches its divisor", N, "lo, hi, f, u, k = 0, min(q.hi - 1, p.hi if p.lo >= 0 else q.hi - 1)", "lo, hi, f, u, k = 0, min(q.lo - 1, p.hi if p.lo >= 0 else q.lo - 1)"),
    ("wrap goes round one step too late", N, "t.lo + (k - t.lo) % (t.hi - t.lo + 1)", "t.lo + (k - t.lo) % (t.hi - t.lo + 2)"),
    ("wrap goes round from zero", N, "t.lo + (k - t.lo) % (t.hi - t.lo + 1)", "k % (t.hi - t.lo + 1)"),
    ("a store drops what is finer than the step", N, "if not r and (x.how == \"over\"", "if op == \".to\" and not r and (x.how == \"over\""),
    ("a store checks the upper end only", N, "    if lo < t.lo or hi > t.hi:\n        if not w", "    if hi > t.hi:\n        if not w"),
    ("a place takes one count more than its range", N, "    if lo < t.lo or hi > t.hi:\n        if not w", "    if lo < t.lo or hi > t.hi + 1:\n        if not w"),
    ("a comparison rounds its threshold down", N, 'ceil(t) if op in ("<", ">=") else floor(t)', "floor(t)"),
    ("a comparison rounds its threshold to nearest", N, 'ceil(t) if op in ("<", ">=") else floor(t)', "floor(t + Q(1, 2))"),
    ("a negative factor keeps the direction", N, "FLIP[op] if p < 0 else op", "op"),
    ("a constant on the left keeps the direction", N, 'if x.how == "const": op, m, y = FLIP[op], n, x', 'if x.how == "const": op, m, y = op, n, x'),
    ("a comparison is decided one count too early", N, "got = {TRUTH[op](a, b) for a in (x.lo, x.hi)", "got = {TRUTH[op](a, b) for a in (x.lo, x.hi - (x.hi > x.lo + 1))"),
    ("an equality with a number between two counts takes the lower one", N, '        if op in ("==", "!=") and not step: return lambda v: op == "!=", None, op == "!="\n', ""),
    ("a test makes a comparison inside it refused", N, "if n.never and not named(n) and (False in known or all(known)):", "if not named(n) and (False in known or all(known)):"),
    ("volts and amperes add up", N, 'if x.kind != y.kind: raise No("R25201" if any(bare)', 'if x.kind != y.kind and any(bare): raise No("R25201" if any(bare)'),
    ("a word of 32 bits holds an unsigned count as signed", L, '("u32", 0, 2 ** 32 - 1), ("i64"', '("u32", 0, 2 ** 31 - 1), ("i64"'),
    ("a count of 65 bits is accepted", L, '("u64", 0, 2 ** 64 - 1)]', '("u64", 0, 2 ** 65 - 1)]'),
    ("the sides of a sum may need more than 64 bits", N, 'if any(z.how == "step" for z in xs): fits(out[-1], node.text)', "pass"),
    ("the count that .to divides may need more than 64 bits", N, 'fits(Num(z.lo * m, z.hi * m), "%s, times %d" % (op, m))', "pass"),
    ("a branch has the range of the first value", N, "fits(Num(min(p.lo, q.lo), max(p.hi, q.hi), p.unit, lambda v: (p if c(v) else q)", "fits(Num(p.lo, p.hi, p.unit, lambda v: (p if c(v) else q)"),
    ("clamp with crossed ends is accepted", N, 'if op == "clamp" and c[1].hi > c[2].lo:', 'if op == "clamp" and c[1].lo > c[2].hi:'),
    ("saturating to what a test has proved", N, "        t = own(x, op)\n        p, q = (x, y)", "        t = own(x, op) and Num(x.lo, x.hi, x.unit, kind=x.kind, pct=x.pct)\n        p, q = (x, y)"),
    ("the bits of a value are those of its range", N, "    return t.hi.bit_length()\n", "    return int(x.hi).bit_length()\n"),
    ("x >> n of a negative number goes to zero", N, 'def least(t):', 'DO[">>"] = lambda a, b: a >> min(b, 99) if a >= 0 else -(-a >> min(b, 99))\n\ndef least(t):'),
    ("| reaches the greater end only", N, '"|": (max(p.lo, q.lo), top)', '"|": (max(p.lo, q.lo), max(p.hi, q.hi))'),
    ("a root is taken to 20 bits", N, ".bit_length()) // 2 - 400)", ".bit_length()) // 2 - 20)"),
    ("f32: a tie goes away from zero", F, "n += (a / unit - n, n % 2) > (Q(1, 2), 0)", "n += a / unit - n >= Q(1, 2)"),
    ("f32: cut instead of nearest", F, "    n += (a / unit - n, n % 2) > (Q(1, 2), 0)\n", ""),
    ("f32: small results become zero", F, "return min(n * unit, INF) * (1 if v > 0 else -1)", "return min(n * unit, INF) * (1 if v > 0 else -1) if n * unit >= Q(2) ** -126 else Q(0)"),
    ("f32: small numbers keep 24 bits", F, "unit = Q(2) ** (max(e, -126) - 23)", "unit = Q(2) ** (e - 23)"),
    ("f32: the range is rounded outward", F, "    c = [f(*e) for e in corners or every(*((x.lo, x.hi) for x in xs))]\n", "    c = [f(*e) for e in corners or every(*((x.lo, x.hi) for x in xs))]\n    c += [near(z * (1 + s * Q(1, 2 ** 23))) for z in (min(c), max(c)) for s in (-1, 1)]\n"),
    ("f32: a product looks at two corners only", F, "for b, c in zip(p.kind, q.kind)))\n    if op in (\"+|\"", "for b, c in zip(p.kind, q.kind)), [(p.lo, q.lo), (p.hi, q.hi)])\n    if op in (\"+|\""),
    ("f32: x * x has the range of x * y", F, "if whole.twice(n):", "if False:"),
    ("f32: the greatest number is already too great", F, "return min(n * unit, INF) * (1 if v > 0 else -1)", "return (INF if n * unit >= MAX else n * unit) * (1 if v > 0 else -1)"),
    ("f32: a sum has the range of its first corner", F, "    return Num(min(c), max(c), unit, lambda v: f(*(x.at(v) for x in xs)),", "    return Num(c[0], c[-1], unit, lambda v: f(*(x.at(v) for x in xs)),"),
    ("f32: a divisor that may be zero is accepted", F, "if op == \"/\" and q.lo <= 0 <= q.hi: raise", "if op == \"/\" and q.lo == q.hi == 0: raise"),
    ("f32: what is too great becomes the greatest", F, "return min(n * unit, INF) * (1 if v > 0 else -1)", "return min(n * unit, MAX) * (1 if v > 0 else -1)"),
    ("f32: a constant is exact beside it", F, "            v = whole.told(lambda z: near(z / (u or 1)), x, op)\n", "            v = x.lo * x.unit / (u or 1)\n"),
    ("f32: every whole number is an f32", F, "(x.how == \"over\" or any(near(k * s) != k * s for k in (x.lo, min(x.lo + 1, x.hi), max(x.hi - 1, x.lo), x.hi)))", "x.how == \"over\""),
    ("f32: a conversion rounds the value first", F, "else lambda v: whole.ROUND[r](v * s)", "else lambda v: whole.ROUND[r](near(v * s))"),
    ("f32: a root of a negative number is accepted", F, 'if operand(x, op).lo < 0 or any(', 'if operand(x, op).hi < 0 or any('),
    ("a plain number is a percentage", N, "    if x.kind == PLAIN and (x.pct > 0) != (y.pct > 0): ", "    if False: "),
    ("a percentage is a plain number, but no plain number is one", N, "    if x.kind == PLAIN and (x.pct > 0) != (y.pct > 0): ", "    if x.kind == PLAIN and x.pct < 1 <= y.pct: "),
    ("a number times a percentage is a plain number", N, "return p[0] + p[1] if op != \"/\" else p[0] - p[1]", "return min(p) if op != \"/\" else p[0] - p[1]"),
    ("a catch takes a panic too", N, "    if str(stop) == \"panic\": raise stop\n", ""),
    ("nothing times 0 is left of a panic", N, "    if late and op not in (\"if\", \"catch\", \"and\", \"or\"): r.at", "    if False: r.at"),
    ("the quotient of two percentages is a percentage", N, 'if op != "/" else p[0] - p[1]', 'if op != "/" else p[0]'),
    ("the sign % is lost beside a unit", N, "r.pct = percent(op, a)\n    return r", "r.pct = percent(op, a) if r.kind == PLAIN else 0\n    return r"),
    ("the digits of a root decide everything", N, "    if a != b: raise", "    if False: raise"),
    ("a bit operator takes a number of any size", N, "    return fits(r, op)\n\n# ---- what an operator makes", "    return r\n\n# ---- what an operator makes"),
    # what somebody writes who thinks in C
    ("f32: nearest is a half added in f32, then cut", F, "else lambda v: whole.ROUND[r](v * s)", "else lambda v: whole.ROUND[\".trunc\"](near(v * s + (Q(1, 2) if v >= 0 else Q(-1, 2)))) if r == \".round\" else whole.ROUND[r](v * s)"),
    ("f32: x / 3 is x * (1 / 3)", F, "        (p, q), sign = take(a, op), 1 if op == \"*\" else -1\n", "        (p, q), sign = take(a, op), 1 if op == \"*\" else -1\n        if op == \"/\" and y.how == \"const\" and q.lo: return ends(lambda b, c: near(b * near(1 / c)), [p, q], p.unit / q.unit, tuple(b - c for b, c in zip(p.kind, q.kind)))\n"),
    ("a whole number becomes an f32 by way of a double", F, "    v, p, q = near(v), near", "    v, p, q = near(Q(float(v))), near"),
    ("a count and its step become an f32 in one rounding", F, "if x.how in (\"const\", \"over\") else times(v, s))", "if x.how in (\"const\", \"over\", \"step\") else times(v, s))"),
    ("+% computes in 64 bits, then goes round", N, "        if w in (\".sat\", \".wrap\"): return min(", "        if w == \".wrap\" and op != \".to\": k = (k + 2 ** 63) % 2 ** 64 - 2 ** 63\n        if w in (\".sat\", \".wrap\"): return min("),
    ("+| computes in 64 bits, then stops at the end", N, "        if w in (\".sat\", \".wrap\"): return min(", "        if w == \".sat\" and op != \".to\": k = (k + 2 ** 63) % 2 ** 64 - 2 ** 63\n        if w in (\".sat\", \".wrap\"): return min("),
    ("two numbers of 64 bits are compared with their signs", N, "    return lambda v: TRUTH[op](x.at(v), y.at(v)), say, None if x.how", "    return lambda v: TRUTH[op](*((int(z) + 2 ** 63) % 2 ** 64 - 2 ** 63 for z in (x.at(v), y.at(v)))), say, None if x.how"),
    ("two numbers of 32 bits are compared with their signs", N, "    return lambda v: TRUTH[op](x.at(v), y.at(v)), say, None if x.how", "    return lambda v: TRUTH[op](*((int(z) + 2 ** 31) % 2 ** 32 - 2 ** 31 if max(x.hi, y.hi) < 2 ** 32 else z for z in (x.at(v), y.at(v)))), say, None if x.how"),
    ("a % b goes up to b - 1, however small a is", N, "min(q.hi - 1, p.hi if p.lo >= 0 else q.hi - 1)", "q.hi - 1"),
    ("the count that divides may have more than 64 bits", N, "    for z, m in ((a, f.numerator), (b, f.denominator)): fits(", "    for z, m in ((a, f.numerator),): fits("),
    ("| and ^ reach what the types have", N, "top, w = 2 ** max(p.hi, q.hi).bit_length() - 1, []", "top, w = 2 ** max(z.type.hi if z.type and not z.type.lo and z.how == \"step\" else r.hi for z, r in ((x, p), (y, q))).bit_length() - 1, []", "answers"),
    ("*| may compute with more than 64 bits", N, "op, held=op == \"*|\")", "op, held=False)"),
    ("a minus sign forgets that a number is not zero", N, "    r.nz = gap(x) * gap(y)  ", "    r.nz = 0 if y.how == \"const\" and y.lo * y.unit == -1 else gap(x) * gap(y)  "),
    ("abs forgets that a number is not zero", N, "        return fits(Num(x.nz if x.lo <= 0 <= x.hi else least, most, x.unit, lambda v: abs(", "        return fits(Num(0 if x.lo <= 0 <= x.hi else least, most, x.unit, lambda v: abs("),
    ("a number of one value needs whole steps too", N, "s.denominator != 1 and (x.lo != x.hi or (x.lo * s).denominator != 1)", "s.denominator != 1", "answers"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    vectors = {N: ["numbers.txt"], F: ["floats.txt"], L: ["numbers.txt"]}
    for k, (name, file, old, new, *mark) in enumerate(WRONG):
        if not first <= k <= last: continue
        source = open(os.path.join(HERE, file)).read()
        assert source.count(old) == 1, (name, source.count(old))
        work = os.path.join(HERE, "wrong_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in (N, F, L): open(os.path.join(work, f), "w").write(open(os.path.join(HERE, f)).read())
        open(os.path.join(work, file), "w").write(source.replace(old, new))
        judge = [sys.executable, "-I", os.path.join(work, F if file == F else N), "--check"]
        differ = sum(int(re.search(r"(\d+) differ", subprocess.run(judge + [os.path.join(HERE, v)], capture_output=True, text=True).stdout or "0 differ")[1]) for v in vectors[file])
        if file == F: attack = ["floats_attack.py", str(500 + k), "2000", os.path.join(work, F)]
        else: attack = ["numbers_attack.py", str(500 + k), "3000", "1500", os.path.join(work, N)]
        got = subprocess.run([sys.executable, "-I", os.path.join(HERE, attack[0])] + attack[1:], capture_output=True, text=True)
        seen = re.search(r"wrong (\d+)", got.stdout)
        seen = int(seen[1]) if seen else -1
        blind += seen < 1 and not mark or differ < 5
        print("%-62s attack %s, vectors %d%s" % (name, seen if seen >= 0 else "stopped: " + got.stderr.strip().splitlines()[-1][:80], differ, "" if differ >= 5 and (seen > 0 or mark) else "   <<<"), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
