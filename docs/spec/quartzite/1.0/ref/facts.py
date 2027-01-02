#!/usr/bin/env python3
"""Reference for chapter 3a: what a test proves about a name, and how long it holds. Python 3, standard library only.
Expressions follow number_law.py and floats.py; this file follows the statements of a body from top to bottom.

usage: python3 -I facts.py <file>            prints the file with the comments `//?` and `//!` that belong there
       python3 -I facts.py --check <file>    compares them with those that stand there

A file has bodies of quartzite. `//? x, n` at the end of a line asks what is known at the last place of that line: `//? x 3..=7, n -4..=4 not 0`,
or `never` where nothing gets to. Behind the `{` of a branch that is inside it, behind its `}` after it.
`//! Q45301` says that a statement which begins in this line is refused, and with which code, `//! taken` that none is.
  a body        fn f(x: u8, t: &[8]u8) -> u8 {     task f(s: shared u8) {
  statements    let y = e;  let y: T = e;  var n: T = e;  static n: T sat = e;  n = e;  n += e;  s.set(e);  g(&mut n, e);  try g(e);  g(&mut n) catch { .. };
                sleep(5ms);  await e;  return e;  break;  continue;  panic(.a);  if c { .. } else if c { .. } else { .. }
                match n { 3 => { .. }, 1..=2 | 5 => { .. }, _ => { .. } }   for i in 0..8 { .. }   for x in t { .. }
                while c bound 8 { .. } orelse { .. }   loop bound 8 { .. } orelse { .. }   lock s { .. }   within 5ms { .. } catch { .. }
                defer { .. }   errdefer { .. }
"""
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import floats                                                                     # noqa: E402
import lines                                                                      # noqa: E402
import number_law as law                                                          # noqa: E402
from bodies import Source                                                         # noqa: E402
from floats import beside                                                         # noqa: E402
from lines import BOOL, No, Node, Num, Parser, truth                              # noqa: E402

Q, NOT, STORE = law.Q, {"<": ">=", "<=": ">", ">": "<=", ">=": "<", "==": "!=", "!=": "=="}, r"(\w+(?:\[.*?\])?) (\+\||-\||\*\||\+%|-%|[-+*])?= (.*)"
JUDGED = "R25001 Q25102 R25009 R25101 Q45301 Q45302 Q25409 R25414 Q29901 R20201".split()      # nothing of this is asked where nothing gets to

class Fact:
    """what is known of one name: the range of its counts, and whether zero is out although it lies inside"""
    def __init__(self, lo, hi, nz=False, least=1):
        if nz and lo == 0: lo = least                                # a zero at an end leaves the range
        if nz and hi == 0: hi = -least
        self.lo, self.hi, self.nz = lo, hi, nz and lo < 0 < hi

    def without_zero(self):
        return self.nz or not self.lo <= 0 <= self.hi

class State(dict):
    """the facts of all names at one place; `never`: nothing gets here"""
    def __init__(self, facts, never=False):
        super().__init__(facts)
        self.never = never

    def but(self, never=False, **facts):
        return State({**self, **facts}, self.never or never)

    def without(self, names):
        return State({k: f for k, f in self.items() if k not in names}, self.never)

def join(a, b):
    """what holds after two ways: what both of them know. A way that ends, or that nothing takes, adds nothing"""
    if a is None or b is None: return a if b is None else b
    if a.never or b.never: return b if a.never else a
    return State({k: Fact(min(a[k].lo, b[k].lo), max(a[k].hi, b[k].hi), a[k].without_zero() and b[k].without_zero()) for k in a.keys() & b.keys()})

def decided(n):
    """the truth of a test that holds constants alone, else None"""
    try: return bool(n.at({}))
    except TypeError: return None

def plain(text):
    """`x.get()` and `s.len` as names"""
    return re.sub(r"\b(\w+)\.(?:(get)\(\)|(len)\b)", lambda m: m[1] + "__" + (m[2] or m[3]), text)

class Body:
    """types: of each name, `x__get` for the value of `x.get()`, `s__len` for `s.len`; tied: a counter that stays below `s.len - c`; kept: the shared objects outside a lock; lets: names that nothing assigns;
    lent: the parameters behind `&mut`; heads: the parameters of the functions; said: the facts at each place; codes: the refusals"""
    def __init__(self, heads=None):
        self.types, self.kept, self.lets, self.lent, self.heads, self.tied = {}, set(), set(), set(), heads or {}, {}
        self.said, self.codes, self.result = {}, {}, None

    def whole(self, k):
        return Fact(self.types[k].lo, self.types[k].hi)

    def forget(self, s, names):
        """these names have the range of their types again"""
        return s.but(**{k: self.whole(k) for k in names if k in s})

    def number(self, text, s):
        n = Parser(plain(text)).whole() if isinstance(text, str) else text
        law.by_types(n, {k: t if t.how in (BOOL, "array", "const") else Num(t.lo, t.hi, t.unit, None, t.how, t.kind, pct=t.pct, type=t if t.type is None else t.type) for k, t in self.types.items()}, self.rule)
        by_types = n.num
        n = self.walk(n, s)
        self.wide = by_types or n
        return n

    def walk(self, n, s):
        """the number of an expression; a branch, and the right side of `and` and `or`, know what the test before them has proved"""
        if n.op == "name" and n.text in self.kept: raise No("Q34101", n.text)
        if n.op in ("if", "and", "or"):
            self.walk(n.a[0], s)
            self.inside(n.a[1], self.after(n.a[0], n.op != "or", s))
            if n.op == "if": self.inside(n.a[2], self.after(n.a[0], False, s))
        else:
            for x in n.a: isinstance(x, Node) and self.walk(x, s)
        known = decided(n.a[0].num) if n.op == "if" else None
        n.num = law.number(n, {k: Num(0, s[k + "__len"].lo, how="array", type=t.type) if k + "__len" in s else Num(s[k].lo, s[k].hi, t.unit, None, t.how, t.kind, pct=t.pct, type=t if t.type is None else t.type, nz=int(s[k].nz)) if k in s else t for k, t in self.types.items()}, [], self.rule)
        if known is not None: n.num = n.a[1 if known else 2].num
        return n.num

    def inside(self, n, s):
        """a part of an expression behind a test: where nothing gets to its number is that of its types"""
        try: return self.walk(n, s)
        except No as no:
            if not s.never or no.args[0] not in JUDGED: raise
            n.num = n.num or (truth(None) if n.op in law.TRUTH or n.op in ("in", "and", "or", "not") else Num(0, 0))
            return n.num

    def rule(self, n, op, a, notes):
        """an element of an array, or what chapter 3 says"""
        if op != "bits" or a[0].how != "array": return floats.rule(n, op, a, notes)
        i, t = law.whole(a[1], op), a[0].type
        base, p, d = law.line(n.a[1])
        tied = p == 1 and base.op == "name" and n.a[0].text == self.tied.get(base.text, [0])[0] and d <= self.tied[base.text][1]
        if i.lo < 0 or i.hi >= a[0].hi and not tied: raise No("Q45302", "`%s`: %d to %d" % (n.text, i.lo, i.hi))
        return truth(None) if t.how == BOOL else Num(t.lo, t.hi, t.unit, None, t.how, t.kind, pct=t.pct, type=t)

    # ---- tests ----

    def test(self, c, s):
        """a condition: its node"""
        c = Parser(plain(c)).whole()
        if self.number(c, s).kind != BOOL: raise No("Q25209", c.text)
        return c

    def after(self, c, holds, s):
        """what is known where the condition c holds, or where it does not"""
        if c.op == "not": return self.after(c.a[0], not holds, s)
        if c.op == "in":                                             # two comparisons; one of them may be decided
            c = Node(c.text, "and", *(Node(c.text, o, c.a[0], e) for o, e in ((">=", c.a[1]), ("<=", c.a[2]))))
            c.a[0].never = c.a[1].never = False
        if c.op in ("and", "or"):
            a, b = c.a
            if holds == (c.op == "and"): return self.after(b, holds, self.after(a, holds, s))
            return join(self.after(a, holds, s), self.after(b, holds, self.after(a, not holds, s)))
        self.inside(c, s)
        known = decided(c.num)
        if known is not None: return s.but(known != holds)
        if c.op not in NOT: return s
        op = c.op if holds else NOT[c.op]
        m, e = c.a
        left, right = (m.num, e.num)
        for o, node, num in ((op, m, right), (law.FLIP[op], e, left)): s = self.narrow(o, node, num, s)
        return s

    def narrow(self, op, m, e, s):
        """m op e: what follows for the one name in m"""
        if m.num.how not in ("step", "f32") or e.how not in ("step", "f32", "const"): return s
        n, p, d = law.line(m) if m.num.how == "step" else (m, 1, 0)
        k = n.text
        if n.op != "name" or k not in s: return s
        t, f, op = self.types[k], s[k], law.FLIP[op] if p < 0 else op
        low, high = sorted((z * e.unit - d) / p / t.unit for z in (e.lo, e.hi))        # the name stands against a number between these two
        if t.how == "f32" and e.how == "const": low = high = floats.near(low)
        lo, hi, nz = -Q(2) ** 200, Q(2) ** 200, f.nz
        if op in ("<", "<=", "=="): hi = beside(high, False, op == "<", t)
        if op in (">", ">=", "=="): lo = beside(low, True, op == ">", t)
        if op == "!=" and low == high:
            if low == f.lo: lo = beside(low, True, True, t)
            elif low == f.hi: hi = beside(low, False, True, t)
            nz = nz or low == 0
        for old, never in ((f, False), (self.whole(k), True)):       # where two tests contradict each other nothing gets to; the newer one is kept
            new = Fact(max(old.lo, lo), min(old.hi, hi), nz)
            if new.lo <= new.hi: return s.but(never, **{k: new})
        return s.but(True)

    # ---- what writes a name ----

    def lends(self, text):
        """the names that a call may write: behind `&mut`, and a parameter behind `&mut` that is passed on as it is"""
        m = re.fullmatch(r"(?:try )?(\w+)\((.*)\)", text)
        if not m: return set()
        out, takes = set(), self.heads.get(m[1], [])
        for i, a in enumerate(z.strip() for z in lines.split(m[2])):
            if a[:5] == "&mut " or a in self.lent and (i >= len(takes) or takes[i][:5] == "&mut "): out.add(a.replace("&mut ", ""))
        return out

    def assigned(self, block):
        """the names that the statements of a block write"""
        out = set()
        for _, kind, *a in block:
            if kind in ("simple", "call"): out |= self.lends(a[0]) | {m[1] for m in [re.fullmatch(STORE, a[0])] if m}
            for x in [part for _, part in a[1]] if kind == "match" else a:
                if isinstance(x, tuple): out |= self.assigned(x[1])
        return out

    # ---- statements: each gives the state behind it, or None where no way leads on. A part of one is the place behind its `{` and its statements ----

    def run(self, block, s, breaks):
        for at, (line, kind, *a) in enumerate(block):
            if s is None: break
            if kind == "defer": return self.do_defer(s, breaks, a, block[at + 1:])
            try: s = getattr(self, "do_" + kind)(line, s, breaks, *a)
            except No as no:
                if not s.never or no.args[0] not in JUDGED: self.codes.setdefault(line, no.args[0])
        return s

    def part(self, part, s, breaks):
        self.said[part[0]] = s
        return self.run(part[1], s, breaks)

    def new(self, k, t, s):
        self.types[k] = t
        return s.but(**{k: self.whole(k)}) if t.how in ("step", "f32") else s

    def store(self, k, e, s):
        """e enters the place k"""
        t = self.types[k]
        floats.into(self.number(e, s), t, [".sat"] if t.sat else [], "=")

    def do_simple(self, line, s, breaks, text):
        m, w = re.fullmatch(r"(let|var|static) (\w+)(?:: (.*?))?( sat)? = (.*)", text), re.match(r"\w+", text)[0]
        put, set_ = re.fullmatch(STORE, text), re.fullmatch(r"(\w+)\.set\((.*)\)", text)
        if m:
            _, k, t, sat, e = m.groups()
            v = self.number(e, s)
            if t: v = floats.into(v, kind_of(t), [".sat"] if sat else [], "=")
            elif v.kind != BOOL: floats.operand(v, "let")
            constant = v.how == "const" or v.kind == BOOL and decided(v) is not None
            if v.how == "const" and m[1] == "var" and not t and not v.type: raise No("Q20332", "`var %s`" % k)
            w = v if self.wide.how == "const" else self.wide          # its type is that of the value when no test counts
            t = kind_of(t) if t else v.type if m[1] == "var" and v.how == "const" else v if constant else Num(w.lo, w.hi, w.unit, None, w.how, w.kind, pct=w.pct, type=w.type or False)      # False: a name without a written type
            t.sat = bool(sat)
            s = self.new(k, t, s)
            if m[1] == "let": self.lets.add(k)
            if k in s and not m[3] and v.how != "const": s = s.but(**{k: Fact(v.lo, v.hi, v.nz)})
        elif put:
            k, op, e = put.groups()
            e = "%s %s (%s)" % (k, op, e) if op else e
            if k[-1] == "]": floats.into(self.number(e, s), self.number(k, s).type, [], "=")      # an element; of the array nothing is known
            if k in self.kept: raise No("Q34101", k)
            if k in self.lets: raise No("Q20326", k)
            if k[-1] != "]": self.store(k, e, s)
            s = self.forget(s, [k])
        elif set_: self.store(set_[1], set_[2], s)
        elif w in ("return", "break", "continue", "panic"):
            if w == "return" and text[7:]: (floats.into(self.number(text[7:], s), self.result, [], "return") if self.result else self.number(text[7:], s))
            if w == "break": breaks.append(s)
            s = None
        elif w not in ("sleep", "await"): s = self.call(re.sub("^try ", "", text), s)     # while a body waits nobody writes its names
        self.said[line] = s
        return s

    def call(self, text, s):
        name, args = re.fullmatch(r"(\w+)\((.*)\)", text).groups()
        for i, a in enumerate(z.strip() for z in lines.split(args)):
            lent, want = re.fullmatch(r"(?:&(?:mut )?)?(\w+)", a), (self.heads.get(name, []) + [""] * 9)[i]
            if a[0] != "&" and want[:1] != "&":
                x = self.number(a, s)
                if want and want[:7] != "shared ": floats.into(x, kind_of(want), [], "call")
            elif lent and want and not lines.same(self.types[lent[1]], kind_of(want)): raise No("Q25205", a)
        return self.forget(s, self.lends(text))

    def do_call(self, line, s, breaks, text, part, end):
        """a call that can fail, and what is done then"""
        s = self.call(text, s)
        return self.behind(end, join(s, self.part(part, s, breaks)))

    def behind(self, end, s):
        self.said[end] = s
        return s

    def do_if(self, line, s, breaks, c, yes, no, end):
        c = self.test(c, s)
        a, b = self.after(c, True, s), self.after(c, False, s)
        return self.behind(end, join(self.part(yes, a, breaks), self.part(no, b, breaks) if no else b))

    def do_loop(self, line, s, breaks, c, part, late, end):
        """at the head whatever the loop assigns has the range of its type; the part `late` runs when the count is used up and the test still holds"""
        s, mine = self.forget(s, self.assigned(part[1])), []
        c = c and self.test(c, s)
        go, out = self.after(c, True, s) if c else s, self.after(c, False, s) if c else None
        self.part(part, go, mine)
        if late: out = join(out, self.part(late, go, breaks))
        for b in mine: out = join(out, b)
        return self.behind(end, out)

    def do_for(self, line, s, breaks, k, among, part, end):
        """the counter has the range that its ends have when no test counts, and what is known of them now"""
        m, mine = re.fullmatch(r"(.*?)\.\.(=?)(.*)", among), []
        nodes = [Parser(plain(z)).whole() for z in m.group(1, 3)] if m else []
        ends = [(law.whole(self.number(z, s), "for"), law.whole(self.wide, "for")) for z in nodes]
        if m: lines.in_order(*(z.num for z in nodes))
        base, p, d = law.line(nodes[1]) if m else (None, 0, 0)
        if p == 1 and base.op == "name" and base.text[-5:] == "__len": self.tied[k] = base.text[:-5], -d - bool(m[2])
        s = self.forget(s, self.assigned(part[1]))
        if m:
            (x, wide_x), (y, wide_y), last = *ends, 0 if m[2] else 1
            inside = self.new(k, Num(min(x.lo, wide_x.lo), max(x.lo, y.hi - last, wide_y.hi - last), type=False), s)
            inside = inside.but(x.lo > y.hi - last, **{k: Fact(x.lo, max(y.hi - last, x.lo))})
        else: inside = self.new(k, self.types[among].type, s)
        self.lets.add(k)
        self.part(part, inside, mine)
        for b in mine: s = join(s, b.without([k]))
        return self.behind(end, s)

    def do_match(self, line, s, breaks, k, arms, end):
        """the arms from top to bottom, each behind those above it"""
        out = None
        for pattern, part in arms:
            if pattern == "_": a, s = s, s.but(True)
            else:
                c = Parser(" or ".join("((%s) %s %s)" % (k, "in" if "..=" in p else "==", p) for p in pattern.split("|"))).whole()
                self.number(quiet(c), s)
                a, s = self.after(c, True, s), self.after(c, False, s)
            out = join(out, self.part(part, a, breaks))
        return self.behind(end, out)

    def do_lock(self, line, s, breaks, names, part, end):
        """inside, nobody else writes the shared object: its name is a place like any other of the body"""
        self.kept, mine = self.kept - set(names), []
        for k in names: s = self.new(k, self.types[k], s)
        s = self.part(part, s, mine)
        self.kept |= set(names)
        breaks += [b.without(names) for b in mine]
        return self.behind(end, s and s.without(names))

    def do_within(self, line, s, breaks, part, late, end):
        """a limit can pass at any wait inside"""
        a = self.part(part, s, breaks)
        return self.behind(end, join(a, self.part(late, self.forget(s, self.assigned(part[1])), breaks)) if late else a)

    def do_defer(self, s, breaks, a, rest):
        """the part runs behind the rest of the block, on every way that leaves it"""
        part, end = a
        self.part(part, self.forget(s, self.assigned(rest)), [])
        mine, late = [], self.assigned(part[1])
        s = self.run(rest, self.behind(end, s), mine)
        breaks += [self.forget(b, late) for b in mine]
        return None if s is None else self.forget(s, late)

def quiet(n):
    """an arm that no value reaches is a matter of chapter 6"""
    for x in n.a: isinstance(x, Node) and quiet(x)
    n.never = False
    return n

def kind_of(text):
    m = re.fullmatch(r"(?:&(?:mut )?)?(?:\[(\d*)\])?(.*)", text.strip())
    return lines.read_type(m[2]) if m[1] is None else Num(0, int(m[1] or 0), how="array", type=lines.read_type(m[2]))

def judged(text):
    """the lines with their comments"""
    source, out, said, codes = Source(text), [], {}, {}
    heads = {name: [z.split(":", 1)[1].strip() for z in lines.split(params)] for _, name, params, _, _ in Source(text).functions()}
    for at, _, params, result, (_, block) in source.functions():
        b, s = Body(heads), State({})
        for x in lines.split(params):
            k, t = (z.strip() for z in x.split(":", 1))
            if t[:7] == "shared ":
                b.types[k] = b.types[k + "__get"] = kind_of(t[7:])
                b.kept.add(k)
                continue
            s = b.new(k, kind_of(t), s)
            if "[]" in t:
                s = b.new(k + "__len", lines.read_type("u32"), s)
                b.lets.add(k + "__len")
            (b.lent if t[:5] == "&mut " else b.lets).add(k)
        b.result = kind_of(result) if result else None
        b.part((at, block), s, [])
        said.update({k: (b, s) for k, s in b.said.items()})
        codes.update(b.codes)
    for i, m in enumerate(source.rows):
        note = m[2] or ""
        if note[:3] == "//?":
            b, s = said.get(i, (None, None))
            asked = [z.split()[0] for z in note[3:].split("//!")[0].replace("never", "").split(",") if z.split()]
            note = "//? " + ", ".join(asked) + (" " if asked else "") + "never" if s is None or s.never else "//? " + ", ".join(tell(b, s, k) for k in asked)
            if i in codes: note += "    //! " + codes[i]
        elif note[:3] == "//!" or i in codes: note = "//! " + codes.get(i, "taken")
        out.append(m[1] + ("    " if m[1] and note else "") + note)
    return "\n".join(out)

def tell(b, s, k):
    """a name with its range, as chapter 3 prints it"""
    t = b.types[plain(k)]
    f = s[plain(k)] if plain(k) in s else Fact(t.lo, t.hi)
    n = Num(f.lo, f.hi, t.unit, None, t.how, t.kind)
    return "%s %s..=%s%s%s" % (k, floats.exact(f.lo, n), floats.exact(f.hi, n), lines.kind_name(t.kind), " not 0" if f.nz else "")

if __name__ == "__main__":
    if len(sys.argv) < 2: sys.exit(__doc__)
    want = open(sys.argv[-1]).read()
    got = judged(want)
    if "--check" not in sys.argv: print(got, end="")
    else:
        pairs = [(i, a, b) for i, (a, b) in enumerate(zip(want.split("\n"), got.split("\n")), 1) if a.split() != b.split()]
        for i, a, b in pairs: print("line %d: %s\n   expected: %s" % (i, b.strip(), a.strip()))
        print("%d questions and refusals, %d differ" % (sum("//?" in x or "//!" in x for x in want.split("\n")), len(pairs)))
        sys.exit(bool(pairs))
