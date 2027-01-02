#!/usr/bin/env python3
"""Bodies over numbers of three bits for facts.py, run on every input by facts_attack.c, which notes the values that each name has at each place.
What the reference knows has to hold for all of them, and a place where nothing gets to may show none.
  search   every body of up to three statements: 16 tests, 7 plain statements, both parts of `if`, `while`, `loop` and `within`, and `defer`
  random   bodies of up to ten statements, also with `and`, `or`, `not`, `match`, `for`, `break`, `lock`, `errdefer`, `catch`, terms and factors
What is known never makes a line refused that is taken when no test counts.
usage: gcc -O2 -o facts_attack facts_attack.c
       python3 -I facts_attack.py search <part> <parts> [a wrong version of facts.py]
       python3 -I facts_attack.py random <seed> <bodies> [a wrong version of facts.py]"""
import importlib.util
import os
import random
import subprocess
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
OPS, NAMES, LOW = ["<", "<=", ">", ">=", "==", "!=", "and", "or", "not"], ["m", "y", "n", "j", "g"], [-4, 0, 0, 0, 0]
SET, ADD, ANY, RETURN, BREAK, CONTINUE, IF, WHILE, LOOP, FOR, LOCK, WITHIN, WAIT, TRY, DEFER, CATCH, ARMS = range(17)
# a test is (operator, left, right); a side is a name, a whole number, or (factor, name, term). A statement is (kind, parts.., inner blocks)
TESTS = [("<", "m", 0), (">=", "m", 2), ("==", "m", 0), ("!=", "m", 0), ("<", "m", "y"), ("==", "m", "y"), ("<", "y", 3), (">", "y", 5), ("!=", "y", 0), ("==", "y", 7),
         ("<", "n", 3), ("!=", "n", 0), ("==", "n", "y"), ("<=", "y", "m"), ("and", (">=", "m", -1), ("<=", "m", 1)), (">", "n", "m")]
PLAIN = [(SET, "n", 5, 0), (SET, "n", "y", 0), (SET, "m", -1, 0), (SET, "n", "m", 0), (ADD, "n", 1), (ANY, "n"), (RETURN,)]


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


# ---- a body as text ----

def told(t, locked):
    if t[0] == "not": return "not (%s)" % told(t[1], locked)
    if t[0] in ("and", "or"): return "(%s) %s (%s)" % (told(t[1], locked), t[0], told(t[2], locked))
    return "%s %s %s" % (side(t[1], locked), t[0], side(t[2], locked))


def side(x, locked):
    if isinstance(x, str): return "g.get()" if x == "g" and not locked else x
    if not isinstance(x, tuple): return str(x)
    factor, name, term = x
    s = side(name, locked)
    s = s if factor == 1 else "-" + s if factor == -1 else "%d * %s" % (factor, s)
    return s + (" + %d" % term if term > 0 else " - %d" % -term if term else "")


def text(s, locked):
    """a plain statement"""
    if s[0] == SET:
        e = side(s[2], locked) + (" + %d" % s[3] if s[3] > 0 else " - %d" % -s[3] if s[3] else "")
        return "g.set(%s)" % e if s[1] == "g" and not locked else "%s = %s" % (s[1], e)
    return {ADD: "%s +%%= %s", ANY: "h(&mut %s)", CATCH: "h(&mut %s)", RETURN: "return", BREAK: "break", CONTINUE: "continue", WAIT: "sleep(1ms)", TRY: "try h()"}[s[0]] % s[1:3 if s[0] == ADD else 2]


def show(block, deep=1, locked=False):
    """a body as quartzite writes it"""
    pad, out = "    " * deep, []
    def part(head, inner, tail="}", locked=locked): out.extend([pad + head + " {"] + show(inner, deep + 1, locked) + [pad + tail])
    for s in block:
        if s[0] == IF:
            part("if " + told(s[1], locked), s[2], "} else {")
            out += show(s[3], deep + 1, locked) + [pad + "}"]
        elif s[0] in (WHILE, LOOP, WITHIN):
            part({WHILE: "while %s bound %s", LOOP: "loop bound %s", WITHIN: "within 5ms"}[s[0]] % ((told(s[1], locked), s[2]) if s[0] == WHILE else s[1:-2]), s[-2], "} %s {" % ("catch" if s[0] == WITHIN else "orelse"))
            out += show(s[-1], deep + 1, locked) + [pad + "}"]
        elif s[0] == FOR: part("for j in %s..%s" % (side(s[1], locked), side(s[2], locked)), s[3])
        elif s[0] == LOCK: part("lock g", s[1], locked=True)
        elif s[0] == DEFER: part("errdefer" if s[1] else "defer", s[2])
        elif s[0] == CATCH: part(text(s, locked) + " catch", s[2], "};")
        elif s[0] == ARMS:
            out.append(pad + "match %s {" % side(s[1], locked))
            for p, inner in s[2]: out += [pad + "    %s => {" % pattern(p)] + show(inner, deep + 2, locked) + [pad + "    },"]
            out.append(pad + "}")
        else: out.append(pad + text(s, locked) + ";")
    return out


def pattern(p):
    return " | ".join(str(lo) if lo == hi else "%d..=%d" % (lo, hi) for lo, hi in p) or "_"


# ---- a body for the C program and for the reference ----

def number(x):
    factor, name, term = x if isinstance(x, tuple) else (1, x, 0) if isinstance(x, str) else (0, None, x)
    return (factor + 10) * 10000 + (term + 50) * 100 + (9 if name is None else NAMES.index(name))


def build(block, nodes, conds, places, locked=False):
    """gives the first node and the statements that facts.py reads; a place is three times the node, and 1 or 2 more behind its braces inside"""
    def test(t):
        k = len(conds)
        conds.append(None)
        conds[k] = (8, test(t[1]), 0) if t[0] == "not" else (OPS.index(t[0]), test(t[1]), test(t[2])) if t[0] in ("and", "or") else (OPS.index(t[0]), number(t[1]), number(t[2]))
        return k
    def fresh(kind, *numbers):
        nodes.append([kind, *numbers] + [0] * (3 - len(numbers)) + [-1, -1, -1])
        return len(nodes) - 1
    def inner(k, slot, block_, locked=locked):
        nodes[k][3 + slot], out = build(block_, nodes, conds, places, locked)
        return 3 * k + slot, out
    first, before, out = -1, None, []
    for s in block:
        if s[0] == ARMS:                                             # (ARMS, name, [([(lo, hi)..], block)..]): tests from top to bottom, the last arm takes the rest
            k, arms, here = None, [], None
            for p, block_ in s[2]:
                either = None
                for lo, hi in p:
                    one = ("and", (">=", s[1], lo), ("<=", s[1], hi))
                    either = ("or", either, one) if either else one
                n = fresh(IF, test(either or ("<=", 0, 0)))
                if here is None: k = n
                else: nodes[here][5] = n
                here = n
                arms.append((pattern(p), inner(n, 1, block_)))
            out.append((3 * k, "match", side(s[1], locked), arms, 3 * k))
        else:
            k = fresh(s[0])
            at = 3 * k
            if s[0] == IF:
                nodes[k][1] = test(s[1])
                yes, no = inner(k, 1, s[2]), inner(k, 2, s[3])       # half of the empty `else` parts are not written
                out.append((at, "if", told(s[1], locked), yes, no if s[3] or k % 2 else None, at))
            elif s[0] in (WHILE, LOOP):                              # (WHILE, test, bound, block, late)   (LOOP, bound, block, late)
                nodes[k][1:3] = [test(s[1]) if s[0] == WHILE else 0, s[-3]]
                out.append((at, "loop", told(s[1], locked) if s[0] == WHILE else None, inner(k, 1, s[-2]), inner(k, 2, s[-1]), at))
            elif s[0] == FOR:                                        # (FOR, from, to, block)
                nodes[k][1:3] = [number(s[1]), number(s[2])]
                out.append((at, "for", "j", "%s..%s" % (side(s[1], locked), side(s[2], locked)), inner(k, 1, s[3]), at))
            elif s[0] == LOCK: out.append((at, "lock", ["g"], inner(k, 1, s[1], True), at))
            elif s[0] == WITHIN: out.append((at, "within", inner(k, 1, s[1]), inner(k, 2, s[2]), at))
            elif s[0] == DEFER:                                      # (DEFER, whether it is an errdefer, block)
                nodes[k][2] = s[1]
                out.append((at, "defer", inner(k, 1, s[2]), at))
            elif s[0] == CATCH:                                      # (CATCH, name, block)
                nodes[k][1] = NAMES.index(s[1])
                out.append((at, "call", text(s, locked), inner(k, 1, s[2]), at))
            else:
                if s[0] in (SET, ADD, ANY): nodes[k][1] = NAMES.index(s[1])
                if s[0] == SET: nodes[k][2:4] = [number(s[2]), s[3]]
                if s[0] == ADD: nodes[k][2] = s[2]
                out.append((at, "simple", text(s, locked)))
        places[3 * k] = s
        if before is None: first = k
        else: nodes[before][6] = k
        before = k
    return first, out


# ---- bodies ----

def search():
    """every body of up to three statements"""
    leaves = PLAIN + [(IF, t, [], []) for t in TESTS] + [(WHILE, t, 2, [], []) for t in TESTS]
    def around(inner):
        for t in TESTS:
            yield (IF, t, inner, [])
            yield (IF, t, [], inner)
            yield (WHILE, t, 2, inner, [])
            yield (WHILE, t, 2, [], inner)
        yield (LOOP, 2, inner, [])
        yield (LOOP, 2, [], inner)
        yield (WITHIN, inner + [(WAIT,)], [])
        yield (WITHIN, [(WAIT,)], inner)
        if (RETURN,) not in inner: yield (DEFER, 0, inner)
    for a in leaves:
        yield [a]
        for x in around([a]): yield [x]
    for a in leaves:
        for b in leaves:
            yield [a, b]
            for x in around([a, b]): yield [x]
            for t in TESTS: yield [(IF, t, [a], [b])]
            for x in around([a]): yield [x, b]
            for x in around([b]): yield [a, x]
            for c in PLAIN: yield [a, b, c]
    for a in leaves:
        for x in around([a]):
            for y in around([x]):
                if y[0] != DEFER or a != (RETURN,): yield [y]


class Maker:
    def __init__(self, r):
        self.r, self.names, self.held, self.clean = r, ["m", "y", "n"], False, False        # held: in a lock; clean: in a cleanup

    def test(self, deep=0):
        r = self.r
        if deep < 2 and r.random() < .3:
            op = r.choice(["and", "or", "not"])
            return (op, self.test(deep + 1)) if op == "not" else (op, self.test(deep + 1), self.test(deep + 1))
        a, b = r.choice(self.names), r.choice(self.names + [None] * 6)
        x, y = a if r.random() < .8 else (r.choice([-2, -1, 1, 2, 3]), a, r.randrange(-3, 4)), r.randrange(-3, 7) if b is None or a == b else b
        return (r.choice(OPS[:6]), x, y) if r.random() < .8 else (r.choice(OPS[:6]), y, x)

    def plain(self, loop):
        r, k = self.r, self.r.random()
        kept = ["m", "n"] + ["g"] * self.held
        if k < .1 and not self.clean: return (RETURN,)
        if k < .3 and loop: return (r.choice([BREAK, CONTINUE]),)
        if k < .4: return (ANY, r.choice(kept))
        if k < .5: return (ADD, r.choice(kept), r.randrange(1, 7))
        if k < .57 and not self.held and not self.clean: return (r.choice([WAIT, WAIT, TRY]),)
        return (SET, r.choice(kept + ["g"]), r.choice(self.names + ["g"] + [r.randrange(0, 4)]), r.choice([0, 0, 1, -1, 2, -3]))

    def guard(self):
        """half of the bodies, and of the locks, know something from the start"""
        return [(IF, self.test(), [(RETURN,)], [])] if self.r.random() < .5 and not self.clean else []

    def body(self):
        return self.guard() + self.block(self.r.randrange(2, 11), False)

    def round(self, room):
        """the body of a loop; some have a cleanup on the way of a `break`"""
        k = self.r.choice(["m", "n"])
        first = [(DEFER, 0, [(self.r.choice([ANY, ADD]), k, 3)]), (IF, (self.r.choice(OPS[:6]), k, self.r.randrange(0, 4)), [(BREAK,)], [])] if self.r.random() < .3 else []
        return first + self.block(room, True)

    def block(self, room, loop):
        """loop: whether `break` and `continue` have a loop to leave"""
        r, out = self.r, []
        while room > 0 and (not out or r.random() < .75):
            pick = r.random()
            if pick < .4 or room < 2:
                out.append(self.plain(loop))
                room -= 1
                if out[-1][0] in (RETURN, BREAK, CONTINUE): break
                continue
            inner = r.randrange(1, room)
            room -= inner + 1
            def late():
                if loop and r.random() < .3: return [(BREAK,)]
                if not self.clean and r.random() < .3: return [(RETURN,)]
                return self.block(inner // 2, loop) if inner > 1 and r.random() < .6 else []
            if pick < .65: s = (IF, self.test(), self.block(inner, loop), late())
            elif pick < .75: s = (WHILE, self.test(), r.randrange(1, 9), self.round(inner), late())
            elif pick < .79: s = (LOOP, r.randrange(1, 9), self.round(inner), late())
            elif pick < .83 and "j" not in self.names:
                ends = sorted((r.randrange(0, 5), r.randrange(0, 9)))
                self.names.append("j")
                s = (FOR, ends[0], r.choice([ends[1], "y"]), self.block(inner, True))
                self.names.remove("j")
            elif pick < .87 and not self.held:
                self.names.append("g")
                self.held = True
                if r.random() < .5: out.append((LOCK, self.guard() + self.block(1, loop)))
                s = (LOCK, self.guard() + self.block(inner, loop))
                self.held = False
                self.names.remove("g")
            elif pick < .91 and not self.held and not self.clean:
                body = self.block(inner, loop)
                body.insert(r.randrange(len(body) + (body[-1][0] not in (RETURN, BREAK, CONTINUE))), (WAIT,))
                s = (WITHIN, body, late())
            elif pick < .95:                                         # behind a cleanup something is done that it has to undo
                before, self.clean = self.clean, True
                out.append((DEFER, int(r.random() < .3), self.block(inner, False)))
                self.clean = before
                if loop and r.random() < .5: out.append((IF, self.test(), [(BREAK,)], []))
                if r.random() < .7: out.append((r.choice([ANY, ANY, ADD]), r.choice(["m", "n"]), 3))
                continue
            elif pick < .97: s = (CATCH, r.choice(["m", "n"]), self.block(inner, loop))
            else:
                k = r.choice(self.names)
                low = LOW[NAMES.index(k)]
                a, b, c = sorted(r.sample(range(low, low + 8), 3))
                arms = [([(a, a)] + [(c, c)] * (r.random() < .5), self.block(inner, loop))] + ([([(a + 1, b)], self.block(max(1, inner // 2), loop))] if r.random() < .6 else [])
                s = (ARMS, k, arms + [([], self.block(max(1, inner // 2), loop))])
            out.append(s)
        return out


# ---- the comparison ----

def main():
    mode, a, b = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    ref = load(os.path.join(HERE, sys.argv[4] if len(sys.argv) > 4 else "facts.py"))
    parse, kept = ref.Parser, {}
    class Cached:                                                    # the same few tests come a million times
        def __init__(self, text): self.text = text
        def whole(self):
            if self.text not in kept: kept[self.text] = parse(self.text).whole()
            return kept[self.text]
    ref.Parser = Cached
    r = random.Random(a)
    bodies = (x for k, x in enumerate(search()) if k % b == a) if mode == "search" else (Maker(r).body() for _ in range(b))
    out, wrong, batch, total = Counter(), [], [], 0
    def flush():
        rows = [" ".join(str(x) for x in [k, len(conds), len(nodes)] + [z for c in conds for z in c] + [z for n in nodes for z in n]) for k, (_, nodes, conds, _) in enumerate(batch)]
        got = subprocess.run([os.path.join(HERE, "facts_attack")], input="\n".join(rows) + "\n", capture_output=True, text=True, check=True).stdout.splitlines()
        assert len(got) == len(batch)
        for (block, nodes, _, body), x in zip(batch, got):
            say = compare(nodes, body, [int(y) for y in x.split()][1:], out)
            if say: wrong.append(printed(block, say))
        batch.clear()
    for block in bodies:
        while True:
            nodes, conds, places = [], [], {}
            _, tree = build(block, nodes, conds, places)
            if len(nodes) > 60 or len(conds) > 60: break
            body = judged(ref, tree)
            if body.codes:                                           # `said` has the statements that were taken; what stands in a refused `if` was not judged
                free = judged(ref, tree, False)
                more = {k: c for k, c in body.codes.items() if k in free.said and k not in free.codes}
                if more: wrong.append(printed(block, "a test makes a line refused: %s" % more))
            total += 1
            batch.append((block, nodes, conds, body))
            if mode == "search" or not body.codes: break
            block = without(block, [places[k] for k in body.codes])  # once more, with a call for each statement that was refused
        if len(batch) >= 20000: flush()
    if batch: flush()
    print("%s: %s" % (mode, ", ".join("%d %s" % (n, k) for k, n in out.most_common())))
    for x in sorted(wrong, key=len)[:int(os.environ.get("SHOW", 3))]: print(x)
    print("bodies %d wrong %d" % (total, len(wrong)))
    sys.exit(bool(wrong))


def without(block, refused):
    """the body with a call in the place of the refused statements"""
    def new(x):
        if isinstance(x, list): return [new(y) for y in x]
        if any(x is y for y in refused): return (SET, "g", 0, 0) if x[1] == "g" else (ANY, x[1] if x[0] == SET else "n")
        return tuple(new(y) for y in x) if isinstance(x, tuple) else x
    return new(block)


def printed(block, say):
    return "\n".join(["fn f(m: i3, y: u3, n: u3, g: shared u3) {"] + show(block) + ["}", "    " + say])


def judged(ref, tree, tests=True):
    body, s = ref.Body(), ref.State({})
    if not tests: body.narrow = lambda op, m, e, s: s
    body.lets, body.kept = {"y"}, {"g"}
    for k, t in (("m", "i3"), ("y", "u3"), ("n", "u3")): s = body.new(k, ref.kind_of(t), s)
    body.types["g"] = body.types["g__get"] = ref.kind_of("u3")
    body.run(tree, s, [])
    return body


def compare(nodes, body, z, out):
    """each place: what is known against the values that were there"""
    if z[-1]: return "a value leaves its type" if not body.codes else out.update(["refused, and an input fails"])
    if body.codes: return out.update(["refused, and no input fails"])
    for k in range(len(nodes)):
        for slot in range(3):
            at = 3 * k + slot
            if at not in body.said: continue
            s, sets = body.said[at], z[15 * k + 5 * slot:15 * k + 5 * slot + 5]
            if s is None or s.never:
                if any(sets): return "place %d is reached" % at
                out["places that nothing reaches"] += 1
                continue
            for name, low, bits in zip(NAMES, LOW, sets):
                if name not in s: continue
                f, values = s[name], [low + j for j in range(8) if bits >> j & 1]
                if any(not f.lo <= v <= f.hi or f.nz and not v for v in values): return "place %d: %s is %d..=%d%s, and has the values %s" % (at, name, f.lo, f.hi, " not 0" if f.nz else "", values)
                out["ranges as narrow as the values" if values and (min(values), max(values)) == (f.lo, f.hi) else "ranges that are wider"] += 1
    return out.update(["bodies taken"])


if __name__ == "__main__":
    main()
