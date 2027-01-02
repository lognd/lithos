#!/usr/bin/env python3
"""Reference for pages 01 and 01a of cuprite 1.0: which pins one net joins, also through modules, and what is wrong with the wiring.

usage: python3 -I nets.py <file>            answers each case of a file
       python3 -I nets.py --check <file>    compares with the lines behind each case that begin with `=`, prints the cases that differ
A case is the text of a board file, modules and one board; a blank line ends it, `//` starts a comment. A text that begins with `facet` has
the parts of all cases behind it: of each its pins with `kind` and `off`, its `positions`, and its `join` lists of pins that are one metal.
Lines of a board that say nothing about wires are passed over.
The answer: `net <name> <kind>: <pins>` for each net of the flat board and `open: <pins>` for what is left open on purpose; or what is wrong,
`<code> <scope>/<what>`, for a finding that only the flat board shows `<code> <what>`. A mistake in a name stops the reading: then nothing
else is judged. Between the wiring of each scope and that of the flat board it is the same.
"""
import re
import sys

ROLES = {"Power.dc": "vin gnd", "Signal": "sig [gnd]", "Uart": "txd rxd gnd [rts] [cts]", "I2c": "sda scl gnd", "Spi": "sck mosi miso cs gnd",
         "Can": "can_h can_l [gnd]", "Usb": "vbus gnd dp dn", "Usb.C": "vbus gnd cc1 cc2 [dp] [dn]", "Motor.bldc": "u v w", "OneShot": "fire rtn"}
GENERIC = {"p1 p2": "resistor capacitor inductor ferrite fuse switch", "a k": "diode led tvs", "g d s": "fet", "b c e": "bjt", "a w b": "potentiometer", "x1 x2": "crystal"}
GENERIC = {"generic." + k: ({p: {"kind": "passive", **({"off": "low"} if p in ("g", "b") and k in ("fet", "bjt") else {})} for p in pins.split()}, [])
           for pins, some in GENERIC.items() for k in some.split()}
BOARD_ONLY = {"power_mode", "boundary", "derating", "layout", "identity", "refdes", "mech", "plant"}


class Net:
    def __init__(self, name, kind, members, source, clauses):
        said = [m.split() for m in members if m]
        self.name, self.kind, self.source, self.members = name, kind, source, source + [m[0] for m in said]
        self.suffix, self.safe = [m[0] for m in said if len(m) > 1], re.search(r"off ?: ?(low|high)", clauses)
        self.safe, self.excuse = self.safe and self.safe[1], bool(re.search("leak_allowed|assumed", clauses))


class Scope:
    def __init__(self, head, body):
        self.board = head.startswith("board")
        self.name, params = re.match(r"\w+ (\w+)(.*)", head).groups()
        self.params = [] if self.board else re.findall(r"(\w+) ?:", params)
        self.names, self.parts, self.ports, self.insts, self.nets = list(self.params), {}, {}, {}, []
        self.open, self.covered, self.pads, self.words = [], set(), set(), []
        list_of = lambda t: [m.strip() for m in t.split(",") if m.strip()]
        for e in entries(body):
            word = re.match(r"\w+", e)[0]
            self.words.append(word)
            if m := re.fullmatch(r"(?:part|connector) (\w+)(?:\[(\d+)\])? ?: ?([\w.]+).*", e):
                self.names.append(m[1])
                [self.parts.setdefault(n, m[3]) for n in (["%s[%d]" % (m[1], k) for k in range(int(m[2]))] if m[2] else [m[1]])]    # of two with one name the first
            elif m := re.fullmatch(r"port (\w+) ?: ?([\w.]+)\.\w+(?: on ([\w.]+)(?:\([^)]*\))?)?(.*)", e):
                pins = re.search(r"pins ?\{(.*?)\}", m[4])
                pins = {r: list_of(x.strip("[]")) for r, x in re.findall(r"(\w+) ?: ?(\[[^\]]*\]|\w+)", pins[1])} if pins else {}
                self.names.append(m[1])
                self.ports[m[1]] = (m[2], m[3], pins)
            elif m := re.fullmatch(r"(?:net|ref) (\w+) ?: ?(\w+) ?\{(.*?)\}(.*)", e):
                self.nets.append(Net(m[1], m[2], list_of(m[3]), [], m[4]))
            elif m := re.fullmatch(r"rail (\w+) from (\[.*?\]|[\w.]+(?:\[\d+\])?[\w.]*) ?\{(.*?)\}(.*)", e):
                self.nets.append(Net(m[1], "rail", list_of(m[3]), list_of(m[2][1:-1]) if m[2][0] == "[" else [m[2]], m[4]))
            elif m := re.fullmatch(r"unused \{(.*?)\} ?: ?nc", e):
                self.open += list_of(m[1])
            elif m := re.fullmatch(r"unused ([\w.\[\]]+) ?: ?\w+", e):
                self.covered.add(m[1])
            elif m := re.fullmatch(r"inst (\w+) ?= ?(\w+) ?\((.*)\)", e):
                self.names.append(m[1])
                self.insts[m[1]] = (m[2], re.findall(r"(\w+) ?:", m[3]))
            elif m := re.fullmatch(r"testpoint (\w+) ?: ?\w+ ?\{ ?net ?: ?(\w+).*", e):
                self.pads.add(m[2])
            elif word in ("part", "connector", "port", "net", "ref", "rail", "unused", "inst", "testpoint"):
                raise SyntaxError(e)
        self.names += [n.name for n in self.nets]
        self.module_ports = {p: x for p, x in self.ports.items() if not x[1]}      # a port on a connector is the edge of the board


def entries(text):
    """the pieces of a text that end with a `;` or with a `}` that closes them"""
    text, depth, out = re.sub(r"\s+", " ", re.sub(r'"[^"]*"|//[^\n]*', lambda m: "''" * (m[0][0] == '"'), text)).strip(), 0, [""]
    for k, c in enumerate(text):
        depth += (c in "{[(") - (c in "}])")
        out[-1] += c * (depth > 0 or c != ";")
        ends = c == "}" or c == "'" == text[k - 1] or c == ")" and "assumed" in out[-1]      # or the source or the excuse behind it
        if depth == 0 and (c == ";" or ends and not re.match(r" ?(;|:|'|safe|leak_allowed|assumed|source)", text[k + 1:])):
            out.append("")
    return [e.strip() for e in out if e.strip()]


def inside(e):
    """head and body of a block"""
    return e[:e.index("{")].strip(), e[e.index("{") + 1:e.rindex("}")]


def fields(text):
    """the entries of a record, each value as it is written"""
    depth, out = 0, [""]
    for c in text:
        depth += (c in "{[(") - (c in "}])")
        out[-1] += c * (depth > 0 or c != ",")
        out += [""] * (depth == 0 and c == ",")
    return {m[1]: m[2].strip() for e in out for m in [re.match(r"\s*([\w.=\[\]]+) ?: ?(.*)", e, re.S)] if m}


def many(name):
    """pa[0..=3] is four names"""
    m = re.fullmatch(r"(\w+)\[(\d+)\.\.=(\d+)\]", name)
    return [m[1] + str(k) for k in range(int(m[2]), int(m[3]) + 1)] if m else [name]


def parts(text):
    """of each `facet` block its pins with their facts, and the lists of pins that are one metal"""
    out = {}
    for e in entries(text):
        head, body = inside(e)
        f, facts = fields(body), {}
        for names, x in [(re.findall(r"[\w]+(?:\[[^\]]*\])?", g.get("pins", "")), g) for x in fields(inside(f.get("groups", "{}"))[1]).values() for g in [fields(inside(x)[1])]] \
                + [([name], fields(inside(x)[1])) for key in ("pins", "positions") if key in f for name, x in fields(inside(f[key])[1]).items()]:
            [facts.setdefault(p, {"kind": "passive"}).update(x) for name in names for p in many(name)]
        for gate in {"fet": "g", "bjt": "b"}.get(f.get("class"), "") if facts else "":
            facts.setdefault(gate, {"kind": "passive"})["off"] = "low"
        out[head.split()[1]] = facts, [re.findall(r"\w+", j) for j in re.findall(r"join ?: ?\[([^\]]*)\]", body)] + [[p, x["joins"]] for p, x in facts.items() if "joins" in x]
    return out


def read(text):
    return [Scope(*inside(e)) for e in entries(text) if not e.startswith("use ")]


def roles(proto):
    """each role, and whether it has to be there"""
    return {r.strip("[]"): r[0] != "[" for r in ROLES[proto].split()}


class Judge:
    def __init__(self, scopes, kinds):
        self.scopes, self.kinds, self.found = scopes, {**GENERIC, **kinds}, []
        self.mod = {s.name: s for s in scopes if not s.board}
        for step in (self.names, self.members, self.wires, self.flat):
            if not self.found:
                step()

    def say(self, code, s, what):
        self.found += [line for line in ["%s %s" % (code, "%s/%s" % (s.name, what) if s else what)] if line not in self.found]

    def pins(self, kind):
        return self.kinds.get(kind) or self.kinds.get(kind.split(".")[-1])

    def names(self):
        """each name once, everything placed exists and is placed as it is written, and no module holds itself"""
        for s in self.scopes:
            [self.say("C53126", s, n) for n in s.names if s.names.count(n) > 1]
            [self.say("C53137", s, w) for w in s.words if w in BOARD_ONLY and not s.board]
            [self.say("R20201", s, k) for k in s.parts.values() if not self.pins(k)]
            [self.say("R20201", s, x[0]) for x in s.ports.values() if x[0] not in ROLES]
            [self.say("R20201", s, c) for c in s.covered if c not in s.parts]
            for i, (module, args) in s.insts.items():
                if module not in self.mod:
                    self.say("R20201", s, module)
                elif sorted(args) != sorted(self.mod[module].params):
                    self.say("C53108", s, i)
        for s in self.mod.values():
            held, todo = set(), [s]
            while todo:
                more = {m for m, _ in todo.pop().insts.values() if m in self.mod} - held
                held |= more
                todo += [self.mod[m] for m in more]
            if s.name in held:
                self.say("C53131", None, s.name)

    def members(self):
        """what each member is: the facts of a pin, or (module or None, "port.role")"""
        self.what = {s: {} for s in self.scopes}
        for s in self.scopes:
            for m in [m for net in s.nets for m in net.members] + s.open:
                x = self.line(s, *m.split("."))
                self.what[s][m] = x
                if isinstance(x, str):
                    self.say(x, s, m)

    def line(self, s, first, *rest):
        if first in s.parts:
            pins = self.pins(s.parts[first])[0]
            return "C50104" if not rest else pins.get(".".join(rest), "R20201")
        inner = self.mod[s.insts[first][0]] if first in s.insts else None
        if inner and rest:
            first, *rest = rest
            if first not in inner.module_ports:
                return "C53135"
        elif inner or first not in s.ports:
            return "C50104" if inner else "R20201"
        proto = (inner or s).ports[first][0]
        return "C50104" if not rest else (inner, "%s.%s" % (first, rest[0])) if len(rest) == 1 and rest[0] in roles(proto) else "R20201"

    def wires(self):
        """what each scope says by itself: once for a module, however often it is placed"""
        self.at, self.twice = {}, set()
        for s in self.scopes:
            places = [(m, net) for net in s.nets for m in dict.fromkeys(net.members)] + [(m, None) for m in dict.fromkeys(s.open)]
            self.at[s], where = dict(places), [m for m, _ in places]
            self.twice |= {(s, m) for m in where if where.count(m) > 1}
        [self.say("C53146", s, m) for s, m in self.twice]
        for s in self.scopes:
            at, bound = self.at[s], set()
            for p, (proto, on, pins) in s.ports.items():
                bound |= self.positions(s, p, proto, on, pins) if on else set()
                [self.say("C50101", s, "%s.%s" % (p, r)) for r, must in roles(proto).items() if must and "%s.%s" % (p, r) not in at]
            for m, facts in [("%s.%s" % (name, pin), x) for name, kind in s.parts.items() for pin, x in self.pins(kind)[0].items()]:
                if facts["kind"] == "dnc" and at.get(m):
                    self.say("C50102", s, m)
                if m not in at and m not in bound and facts["kind"] not in ("dnc", "nc") and not (facts["kind"] == "signal" and m.rsplit(".", 1)[0] in s.covered):
                    self.say("C50101", s, m)
            for net in s.nets:
                what = {m: self.what[s][m] for m in net.members}
                leaves = [m for m, x in what.items() if not isinstance(x, dict) and x[0] is None and m.split(".")[0] in s.module_ports and not s.board]
                [self.say("C53141", s, m) for m in net.suffix if not isinstance(what[m], dict)]
                if len(what) == 1 and isinstance(what[net.members[0]], dict) and net.name not in s.pads:
                    self.say("C50101", s, net.name)
                if net.excuse and leaves:
                    self.say("C53139", s, net.name)
                if net.kind == "inherited" and not leaves:
                    self.say("C53138", s, net.name)
            for i, (module, _) in s.insts.items():
                self.two_sides(s, i, self.mod[module])

    def two_sides(self, s, i, inner):
        """the roles of an instance: where each goes outside and inside, and that no net inside joins two outside"""
        out, within, joined = self.at[s], self.at[inner], {}
        for role, must in [("%s.%s" % (p, r), must) for p, x in inner.module_ports.items() for r, must in roles(x[0]).items()]:
            here = "%s.%s" % (i, role)
            if here not in out and (must or within.get(role)):
                self.say("C50101", s, here)
            if out.get(here) and role not in within:
                self.say("C50101", inner, role)
            if out.get(here) and within.get(role) and not {(s, here), (inner, role)} & self.twice and joined.setdefault(within[role], out[here]) is not out[here]:
                self.say("C53133", s, here)

    def positions(self, s, p, proto, on, pins):
        """each role of a port has positions of its connector, each position one role"""
        have, used = self.pins(s.parts.get(on, on)), [x for some in pins.values() for x in some]
        bound = {"%s.%s" % (on, x) for x in used}
        if not have or set(pins) - set(roles(proto)) or any(must and r not in pins for r, must in roles(proto).items()) or len(set(used)) < len(used) \
                or set(used) - set(have[0]) or bound & set(self.at[s]):
            self.say("C53115", s, p)
        return bound

    def flat(self):
        """each instance replaced by what its module holds; then what only the whole board shows"""
        self.nets, self.left, self.metal = [], [], []
        self.place([s for s in self.scopes if s.board][0], "", {})
        for n in self.nets:
            kinds, safe = [x.kind for x in n.sides if x.kind != "inherited"], {x.safe for x in n.sides if x.safe}
            unfed = [x for x in n.pins.values() if x["kind"] in ("power_in", "ground") or "off" in x]      # what may not be left open
            n.kind, alone = (kinds or ["open"])[0], len(n.pins) < 2 and not n.held       # all its roles are left open outside: so is its one pin
            if n.kind == "rail" and not n.source and not n.held:
                n.kind = "analog"                                    # a supply that nobody feeds, by the will of the board
            if not n.pins and n.held or alone and kinds and unfed and unfed[0]["kind"] != "power_in":
                self.say("C50101", None, n.name)
            alone = alone and not unfed
            if len(set(kinds)) > 1:
                self.say("C53136", None, n.name)
            if len(safe) > 1:
                self.say("C53140", None, n.name)
            if not kinds and not alone:
                self.say("C53138", None, n.name)
            if alone:
                self.left += n.pins.items()
                n.pins = {}
            [self.say("C50402", None, pin) for pin, x in n.pins.items() if x["kind"] == "power_in" and len(set(kinds)) == 1 and n.kind != "rail"]
            if n.kind == "rail" and len(set(kinds)) == 1 and n.pins and len(n.source) != 1:
                self.say("C50401", None, n.name)
        for pin, x in self.left:
            if "off" in x or x["kind"] in ("power_in", "ground"):
                self.say("C50402" if x["kind"] == "power_in" else "C50101", None, pin)
        where = {pin: n for n in self.nets for pin in n.pins}
        for part, some in self.metal:
            if len({where[part + pin] for pin in some if part + pin in where}) > 1:      # one that is left open does no harm
                self.say("C50103", None, part + some[0])

    def place(self, s, path, outside):
        """the nets of a scope at `path`; outside: role of its ports -> the net that holds it there, or None"""
        mine = {}
        for net in s.nets:
            n = next((outside[m] for m in net.members if outside.get(m)), None)
            if n is None:
                n = Net(path + net.name, "", [], [], "")
                n.pins, n.sides, n.source, n.held = {}, [], set(), s.board or net.name in s.pads or not any(m in outside for m in net.members)
                self.nets.append(n)
            n.sides.append(net)
            mine[net] = n
            for m in net.members:
                x = self.what[s][m]
                if isinstance(x, dict) or x[0] is None and m not in outside:      # a pin, or a port at the edge of the board
                    n.pins[path + m] = x if isinstance(x, dict) else {"kind": "edge"}
            ends = tuple(path + m for m in net.source if path + m in n.pins)
            n.source |= {ends} if ends else set()
        for name, kind in s.parts.items():
            self.metal += [("%s%s." % (path, name), some) for some in self.pins(kind)[1]]
        self.left += [(path + m, x) for m in s.open for x in [self.what[s][m]] if isinstance(x, dict)]
        for i, (module, _) in s.insts.items():
            inner = self.mod[module]
            self.place(inner, "%s%s." % (path, i), {"%s.%s" % (p, r): mine.get(self.at[s].get("%s.%s.%s" % (i, p, r)))
                                                    for p, x in inner.module_ports.items() for r in roles(x[0])})

    def answer(self):
        left = [] if self.found else [p for p, x in self.left if x["kind"] != "edge"]
        nets = [] if self.found else ["net %s %s: %s" % (n.name, n.kind, " ".join(sorted(n.pins))) for n in self.nets if n.pins]
        return sorted(self.found) or sorted(nets) + ["open: " + " ".join(sorted(set(left)))] * bool(left)


def cases(text):
    kinds = {}
    for chunk in re.split(r"\n\s*\n", text):
        lines = [x for x in chunk.splitlines() if x.strip() and x.lstrip()[:2] != "//"]
        body = "\n".join(x for x in lines if x[0] != "=")
        if body.startswith("facet"):
            kinds.update(parts(body))
        elif body:
            yield body, [x[1:].strip() for x in lines if x[0] == "="], kinds


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    check, n, out = "--check" in sys.argv, 0, []
    for body, want, kinds in cases(open(sys.argv[-1]).read()):
        got, n = Judge(read(body), kinds).answer(), n + 1
        out += [body + "\n" + "\n".join("= " + x for x in got) + "\n"] * (not check or got != want)
    print("\n".join(out) + "%d cases, %d differ" % (n, len(out)) * check)
    sys.exit(check and bool(out))


if __name__ == "__main__":
    main()
