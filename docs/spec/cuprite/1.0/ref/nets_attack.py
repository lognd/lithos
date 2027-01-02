#!/usr/bin/env python3
"""The opponent of nets.py. It makes random modules and boards as data, writes them as text for nets.py, and answers itself from the data: it puts
every pin and every role of every instance into one graph, draws each net as wires in it, and looks at what is joined. It has no rule for a module.

usage: python3 -I nets_attack.py <cases> <seed>          compares, prints what differs, stops after 100 s
       python3 -I nets_attack.py --cases <cases> <seed>  prints the cases with the answers of nets.py
"""
import os
import random
import re
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nets                                                                     # noqa: E402

FACETS = """facet fx_out { class: ic, pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, o: { pads: [3], kind: signal, drive: push_pull } } }
facet fx_in { class: ic, pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, i: { pads: [3], kind: signal }, en: { pads: [4], kind: signal, off: low } } }
facet fx_reg { class: regulator, pins: { in: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, out: { pads: [3], kind: power_out } } }
facet fx_chip { class: mcu, pins: { vdd: { pads: [1], kind: power_in }, vss: { pads: [2], kind: ground }, pa[0..=2]: { pads: [3, 4, 5], kind: signal }, x: { pads: [6], kind: dnc }, y: { pads: [7], kind: nc } } }
facet fx_fet { class: fet, pins: { g: { pads: [1], kind: passive }, d1: { pads: [2], kind: passive }, d2: { pads: [3], kind: passive }, s: { pads: [4], kind: passive } }, paths: [ { join: [d1, d2] } ] }
facet fx_pad { class: ic, pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, ep: { pads: [3], kind: exposed_pad, joins: gnd }, q: { pads: [4], kind: analog } } }
facet hdr_3p { class: connector, positions: { 1: { pads: [1] }, 2: { pads: [2] }, 3: { pads: [3] } } }"""
# the same parts once more, by hand: pin -> what it is; `!` in front: it may not be left open; and what is one metal
PARTS = {"fx_out": ("vdd!supply gnd!ground o:signal", ()), "fx_in": ("vdd!supply gnd!ground i:signal en!signal", ()), "fx_reg": ("in!supply gnd!ground out:source", ()),
         "fx_chip": ("vdd!supply vss!ground pa0:signal pa1:signal pa2:signal x:dnc y:nc", ()), "fx_fet": ("g!plain d1:plain d2:plain s:plain", (("d1", "d2"),)),
         "fx_pad": ("vdd!supply gnd!ground ep:plain q:plain", (("ep", "gnd"),)), "hdr_3p": ("1:plain 2:plain 3:plain", ()), "generic.resistor": ("p1:plain p2:plain", ()),
         "generic.led": ("a:plain k:plain", ())}
PARTS = {k: ({re.split("[:!]", x)[0]: (re.split("[:!]", x)[1], "!" in x) for x in pins.split()}, metal) for k, (pins, metal) in PARTS.items()}
FACE = {"Power.dc": ("vin gnd", ""), "Signal": ("sig", "gnd"), "I2c": ("sda scl gnd", ""), "Can": ("can_h can_l", "gnd"), "Uart": ("txd rxd gnd", "rts cts")}
SIGNAL = ("push_pull", "open_drain", "analog", "strap")


class Net:
    def __init__(self, name, kind, members, source=()):
        self.name, self.kind, self.members, self.source, self.safe, self.excuse, self.words = name, kind, list(members), list(source), None, None, {}


class Scope:
    def __init__(self, name, board):
        self.name, self.board, self.params, self.parts, self.ports, self.insts, self.nets = name, board, [], {}, {}, {}, []
        self.open, self.covered, self.pads, self.words, self.names = [], [], [], [], []


# making

def roles(proto):
    must, may = FACE[proto]
    return [(r, True) for r in must.split()] + [(r, False) for r in may.split()]


def make(r, most=3):
    """some modules, each placed at least once, and a board; most: parts and ports of each"""
    mods = []
    for k in range(min(most, r.choice([0, 1, 1, 2, 2, 3]))):
        mods.append(scope(r, Scope("m%d" % (k + 1), False), mods, (), most))
    board = scope(r, Scope("t", True), mods, {m.name for m in mods} - {x for m in mods for x, _ in m.insts.values()}, most)
    world = mods + [board]
    for _ in range(r.choice([0, 0, 1, 1, 1, 2])):
        spoil(r, world, r.choice(world))
    for s in world:                                                             # the picture says what the text says: a source is a member, a name twice is twice
        for n in s.nets:
            n.members += [m for m in n.source if m not in n.members]
        s.names = [n for n in s.names if n in [*s.parts, *s.ports, *[x.name for x in s.nets]]]
    if r.random() < 0.5:
        r.shuffle(world)
    return world


def scope(r, s, mods, placed, most):
    s.params = ["r_x"] * (not s.board and r.random() < 0.3)
    for k in range(r.randint(1, most)):
        s.parts["u%d" % (k + 1)] = r.choice(["fx_out", "fx_in", "fx_reg", "fx_chip", "fx_fet", "fx_pad", "generic.resistor", "generic.resistor", "generic.led", "hdr_3p"])
    for k in range(r.randint(1, most)):
        s.ports["p%d" % (k + 1)] = [r.choice(["Power.dc", "Power.dc", "Signal", "Signal", "I2c", "Can", "Uart"]), None, None]
        if s.board or r.random() < 0.1:
            s.ports["p%d" % (k + 1)] = ["Power.dc", "hdr_3p", r.choice([{"vin": ["1"], "gnd": ["2"]}, {"vin": ["1", "3"], "gnd": ["2"]}])]
    for k, m in enumerate(sorted(placed) + [m.name for m in mods if r.random() < 0.3][:2]):
        s.insts["i%d" % (k + 1)] = (m, list(next(x for x in mods if x.name == m).params))
    by, atoms = {m.name: m for m in mods}, []                                   # atoms: members that have to stand in one net, and what they are
    needy = any(PARTS[k][0].get("vdd") for k in s.parts.values()) or any(n.kind == "rail" for m, _ in s.insts.values() for n in by[m].nets)
    if needy and not any(x[0] == "Power.dc" for x in s.ports.values()) and r.random() < 0.95:
        s.ports["p9"] = ["Power.dc", None, None]                                # somebody has to bring a supply
    for name, kind in s.parts.items():
        metal = {b: a for a, b in PARTS[kind][1] if r.random() < 0.95}          # pins that are one metal, mostly drawn as one
        for p, (what, must) in PARTS[kind][0].items():
            if what not in ("dnc", "nc") and p not in metal.values():
                atoms.append(([name + "." + p] + ([name + "." + metal[p]] if p in metal else []), what, must))
    for p, (proto, on, _) in s.ports.items():
        atoms += [([p + "." + x], {"vin": "source", "gnd": "ground"}.get(x, "signal"), must) for x, must in roles(proto) if must or r.random() < 0.3]
    for i, (m, _) in s.insts.items():
        inner = by[m]
        for net in inner.nets:
            out = ["%s.%s" % (i, x) for x in net.members if x.split(".")[0] in inner.ports and not inner.ports[x.split(".")[0]][1]]
            fed = any(x.split(".")[0] not in inner.ports or inner.ports[x.split(".")[0]][1] for x in net.source)
            if out:
                atoms.append((list(dict.fromkeys(out)), ("source" if fed else "supply") if net.kind == "rail" else net.kind, True))
        s.open += ["%s.%s" % (i, x) for x in inner.open if x.split(".")[0] in inner.ports]
    r.shuffle(atoms)
    grounds, rails, signals = [Net("g", "ground", [])], [], [Net("n%d" % k, r.choice(SIGNAL), []) for k in range(1, r.randint(2, 4))]
    for members, what, _ in atoms:                                              # each source feeds a supply of its own
        if what == "source":
            rails.append(Net("v%d" % (len(rails) + 1), "rail", members, [r.choice(members)]))
    for members, what, must in atoms:
        if what == "source":
            continue
        if what == "supply" and not rails or what == "ground" and r.random() < 0.02:
            s.open += members
            continue
        some = grounds if what == "ground" else rails if what == "supply" else [n for n in signals if what in ("signal", "plain", "inherited", n.kind)] or [None]
        if what == "plain" and r.random() < 0.4:
            some = grounds + rails
        n = r.choice(some)
        if n is None:
            signals.append(Net("n%d" % (len(signals) + 1), what, members))
        elif not must and r.random() < 0.15:
            s.open += members
        else:
            n.members += members
    for n in signals + rails + grounds:
        pins = [m for m in n.members if m.split(".")[0] in s.parts]
        if len(n.members) == 1 and pins:
            if r.random() < 0.3:
                s.pads.append(n.name)
            elif n.kind != "rail":
                s.open += n.members
                n.members = []
        if n.members:
            s.nets.append(n)
        if not s.board and n.kind in SIGNAL and any(m.split(".")[0] in s.ports for m in n.members) and r.random() < 0.4:
            n.kind = "inherited"
        if r.random() < 0.15:
            n.safe = r.choice(["low", "low", "high"])
        if n.kind == "rail" and (s.board or not any(m.split(".")[0] in s.ports for m in n.members)) and r.random() < 0.2:
            n.excuse = "leak_allowed: 50uA"
    return s


def spoil(r, world, s):
    """one mistake"""
    k, net = r.randrange(29), r.choice(s.nets) if s.nets else None
    pins, by = [m for n in s.nets for m in n.members] + s.open, {x.name: x for x in world}
    lines = [(i, by[m], p, x, must) for i, (m, _) in s.insts.items() for p, y in by[m].ports.items() if not y[1] for x, must in roles(y[0])]     # what its instances offer
    if k < 4 and pins:                                                          # a member moves, is forgotten, or stands twice
        m, to = r.choice(pins), r.choice(s.nets + [None])
        for n in s.nets if k < 3 else ():
            n.members, n.source = [x for x in n.members if x != m or x in n.source], n.source
        s.open = [x for x in s.open if x != m or k == 3]
        if k != 1:
            (to.members if to else s.open).append(m)
    elif k == 4 and net:
        net.kind = r.choice(SIGNAL + ("inherited", "ground")) if net.kind != "rail" else "rail"
    elif k == 5 and net:
        net.kind = "inherited" if net.kind != "rail" else "rail"
    elif k == 6 and net:
        net.safe = r.choice(["low", "high"])
    elif k == 7 and net:
        net.excuse = r.choice(["leak_allowed: 50uA", 'assumed("two { measured", expires: 2027-06)'])
    elif k == 8 and net and net.members:
        net.words[r.choice(net.members)] = r.choice(["as gpio.out", "pull(up)", "as gpio.in pull(up) active_low", "as gpio.out or tim2.ch1"])
    elif k == 9:
        s.names.append(r.choice([*s.parts, *s.ports, *[n.name for n in s.nets]]))
    elif k == 10 and net:                                                       # a line that is not there, a whole thing, a hand in a module
        i = r.choice([*s.insts, "i9"])
        net.members.append(r.choice(["u9.o", "u1", "p1", i, i + ".p1", i + ".u1.gnd", i + ".p9.sig", "u1.zz", "p1.zz", i + ".p1.zz", "u1.gnd.x"]))
    elif k == 11 and s.insts:
        i = r.choice([*s.insts])
        s.insts[i] = (s.insts[i][0], r.choice([[], ["r_x", "r_x"], ["r_y"], ["r_x"]]))
    elif k == 12 and not s.board:
        s.insts["i8"] = (r.choice([x.name for x in world if not x.board]), [])
    elif k == 13:
        s.words.append(r.choice(["power_mode run { }", "derating: none", 'layout: none source "wired; by hand"', "boot u1 { mode: x }", "refdes { }"]))
    elif k == 14 and s.ports:
        p = r.choice([*s.ports.values()])
        if p[1]:
            p[2] = r.choice([{"vin": ["1"]}, {"vin": ["1"], "gnd": ["1"]}, {"vin": ["1"], "gnd": ["7"]}, {"vin": ["1"], "gnd": ["2"], "sig": ["3"]}, {"vin": ["1", "2"], "gnd": ["3"]}])
    elif k == 15 and s.parts:
        s.covered.append(r.choice([*s.parts, "u9"]))
        supply = [s.covered[-1] + x for x in (".vdd", ".in")]                   # and now and then its supply pin is forgotten as well
        for n in s.nets if r.random() < 0.5 else ():
            n.members = [m for m in n.members if m not in supply or m in n.source]
    elif k == 16 and net and net.source:
        net.source = r.choice([net.source + [r.choice(pins)], [r.choice(net.members)]])
        net.members += [m for m in net.source if m not in net.members]
    elif k == 17 and len(s.nets) > 1:                                           # two nets become one, or one becomes two
        n = r.choice([x for x in s.nets if x is not net])
        net.members += n.members
        s.nets.remove(n)
    elif k == 18 and net and len(net.members) > 2 and net.kind != "rail":
        half = len(net.members) // 2
        s.nets.append(Net("z1", net.kind, net.members[half:]))
        net.members = net.members[:half]
    elif k == 19 and net:
        s.pads.append(net.name)
    elif k == 20 and s.parts:
        s.parts[r.choice([*s.parts])] = r.choice(["fx_none", "fx_chip", "fx_fet"])
    elif k == 22 and net and "fx_chip" in s.parts.values():                     # the pin that the maker wants open
        net.members.append(next(n for n, x in s.parts.items() if x == "fx_chip") + ".x")
    elif k in (23, 24) and lines and net:                                       # a role that may be missing: one side has it, the other not
        i, inner, p, x, _ = r.choice([y for y in lines if not y[4]] or lines)
        for n in [n for y in (s, inner) for n in y.nets if n.kind != "rail"]:
            n.members = [m for m in n.members if m not in ("%s.%s.%s" % (i, p, x), "%s.%s" % (p, x))]
        s.open, inner.open = [m for m in s.open if m != "%s.%s.%s" % (i, p, x)], [m for m in inner.open if m != "%s.%s" % (p, x)]
        some = [n for n in (s if k == 23 else inner).nets if n.kind != "rail"]
        if some:
            r.choice(some).members.append("%s.%s.%s" % (i, p, x) if k == 23 else "%s.%s" % (p, x))
    elif k == 25 and lines:                                                     # everything that an instance offers is left open
        i = r.choice(lines)[0]
        for n in s.nets:
            n.members, n.source = [m for m in n.members if m.split(".")[0] != i], [m for m in n.source if m.split(".")[0] != i] or n.source
        s.open += ["%s.%s.%s" % (j, p, x) for j, _, p, x, _ in lines if j == i and "%s.%s.%s" % (j, p, x) not in s.open]
    elif k == 26 and lines and net:                                             # a supply that an instance does not feed, or that two feed
        some = ["%s.%s.%s" % (i, p, x) for i, _, p, x, _ in lines if x == "vin"]
        rails = [n for n in s.nets if n.kind == "rail"]
        if some and rails:
            n, m = r.choice(rails), r.choice(some)
            for t in rails:
                t.members = [x for x in t.members if x != m or x in t.source]
            n.members, n.source = [m] + [x for x in n.members if x != m], r.choice([[m], n.source, [m] + n.source])
            n.members += [x for x in n.source if x not in n.members]
    elif k == 27 and not s.board and s.insts:                                   # a module that holds itself through another one
        by[r.choice([*s.insts.values()])[0]].insts["i7"] = (s.name, list(s.params))
    elif k == 28 and s.insts:
        i = r.choice([*s.insts])
        s.insts[i] = (s.insts[i][0], by[s.insts[i][0]].params * 2 or ["r_x"])
    elif k == 21 and net and net.members:
        m = r.choice(net.members)
        if m not in net.source:
            net.members.remove(m)
            s.open.append(m)


def text(r, world):
    """the world as somebody would type it: any order, comments, layout"""
    out = []
    for s in world:
        rows = ["%s %s: %s%s" % ("connector" if k == "hdr_3p" else "part", n, k, " { r: 1kohm +/- 5%, size: 0402 }" + r.choice([";", ""]) if k[:7] == "generic" else ";") for n, k in s.parts.items()]
        for n, (proto, on, pins) in s.ports.items():
            face = {"Power.dc": "in", "Signal": "out", "I2c": "target", "Can": "node", "Uart": "dte"}[proto]
            rows.append("port %s: %s.%s%s;" % (n, proto, face, " on lib.fx.%s { v_oc: 3.0V..=3.6V, i: 0mA..=100mA, pins { %s } }" % (
                on, ", ".join("%s: %s" % (x, y[0] if len(y) == 1 else "[" + ", ".join(y) + "]") for x, y in pins.items())) if on else ""))
        for n in s.nets:
            body = ", ".join(m + (" " + n.words[m] if m in n.words else "") for m in n.members if m not in n.source or m in n.words)
            head = "rail %s from %s" % (n.name, n.source[0] if len(n.source) == 1 else "[" + ", ".join(n.source) + "]") if n.kind == "rail" else (
                "ref %s: ground" if n.kind == "ground" else "net %s: " + n.kind) % n.name
            more = (" safe(off: %s)" % n.safe if n.safe else "") + (" " + n.excuse + (' source "sheet, page 4"' if "leak" in n.excuse else "") if n.excuse else "")
            rows.append("%s { %s }%s" % (head, body, more + (r.choice([";", ""]) if "assumed" in more else ";") if more else r.choice([";", ""])))
        rows += ["unused { %s }: nc;" % ", ".join(s.open)] * bool(s.open) + ["unused %s: analog;" % c for c in s.covered]
        rows += ["inst %s = %s(%s);" % (i, m, ", ".join("%s: 1kohm +/- 1%%" % a for a in args)) for i, (m, args) in s.insts.items()]
        rows += ["testpoint tp%d: Probe { net: %s }" % (k, n) for k, n in enumerate(s.pads)] + [w + ("" if w[-1] == "}" else ";") for w in s.words]
        rows += ["part %s: generic.led { v_f: 1.8V..=2.1V }" % n for n in s.names]
        if r.random() < 0.5:
            r.shuffle(rows)
        rows = [x + (r.choice(["  // the { first; one", ""]) if r.random() < 0.1 else "") for x in rows]
        out.append("%s {\n%s\n}" % ("board %s rev a" % s.name if s.board else "module %s(%s)" % (s.name, ", ".join(p + ": Resistance" for p in s.params)), "\n".join("    " + x for x in rows)))
    return "\n".join(out)


# answering

def truth(world):
    """what is wrong, or None"""
    by = {s.name: s for s in world if not s.board}
    found = set()
    for s in world:                                                             # names
        names = s.params + [*s.parts, *s.ports, *s.insts] + [n.name for n in s.nets] + s.names
        found |= {"C53126 %s/%s" % (s.name, n) for n in names if names.count(n) > 1}
        found |= {"C53137 %s/%s" % (s.name, w.split()[0].strip(":")) for w in s.words if not s.board and w[:4] != "boot"}
        found |= {"R20201 %s/%s" % (s.name, k) for k in s.parts.values() if k not in PARTS} | {"R20201 %s/%s" % (s.name, c) for c in s.covered if c not in s.parts}
        found |= {"C53108 %s/%s" % (s.name, i) for i, (m, args) in s.insts.items() if sorted(args) != sorted(by[m].params)}

    def below(name, seen):
        for m, _ in by[name].insts.values():
            if m not in seen:
                below(m, seen | {m}) if m != name else None
                seen.add(m)
        return seen
    for name in by:
        level, all_ = {name}, set()
        while level:
            level = {m for x in level for m, _ in by[x].insts.values()} - all_
            all_ |= level
        found |= {"C53131 " + name} if name in all_ else set()
    if found:
        return found
    for s in world:                                                             # does each member name one line?
        for m in [m for n in s.nets for m in n.members] + s.open:
            w = m.split(".")
            thing = s.parts.get(w[0]) and PARTS[s.parts[w[0]]][0]
            if w[0] in s.insts:
                inner = by[s.insts[w[0]][0]]
                if len(w) > 1 and (w[1] not in inner.ports or inner.ports[w[1]][1]):
                    found.add("C53135 %s/%s" % (s.name, m))
                    continue
                w, thing = w[1:] or [""], None if len(w) < 2 else dict(roles(inner.ports[w[1]][0]))
                thing = thing if thing is not None else {}
            elif w[0] in s.ports:
                thing = dict(roles(s.ports[w[0]][0]))
            if thing is None:
                found.add("R20201 %s/%s" % (s.name, m))
            elif len(w) < 2:
                found.add("C50104 %s/%s" % (s.name, m))
            elif len(w) > 2 or w[1] not in thing:
                found.add("R20201 %s/%s" % (s.name, m))
    if found:
        return found
    # one graph for everything: a pin or an outer port is `path + name`, a role of an instance the same point for both sides
    root, up, nets_, sides, kinds, spots, deep = [s for s in world if s.board][0], {}, [], {}, {}, [], []

    def find(x, up=up):
        while up.setdefault(x, x) != x:
            x = up[x]
        return x

    def draw(s, path):
        def point(m):
            w = m.split(".")
            return (path + w[0] + ".", ".".join(w[1:])) if w[0] in s.insts else (path, m) if w[0] in s.ports and not s.ports[w[0]][1] and not s.board else ("", path + m)
        spots.append((s, path, point))
        for name, kind in s.parts.items():
            for p, x in PARTS[kind][0].items():
                kinds["", path + name + "." + p] = x
        for p, (proto, on, _) in s.ports.items():
            if on or s.board:
                kinds.update({("", "%s%s.%s" % (path, p, x)): ("edge", False) for x, _ in roles(proto)})
        for n in s.nets + [None] * bool(s.open):
            for m in dict.fromkeys(n.members if n else s.open):
                x = point(m)
                mine = sides.setdefault((x, path), [])                          # which nets of the scope at this path hold the point; None: left open
                mine.append(n)
            if n:
                nets_.append((s, path, n))
        for i, (m, _) in s.insts.items():
            draw(by[m], path + i + ".")
    draw(root, "")

    def wire(up, under, deep=99):
        for _, path, point in spots:
            for n in [t for _, p, t in nets_ if p == path and path.startswith(under) and path.count(".") <= under.count(".") + deep]:
                find((path, n.name), up)
                for m in n.members:
                    if len(sides[point(m), path]) == 1:                         # one that stands twice is wrong already, and joins nothing here
                        up[find(point(m), up)] = find((path, n.name), up)
        return up
    wire(up, "")
    for (x, path), some in sides.items():                                       # what one scope shows
        s = next(a for a, b, _ in spots if b == path)
        name = x[1][len(path):] if x[0] == "" else x[1] if x[0] == path else x[0][len(path):] + x[1]
        if len(some) > 1:
            found.add("C53146 %s/%s" % (s.name, name))
        if kinds.get(x, ("",))[0] == "dnc" and some[0]:
            found.add("C50102 %s/%s" % (s.name, name))
    for s, path, point in spots:
        bound = set()
        for p, (proto, on, pins) in s.ports.items():
            if on:
                used = [y for some in pins.values() for y in some]
                bound |= {"%s.%s" % (on, y) for y in used}
                if {x for x, must in roles(proto) if must} - set(pins) or set(pins) - {x for x, _ in roles(proto)} or len(used) > len(set(used)) or set(used) - {"1", "2", "3"}:
                    found.add("C53115 %s/%s" % (s.name, p))
            for x, must in roles(proto):
                outer = path.rsplit(".", 2)[0] + "." if path.count(".") > 1 else ""
                here, there = sides.get((point(p + "." + x), path)), sides.get((point(p + "." + x), outer)) if path and not on else None
                if not here and (must or there and there[0]):
                    found.add("C50101 %s/%s.%s" % (s.name, p, x))
                if path and not on and not there and (must or here and here[0]):
                    parent = next(a for a, b, _ in spots if b == outer)
                    found.add("C50101 %s/%s%s.%s" % (parent.name, path[len(outer):], p, x))
        for name, kind in s.parts.items():
            for p, (what, _) in PARTS[kind][0].items():
                if (("", path + name + "." + p), path) not in sides and what not in ("dnc", "nc") and not (what == "signal" and name in s.covered):
                    found.add("C50101 %s/%s.%s" % (s.name, name, p))
        for n in s.nets:
            own = [m for m in n.members if point(m)[0] == path and path]
            if len(set(n.members)) == 1 and n.members[0].split(".")[0] in s.parts and n.name not in s.pads:
                found.add("C50101 %s/%s" % (s.name, n.name))
            found |= {"C53141 %s/%s" % (s.name, m) for m in n.words if m.split(".")[0] not in s.parts and m in n.members}
            found |= {"C53139 %s/%s" % (s.name, n.name)} if n.excuse and own else set()
            found |= {"C53138 %s/%s" % (s.name, n.name)} if n.kind == "inherited" and not own else set()
    group = {}
    for s, path, n in nets_:
        group.setdefault(find((path, n.name)), []).append((s, path, n))
    for s, path, _ in spots:                                                    # are two nets of a scope one, by nothing but a net of something that it places?
        below, near, mine = wire({}, path), wire({}, path, 1), [(path, n.name) for n in s.nets]
        if len({find(x, near) for x in mine}) < len(mine):
            found.add("C53133 " + s.name)
        elif len({find(x, below) for x in mine}) < len(mine):                   # further down: then a scope there has two such nets as well, or the rule has a hole
            deep.append(s.name)
    found |= {"JOINED " + x for x in deep if not any(f[:6] == "C53133" for f in found)}
    if found:
        return found
    left, place = [(x, path) for (x, path), some in sides.items() if some[0] is None and x in kinds], {}
    for key, some in group.items():                                             # what only the whole board shows
        some.sort(key=lambda t: t[1].count("."))
        s, path, n = some[0]
        name, said, pins = path + n.name, {t.kind for _, _, t in some} - {"inherited"}, [x for x in kinds if x in up and find(x) == key]
        alone = path and any(m.split(".")[0] in s.ports and not s.ports[m.split(".")[0]][1] for m in n.members) and n.name not in s.pads
        fed = {(p, tuple(m for m in t.source if spot(spots, p)(m) in kinds)) for _, p, t in some if any(spot(spots, p)(m) in kinds for m in t.source)}
        if len(said) > 1:
            found.add("C53136 " + name)
        if len({t.safe for _, _, t in some} - {None}) > 1:
            found.add("C53140 " + name)
        if len(pins) == 1 and alone and not kinds[pins[0]][1]:
            left.append((pins[0], path))
            continue
        if not pins and alone:
            continue
        kind = min(said) if said else None
        if not said:
            found.add("C53138 " + name)
        if not pins or len(pins) == 1 and alone and said and kinds[pins[0]][0] != "supply":
            found.add("C50101 " + name)
        if kind == "rail" and not fed and alone:
            kind = "analog"
        if len(said) == 1 or not said:
            found |= {"C50402 " + x[1] for x in pins if said and kinds[x][0] == "supply" and kind != "rail"}
        if kind == "rail" and len(said) == 1 and pins and len(fed) != 1:
            found.add("C50401 " + name)
        place.update({x[1]: key for x in pins})
    found |= {("C50402 " if kinds[x][0] == "supply" else "C50101 ") + x[1] for x, _ in left if kinds[x][1]}
    for s, path, _ in spots:
        for name, kind in s.parts.items():
            for some in PARTS[kind][1]:
                if len({place[path + name + "." + p] for p in some if path + name + "." + p in place}) > 1:
                    found.add("C50103 %s%s.%s" % (path, name, some[0]))
    if found:
        return found
    wires = {}
    for x, key in place.items():
        wires.setdefault(key, []).append(x)
    return {" ".join(sorted(v)) for v in wires.values()} | ({"open: " + " ".join(sorted(x[1] for x in pins))} if (pins := [x for x, _ in left if kinds[x][0] != "edge"]) else set())


def spot(spots, path):
    return next(point for _, p, point in spots if p == path)


def alike(got, want):
    """the answers of both in one form"""
    if any(re.match(r"[CR]\d{5} ", g) for g in got):
        return {"C53133 " + g.split()[1].split("/")[0] if g[:6] == "C53133" else g for g in got} == want
    return {g if g[:5] == "open:" else g.split(": ", 1)[1] for g in got} == want


def main():
    args = [a for a in sys.argv[1:] if a[0] != "-"]
    n, seed, start, differ, seen, accepted = int(args[0]), args[1], time.time(), 0, {}, 0
    kinds = nets.parts(FACETS)
    for k in range(n):
        r = random.Random("%s %d" % (seed, k))
        world = make(r)
        body = text(r, world)
        try:
            got = nets.Judge(nets.read(body), kinds).answer()
        except Exception as e:                                                  # a crash is an answer too, and a wrong one
            got = ["crash " + repr(e)]
        if "--cases" in sys.argv:
            print(body + "\n" + "\n".join("= " + g for g in got) + "\n")
            continue
        want = truth(world)
        if not alike(got, want):
            differ += 1
            if differ <= 5:
                print("DIFFER, case %d\n%s\n  nets.py: %s\n  opponent: %s\n" % (k, body, got, sorted(want)))
        codes = {g[:6] for g in got if re.match(r"[CR]\d{5} ", g)}
        accepted += not codes
        for c in codes:
            seen[c] = seen.get(c, 0) + 1
        if time.time() - start > 100:
            n = k + 1
            break
    if "--cases" not in sys.argv:
        print("seed %s: %d cases, %d accepted, %d differ; %s" % (seed, n, accepted, differ, " ".join("%s:%d" % x for x in sorted(seen.items()))))


if __name__ == "__main__":
    main()
