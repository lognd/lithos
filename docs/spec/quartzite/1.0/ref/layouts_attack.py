#!/usr/bin/env python3
"""Second program for chapter 5: a C compiler. It writes random layouts as structs of C, words as bit fields, and the order of bytes with the attribute
scalar_storage_order of GCC, fills them with random values and compares: the bytes, the values that bytes give, the numbers of words, the sizes in RAM.
Parts of arrays are tried with every value of the names.
Which ranges of numbers a word or an enum takes is asked for each number of the range.
usage: python3 -I layouts_attack.py structs <seed> <layouts> [a wrong version of layouts.py]       parts <seed> <n> [..]       ranges <seed> <n> [..]"""
import importlib.util
import os
import random
import subprocess
import sys
import tempfile
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


class Make:
    """random items: as quartzite, and as what C has to know: a tree of (sort, ..)"""
    def __init__(self, r):
        self.r, self.items, self.trees, self.count = r, [], {}, 0

    def name(self, letter):
        self.count += 1
        return "%s%d" % (letter, self.count)

    def enum(self, bits=None):
        r, n = self.r, self.name("E")
        bits = bits or r.choice([1, 2, 2, 3, 4])
        numbers = sorted(r.sample(range(2 ** min(bits, 6)), r.randrange(1, 2 ** min(bits, 3) + 1)))
        self.items.append("enum %s: u%d { %s }" % (n, bits, ", ".join("m%d = %d" % (v, v) for v in numbers)))
        return n, ("enum", bits, numbers)

    def number(self, sizes):
        r, bits = self.r, self.r.choice(sizes)
        signed = r.random() < .4 and bits > 1
        lo, hi = (-2 ** (bits - 1), 2 ** (bits - 1) - 1) if signed else (0, 2 ** bits - 1)
        text = "%s%d" % ("i" if signed else "u", bits)
        if text in ("u8", "u16") and r.random() < .3:                # a type with fewer values than its bits have
            hi = r.choice([r.randrange(1, hi), 2 ** r.randrange(1, bits) - 1])
            text = "pct<u8, 0%%..=%d%%>" % hi if bits == 8 else "pct<u16, 0%%..=%d.%02d%%>" % divmod(hi, 100)
        return text, ("number", bits, lo, hi)

    def word(self, bits):
        """a word with fields that fill it"""
        r, n, left, fields, tree = self.r, self.name("W"), bits, [], []
        while left:
            k = r.random()
            if k < .2: t, f, w = "bool", ("bool",), 1
            elif k < .4 and left >= 1:
                e, f = self.enum(r.randrange(1, min(left, 5) + 1))
                t, w = e, f[1]
            else:
                w = r.randrange(1, left + 1)
                t, f = self.number([w])
            free = r.random() < .15
            name = "_" if free else "f%d" % len(fields)
            if free: t, f = "u%d" % w, ("number", w, 0, 2 ** w - 1)
            fields.append("%s: %s" % (name, t)); tree.append((name, f)); left -= w
        self.items.append("layout %s: u%d { %s }" % (n, bits, ", ".join(fields)))
        return n, ("word", bits, tree)

    def wire(self):
        r = self.r
        order, bits = r.choice(["be", "le"]), r.choice([16, 16, 24, 32, 64])
        k = r.random()
        if k < .3: return "%s%d" % (order, bits), ("wire", order, ("number", bits, 0, 2 ** bits - 1))
        if k > .7: bits = r.choice([8, bits])
        if k < .75: t, f = self.number([bits])
        elif k < .9: t, f = self.word(bits)
        else: t, f = self.enum(16)
        return "%s<%s>" % (order, t), ("wire", order, f)

    def any(self, deep, ordered):
        """a type of a field; ordered: it says in which order its bytes lie"""
        r, k = self.r, self.r.random()
        if k < .12: return "bool", ("bool",)
        if k < .2: return self.enum(8)
        if k < .4: return self.number([8])
        if k < .6: return self.wire()
        if k < .7: return self.word(8)
        if k < .82:
            n, (t, f) = r.randrange(1, 4), self.any(deep, ordered)
            return ("[%d]%s" % (n, t), ("array", n, f)) if t[0] != "[" else (t, f)
        if k < .92 and deep: return self.layout(deep - 1, ordered)
        if ordered: return self.number([8])
        if r.random() < .2:
            t, f = self.any(deep, ordered)
            return ("?" + t, ("option", f)) if t[0] not in "?[" else (t, f)
        if r.random() < .3: return r.choice([("f32", ("real",)), ("degC<f32<0..=100>>", ("real",)), ("rot2<u16>", ("number", 16, 0, 65535)), ("Instant", ("number", 64, -2 ** 62, 2 ** 62 - 1))])
        return self.number([8, 16, 32, 64, 12, 24, 3])

    def layout(self, deep, ordered):
        n, fields = self.name("L"), [self.any(deep, ordered) for _ in range(self.r.randrange(1, 6))]
        tree = "layout", n, [("f%d" % k, f) for k, (_, f) in enumerate(fields)]
        texts, given = [t for t, _ in fields], ""
        if self.r.random() < .2:                                     # one of its types comes from outside
            k = self.r.randrange(len(texts))
            texts[k], given = "Of", "<%s>" % texts[k]
        self.items.append("layout %s%s { %s }" % (n, "<Of>" if given else "", ", ".join("f%d: %s" % z for z in enumerate(texts))))
        return n + given, tree


# ---- the same tree in C ----

class C:
    def __init__(self): self.types, self.made = [], {}

    def of(self, t):
        """the C type of a tree; its name"""
        key = repr(t)
        if key in self.made: return self.made[key]
        n = "T%d" % len(self.made)
        self.made[key] = n
        if t[0] == "bool": self.types.append("typedef uint8_t %s;" % n)
        elif t[0] == "real": self.types.append("typedef float %s;" % n)
        elif t[0] in ("number", "enum"):
            bits = t[1]
            size = next(s for s in (8, 16, 32, 64) if bits <= s)
            self.types.append("typedef %sint%d_t %s;" % ("" if t[0] == "number" and t[2] < 0 else "u", size, n))
        elif t[0] == "word":
            size = next(s for s in (8, 16, 32, 64) if t[1] <= s)
            fields = " ".join("%s w%d:%d;" % ("int64_t" if f[0] == "number" and f[2] < 0 else "uint64_t", k, width(f)) for k, (_, f) in enumerate(t[2]))
            self.types.append("struct __attribute__((packed)) %s_bits { %s };\ntypedef uint%d_t %s;" % (n, fields, size, n))
        elif t[0] == "wire":
            bits, signed = width(t[2]), t[2][0] == "number" and t[2][2] < 0
            self.types.append("typedef struct __attribute__((packed, scalar_storage_order(\"%s-endian\"))) { %s v%s; } %s;" % ({"be": "big", "le": "little"}[t[1]],
                              ("int%d_t" if signed else "uint%d_t") % (32 if bits == 24 else bits), ":24" if bits == 24 else "", n))
        elif t[0] == "option": self.types.append("typedef struct { %s v; uint8_t there; } %s;" % (self.of(t[1]), n))
        elif t[0] == "array":
            inner = self.of(t[2])
            self.types.append("typedef struct { %s v[%d]; } %s;" % (inner, t[1], n))
        else:
            inner = [(k, self.of(f)) for k, f in t[2]]
            self.types.append("typedef struct { %s } %s;" % (" ".join("%s %s;" % (c, k) for k, c in inner), n))
        return n

    def put(self, t, v, at):
        """statements that store the value v at the place `at`"""
        n = self.of(t)
        if t[0] in ("bool", "number", "enum", "real"): return ["%s = (%s)%s;" % (at, n, number(v))]
        if t[0] == "word":
            return ["{ struct %s_bits b; memset(&b, 0, sizeof b);" % n] + ["b.w%d = %s;" % (k, number(v[k])) for k in range(len(t[2]))] + ["uint64_t x = 0; memcpy(&x, &b, sizeof b); %s = (%s)x; }" % (at, n)]
        if t[0] == "wire": return ["{ %s y;" % self.of(t[2])] + self.put(t[2], v, "y") + ["%s.v = y; }" % at]
        if t[0] == "option": return self.put(t[1], v, "%s.v" % at) + ["%s.there = 1;" % at]
        if t[0] == "array": return [s for k in range(t[1]) for s in self.put(t[2], v[k], "%s.v[%d]" % (at, k))]
        return [s for (k, f), z in zip(t[2], v) for s in self.put(f, z, "%s.%s" % (at, k))]

    def get(self, t, at):
        """statements that print the numbers at the place `at`, one for each field"""
        n = self.of(t)
        if t[0] in ("bool", "number", "enum"): return ["printf(\" %%lld\", (long long)%s);" % at if not (t[0] == "number" and t[1] == 64 and t[2] == 0) else "printf(\" %%llu\", (unsigned long long)%s);" % at]
        if t[0] == "word": return ["{ struct %s_bits b; uint64_t x = %s; memcpy(&b, &x, sizeof b);" % (n, at)] + [("printf(\" %%lld\", (long long)b.w%d);" if not (width(f) == 64 and f[2] == 0) else "printf(\" %%llu\", (unsigned long long)b.w%d);") % k for k, (_, f) in enumerate(t[2])] + ["}"]
        if t[0] == "wire": return ["{ %s y = %s.v;" % (self.of(t[2]), at)] + self.get(t[2], "y") + ["}"]
        if t[0] == "array": return [s for k in range(t[1]) for s in self.get(t[2], "%s.v[%d]" % (at, k))]
        return [s for k, f in t[2] for s in self.get(f, "%s.%s" % (at, k))]


def number(v):
    return "((int64_t)%dull)" % (v % 2 ** 64) if v < 0 else "%dull" % v


def width(t):
    return 1 if t[0] == "bool" else t[1]


def draw(r, t):
    if t[0] in ("bool", "real"): return r.randrange(2)
    if t[0] == "number": return r.choice([t[2], t[3], 0 if t[2] <= 0 else t[2], r.randrange(t[2], t[3] + 1), r.randrange(t[2], t[3] + 1)])
    if t[0] == "enum": return r.choice(t[2])
    if t[0] == "word": return [0 if k == "_" else draw(r, f) for k, f in t[2]]
    if t[0] in ("wire", "option"): return draw(r, t[-1])
    if t[0] == "array": return [draw(r, t[2]) for _ in range(t[1])]
    return [draw(r, f) for _, f in t[2]]


def told(t, v, name=None):
    """the value as layouts.py keeps it"""
    if t[0] == "bool": return bool(v)
    if t[0] == "enum": return "m%d" % v
    if t[0] == "number": return v
    if t[0] == "wire": return told(t[2], v)
    if t[0] == "array": return [told(t[2], z) for z in v]
    return {k: told(f, z) for (k, f), z in zip(t[2], v) if k != "_"}


def flat(t, v):
    """its numbers in the order of the fields; None where the place is free"""
    if t[0] == "wire": return flat(t[2], v)
    if t[0] == "array": return [z for x in v for z in flat(t[2], x)]
    if t[0] == "word": return [None if k == "_" else z for (k, _), z in zip(t[2], v)]
    if t[0] == "layout": return [z for (_, f), x in zip(t[2], v) for z in flat(f, x)]
    return [v]


def rebuild(t, numbers):
    """a value from the numbers that C has printed; None where no such value exists"""
    if t[0] == "wire": return rebuild(t[2], numbers)
    if t[0] == "array": out = [rebuild(t[2], numbers) for _ in range(t[1])]
    elif t[0] in ("word", "layout"): out = [(lambda z: 0 if k == "_" else z)(rebuild(f, numbers)) for k, f in t[2]]
    else:
        v = numbers.pop(0)
        return v if (v in (0, 1) if t[0] == "bool" else v in t[2] if t[0] == "enum" else t[2] <= v <= t[3]) else None
    return None if any(z is None for z in out) else out


def structs(ref, seed, n):
    r, out, bad = random.Random(seed), Counter(), []
    work, c, cases = [], C(), []
    for k in range(n):
        ordered = r.random() < .6
        m = Make(r)
        name, tree = m.layout(2, ordered)
        items = {}
        for z in m.items: ref.item(z, items)
        t = ref.read(name, items)
        cn = c.of(tree)
        body = ["{ printf(\"S %d %%zu %%zu\\n\", sizeof(%s), _Alignof(%s)); }" % (k, cn, cn)]
        case = {"text": " ; ".join(m.items), "type": t, "tree": tree, "values": [], "raw": []}
        for i in range(4):
            v = draw(r, tree)
            case["values"].append(v)
            body.append("{ %s a; memset(&a, 0, sizeof a); %s printf(\"B %d %d \"); if (%d) dump(&a, sizeof a); printf(\"\\n\"); }" % (cn, " ".join(c.put(tree, v, "a")), k, i, ordered))
        if ordered:
            size = ref.places(t)
            for i in range(4):
                b = bytes(r.choice([0, 1, 255, r.randrange(256), r.randrange(4)]) for _ in range(size))
                case["raw"].append(b)
                body.append("{ static const unsigned char d[] = {%s}; %s a; memcpy(&a, d, sizeof a < sizeof d ? sizeof a : sizeof d); printf(\"P %d %d\"); %s printf(\"\\n\"); }" % (", ".join(map(str, b)), cn, k, i, " ".join(c.get(tree, "a"))))
        cases.append(case)
        work.append("static void f%d(void) { %s }" % (k, "\n".join(body)))
    source = "#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\nstatic void dump(const void *p, size_t n) { const unsigned char *b = p; while (n--) printf(\"%02x\", *b++); }\n"
    source += "\n".join(c.types) + "\n" + "\n".join(work) + "\nint main(void) { " + " ".join("f%d();" % k for k in range(n)) + " return 0; }\n"
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "a.c"), "w").write(source)
        subprocess.run(["gcc", "-O0", "-w", "-o", os.path.join(d, "a"), os.path.join(d, "a.c")], check=True)
        answers = subprocess.run([os.path.join(d, "a")], capture_output=True, text=True, check=True).stdout.splitlines()
    for line in answers:
        w = line.split()
        case = cases[int(w[1])]
        t, tree, text = case["type"], case["tree"], case["text"]
        say = lambda why: bad.append("%s: %s" % (text, why))
        try:
            if w[0] == "S":
                if ref.ram(t) != (int(w[2]), int(w[3])): say("in RAM %s, and C has %s" % (ref.ram(t), w[2:]))
                out["sizes"] += 1
            elif w[0] == "B":
                if len(w) < 4: continue
                v = case["values"][int(w[2])]
                got = ref.to_bytes(told(tree, v), t).hex()
                if got != w[3]: say("the bytes of %s are %s, and C has %s" % (v, got, w[3]))
                if ref.of_bytes(bytes.fromhex(got), t) != told(tree, v): say("%s does not come back from its bytes" % v)
                out["values to bytes"] += 1
            else:
                b = case["raw"][int(w[2])]
                want = rebuild(tree, [int(z) for z in w[3:]])
                try: got = ref.of_bytes(b, t)
                except ref.Bad: got = None
                if got != (None if want is None else told(tree, want)): say("%s gives %s, and C has %s" % (b.hex(), got, want))
                if got is not None and "'_'" not in repr(tree) and ref.to_bytes(got, t) != b: say("%s does not give its bytes again" % b.hex())
                if want is None and ref.certain(t): say("%s is refused, and the type says that nothing is" % b.hex())
                out["bytes to values" if want is not None else "bytes that are no value"] += 1
        except (ref.No, KeyError, TypeError, OverflowError) as e: say("%s: %r" % (w[0], e))
    return out, bad


def parts(ref, seed, n):
    """`t[i]`, `t[a..b]`, `t[a..=b]` of an array and of a slice, with each value of the names in i, a and b and each length of the slice"""
    r, out, bad = random.Random(seed), Counter(), []
    for _ in range(n):
        slice_, more = r.random() < .6, []
        least, most = sorted((r.choice([0, 0, 1, 2, 4]), r.randrange(0, 9))) if slice_ else [r.randrange(1, 12)] * 2
        names = {k: sorted((r.randrange(0, 13), r.randrange(0, 13))) for k in "ij"}
        counter = (r.randrange(0, 3), r.choice([0, 0, 1, 2, 3])) if slice_ and r.random() < .7 else None
        text = "s: &[]u8" + (", s.len in %d..=%d" % (least, most) if (least, most) != (0, 8) else "") if slice_ else "s: [%d]u8" % least
        for k in "ij":
            text += ", i in %d..s.len%s" % (counter[0], " - %d" % counter[1] if counter[1] else "") if counter and k == "i" else ", %s: u8 in %d..=%d" % (k, *names[k])

        def end():
            """the text of an end, and what it is: a factor, a name, a number to add"""
            k = r.random()
            if k < .1: return "", None, 0
            if k < .3: v = r.randrange(0, 9); return str(v), (0, None, v), v
            f, d, k = r.choice([1, 1, 1, 1, 2]), r.choice([0, 0, 0, 1, 1, 2, 4, -1, -1, -2, -3]), r.choice(["i", "i", "i", "j", "s.len"])
            return (k if f == 1 else "2 * %s" % k) + (" + %d" % d if d > 0 else " - %d" % -d if d else ""), (f, k, d), None
        a, b, closed = end(), end(), r.random() < .3
        one = a[0] and r.random() < .4
        if not one and not a[0] and not b[0]: continue
        line = "%s ; s[%s]" % (text, a[0] if one else a[0] + (".." if not closed or not b[0] else "..=") + b[0])
        code = ref.judge(line, ref)
        at = lambda e, v, standard: standard if not e[0] else e[1][0] * v.get(e[1][1], 0) + e[1][2]
        runs = []
        for size in range(least, most + 1):
            first = range(counter[0], size - counter[1]) if counter else range(names["i"][0], names["i"][1] + 1)
            for i in first:
                for j in range(names["j"][0], names["j"][1] + 1):
                    v = {"i": i, "j": j, "s.len": size}
                    x = at(a, v, 0)
                    runs.append((x, x + 1 if one else at(b, v, size) + (closed and b[0] != ""), size))
        right = all(0 <= x <= y <= size for x, y, size in runs)
        if code[0] == "Q45302": out["refused, and rightly" if not right else "refused, and always right"] += 1
        elif code[0] != "u8" and code[0][:1] != "[": bad.append("%s => %s" % (line, code[0]))
        elif not right: bad.append("%s => %s, and it leaves the array: %s" % (line, code[0], next(z for z in runs if not 0 <= z[0] <= z[1] <= z[2])))
        else:
            lengths = {y - x for x, y, _ in runs}
            out["taken"] += 1
            if not one and code[0][:3] != "[]u" and lengths and code[0] != "[%d]u8" % next(iter(lengths)) or not one and code[0][:3] != "[]u" and len(lengths) > 1: bad.append("%s => %s, and the lengths are %s" % (line, code[0], lengths))
    return out, bad


def valid(t, text):
    """is this row of bits, the lowest first, a value?"""
    if t[0] == "enum": return int(text[::-1], 2) in t[2]
    if t[0] == "number": return t[2] < 0 or int(text[::-1], 2) <= t[3]
    if t[0] == "bool": return True
    at = 0
    for k, f in t[2]:
        if k != "_" and not valid(f, text[at:at + width(f)]): return False
        at += width(f)
    return True


def ranges(ref, seed, n):
    r, out, bad = random.Random(seed), Counter(), []
    for _ in range(n):
        m = Make(r)
        name, tree = m.word(r.randrange(2, 9)) if r.random() < .8 else m.enum(r.randrange(1, 6))
        items = {}
        for z in m.items: ref.item(z, items)
        lo, hi = sorted((r.randrange(2 ** tree[1]), r.randrange(2 ** tree[1])))
        if r.random() < .3: hi = min(lo + r.randrange(4), 2 ** tree[1] - 1)
        got = ref.takes(items[name], lo, hi)
        want = all(valid(tree, format(k, "0%db" % tree[1])[::-1]) for k in range(lo, hi + 1))
        out["taken" if want else "not every number"] += 1
        if got != want: bad.append("%s: %d to %d: %s, and it is %s" % (" ; ".join(m.items), lo, hi, got, want))
    return out, bad


def main():
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "layouts.py"))
    out, bad = {"structs": structs, "parts": parts, "ranges": ranges}[sys.argv[1]](ref, int(sys.argv[2]), int(sys.argv[3]))
    print(", ".join("%d %s" % (v, k) for k, v in out.most_common()))
    for x in sorted(bad, key=len)[:int(os.environ.get("SHOW", 5))]: print(x)
    print("%s %s wrong %d" % (sys.argv[1], sys.argv[3], len(bad)))
    sys.exit(bool(bad))


main()
