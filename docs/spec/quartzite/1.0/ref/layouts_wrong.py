#!/usr/bin/env python3
"""Wrong versions of layouts.py, one plausible mistake each: the attack has to see every one, and at least five answers of layouts.txt have to change.
A version marked `answers` changes only which lines are refused, or what the attack does not ask.
usage: python3 -I layouts_wrong.py [first] [last]"""
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WRONG = [
    ("the first field of a word has the highest bits", ("out |= bits(v[k], f) << at", "out |= bits(v[k], f) << t.bits - at - width(f)"), ("of_bits(n >> at & 2 ** width(f) - 1, f)", "of_bits(n >> t.bits - at - width(f) & 2 ** width(f) - 1, f)")),
    ("a free place of a word is written as 1", ("        if k != \"_\": out |= bits(v[k], f) << at\n", "        out |= (bits(v[k], f) if k != \"_\" else 2 ** width(f) - 1) << at\n")),
    ("a free place of a word has to be 0 when it is read", ("    for k, f in t.fields:\n        if k != \"_\": out[k] = of_bits(", "    for k, f in t.fields:\n        if k == \"_\" and n >> at & 2 ** width(f) - 1: raise Bad()\n        if k != \"_\": out[k] = of_bits(")),
    ("a number is read without its sign", ("v = n - 2 ** t.bits if t.num.lo < 0 and n >> (t.bits - 1) else n", "v = n")),
    ("`be` has the low byte first", ("order=\"big\" if (m[1] or m[3]) == \"be\" else \"little\"", "order=\"little\" if (m[1] or m[3]) == \"be\" else \"big\"")),
    ("a number that no member has is the first member", ("        if name is None: raise Bad()\n        return name", "        return name or next(iter(t.members))")),
    ("every byte but 0 is true", ("    if t.sort == \"bool\" and b[0] > 1: raise Bad()\n", "    if t.sort == \"bool\": return b[0] > 0\n")),
    ("a number outside its range is read as it is", ("        if not t.num.lo <= v <= t.num.hi: raise Bad()\n", "")),
    ("the fields in RAM have no gaps", ("at, most = -(-at // align) * align + size, max(most, align)", "at, most = at + size, max(most, align)")),
    ("a layout in RAM ends with its last field", ("        return -(-at // most) * most, most\n", "        return at, most\n")),
    ("a number of 24 bits has three bytes in RAM", ("size = next(s for s in (1, 2, 4, 8) if need <= 8 * s)", "size = next(s for s in (1, 2, 3, 4, 8) if need <= 8 * s)")),
    ("a number with an order of bytes is aligned", ("    if t.sort == \"wire\": return places(t), 1\n", "    if t.sort == \"wire\": return ram(t.of)\n")),
    ("a layout is aligned to four bytes", ("        at, most = 0, 1\n", "        at, most = 0, 4\n")),
    ("bytes with a `bool` are a value in any case", ("    if t.sort == \"bool\": return False\n    return certain", "    return certain")),
    ("an enum with fewer members than numbers takes every number", ("    if t.sort == \"enum\": return sum(lo <= v <= hi for v in t.members.values()) == hi - lo + 1\n", "    if t.sort == \"enum\": return True\n")),
    ("the ends of a range decide for each field", ("takes(f, a, n - 1) and takes(f, 0, b))", "takes(f, b, a))")),
    ("a long range is taken for a short one", ("if (hi >> at) - (lo >> at) >= n - 1 else", "if False else")),
    ("the length itself is an index", ("        if x[0] < 0 or above(x, full) >= 0:", "        if x[0] < 0 or above(x, full) > 0:")),
    ("a part ends one place too late", ("above(y, full) > 0 or above(x, y) > 0", "above(y, full) > 1 or above(x, y) > 0")),
    ("the ends of a part may be turned", (" or above(x, y) > 0: raise", ": raise")),
    ("an index may be negative", ("        if x[0] < 0 or above(x, full)", "        if above(x, full)")),
    ("a counter stays two below its end", ("out.append(x[3] + below[1] - 1 - y[3])", "out.append(x[3] + below[1] - 2 - y[3])")),
    ("the counter of one slice is an index of every slice", ("y[2] == (below[0], 1)", "y[2] and y[2][1] == 1")),
    ("`2 * i` and `i` count as one name", ("if x[2] and x[2] == y[2]: out", "if x[2] and y[2] and x[2][0] == y[2][0]: out")),
    ("`..=` leaves its end out", ("end(m[3], 1 if m[2] else 0)", "end(m[3])")),
    ("a part has the greatest length that it can have", ("length = -above(x, y) if -above(x, y) == above(y, x) else 0", "length = above(y, x)")),
    ("a counter that ends at `s.len - 1` counts to the end", ("m[6] + \"_len\", -int(m[7] or 0)", "m[6] + \"_len\", 0"), "answers"),
    ("members count from 1", ("        at, members = 0, {}\n", "        at, members = 1, {}\n"), "answers"),
    ("a member without a number has its place in the list", ("members[k], at = at, at + 1", "members[k], at = at, len(members) + 1"), "answers"),
    ("two members with one number are taken", ("            if at in members.values(): raise No(", "            if False: raise No("), "answers"),
    ("a member may be wider than its enum", ("        if need > (w or 64): raise", "        if False: raise"), "answers"),
    ("a field that is missing is zero", ("    if missing: raise No(\"Q25522\", \"`%s` is missing\" % missing[0])\n    return {k: value(given[k], f, items)", "    return {k: value(given.get(k, \".zero\"), f, items)"), "answers"),
    ("a word may have fewer bits than its fields leave", ("        if sum(widths) != w: raise", "        if sum(widths) > w: raise"), "answers"),
    ("a slice may be longer than the layout", ("        if len(b) != n: return ERROR[1]\n", "        if len(b) < n: return ERROR[1]\n        b = b[:n]\n"), "answers"),
    ("a value out of an array is always plain", ("plain = m[1] == \"bytes\" and certain(t)", "plain = m[1] == \"bytes\""), "answers"),
    ("a number becomes an enum or a word without a word", ("        if not m[3] and not takes(t, x.lo, x.hi): raise No(", "        if False: raise No("), "answers"),
    ("a step of a scale is a point of it", ("lines.show(t.num.unit) + lines.kind_name(t.num.kind)      # a distance, also on a scale", "show(1, t)"), "answers"),
    ("the greatest value of a type is one step too great", ("t.num.lo if m[2] == \"lo\" else t.num.hi, t)", "t.num.lo if m[2] == \"lo\" else t.num.hi + 1, t)"), "answers"),
    ("a percentage has as many bits as its range needs", ("bits = getattr(n, \"width\", 0) or w ", "bits = w or getattr(n, \"width\", 0) or None ")),
    ("the native order of bytes is taken where none is written", ("    if width(t) != 8: raise No(", "    if False: raise No("), "answers"),
]


def main():
    first, last, blind = int(sys.argv[1]) if len(sys.argv) > 1 else 0, int(sys.argv[2]) if len(sys.argv) > 2 else len(WRONG) - 1, 0
    for k, (name, *change) in enumerate(WRONG):
        if not first <= k <= last: continue
        mark = [c for c in change if isinstance(c, str)]
        work = os.path.join(HERE, "wrong_layouts_%d" % os.getpid())
        os.makedirs(work, exist_ok=True)
        for f in ("lines.py", "number_law.py", "floats.py", "quantities.py"): shutil.copy(os.path.join(HERE, f), work)
        source = open(os.path.join(HERE, "layouts.py")).read()
        for old, new in (c for c in change if not isinstance(c, str)):
            assert source.count(old) == 1, (name, source.count(old), old)
            source = source.replace(old, new)
        path = os.path.join(work, "layouts.py")
        open(path, "w").write(source)
        got = subprocess.run([sys.executable, "-I", path, "--check", os.path.join(HERE, "layouts.txt")], capture_output=True, text=True)
        differ, seen = int((re.search(r"(\d+) differ", got.stdout) or [0, 999])[1]), 0
        for mode, n in () if mark else (("structs", "160"), ("parts", "2500"), ("ranges", "3000")):
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "layouts_attack.py"), mode, str(500 + k), n, path], capture_output=True, text=True)
            seen += int((re.search(r"wrong (\d+)", got.stdout) or [0, 1 if got.stderr else 0])[1])
        bad = differ < 5 or seen < 1 and not mark
        blind += bad
        print("%2d %-62s attack %s, answers %s%s" % (k, name, "not asked" if mark else seen, differ if differ < 999 else "stopped", "   <<<" if bad else ""), flush=True)
        shutil.rmtree(work)
    print("%d wrong versions, %d not seen" % (min(last, len(WRONG) - 1) - first + 1, blind))


main()
