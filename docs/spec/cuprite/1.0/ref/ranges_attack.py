#!/usr/bin/env python3
"""Random boards of 2 to 8 parts for ranges.py, and its opponent ranges_attack.c, which knows no range and no rule of it.

usage: python3 -I ranges_attack.py <boards> <seed> [<tries for each board>]     compares both, prints what differs, stops after 100 s;
                                                                                 --selects: boards with two outputs on one line
       python3 -I ranges_attack.py --boards <boards> <seed>                     prints the boards with the verdicts of ranges.py
For a board that ranges.py accepts the opponent must find no point that breaks a limit; for each finding it must find one.
"""
import os
import random
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ranges                                                                   # noqa: E402

LEVEL = ("C50201", "C50302", "C50801", "level")
OHMS = [("990mohm", "1010mohm"), ("47ohm", "53ohm"), ("209ohm", "231ohm"), ("950ohm", "1050ohm"), ("4.4kohm", "5kohm"), ("9.5kohm", "10.5kohm"),
        ("42kohm", "52kohm"), ("95kohm", "105kohm"), ("950kohm", "1050kohm")]


class Maker:
    def __init__(self, seed):
        self.r, self.lines, self.nets, self.count = random.Random(seed), [], 0, 0

    def net(self):
        self.nets += 1
        return "n%d" % self.nets

    def name(self, kind):
        self.count += 1
        return "%s%d" % (kind, self.count)

    def put(self, *words):
        self.lines.append(" ".join(w for w in words if w))

    def some(self, *words):
        return self.r.choice(words)

    def supplies(self):
        """the supplies of the board, and the ones that chips can stand on"""
        r, put, some = self.r, self.put, self.some
        kind = r.choice([0, 0, 0, 0, 2, 2, 2, 3, 4, 5, 5, 6, 7, 8, 8, 9])
        amps, leak = some("i:500mA", "i:500mA", "i:100mA", "i:20mA"), lambda: some("leak:2mA", "leak:2mA", "leak:50uA", "leak:50uA", "")
        five = some("v:4.75V..=5.25V", "v:4.4V..=5.25V", "v:4.9V..=5.1V")
        three = some("v:3.2V..=3.4V", "v:3V..=3.6V", "v:3.3V")
        if kind == 0:
            put("port s1", three, amps, leak())
            return ["s1"]
        if kind == 2:
            put("port s1", some(five, "v:3V..=4.2V", "v:11V..=13V"), some("i:500mA", "i:500mA", "i:100mA"), leak())
            self.reg("s2", "s1", some("", "", "switched"), leak())
            return ["s2", "s2", "s1"]
        if kind == 3:
            put("port s1", five, amps, leak())
            put("port s2", some(three, "v:1.71V..=1.89V", "v:2.9V..=3.1V"), amps, leak(), some("", "", "sink:1mA"))
            return ["s2", "s1"]
        if kind in (4, 8):                                                      # two or three sources behind diodes, and a regulator behind these
            put("port s1", five, "i:500mA", leak())
            put("port s2", some(five, "v:3V..=4.2V"), "i:500mA", leak())
            more = r.random() < 0.2
            if more:
                put("port s5", some(five, "v:2V..=3.3V"), some("i:500mA", "i:20mA"), leak())
            put("diodes s3 s1 s2", "s5" * more, "vf:0.2V..=0.5V", some("i:1A", "i:1A", "i:60mA"), "vr:20V", some("ir:10uA", "ir:500uA"), leak())
            if kind == 4:
                return ["s3", "s3", "s1"]
            self.reg("s4", "s3", some("", "", "switched"), leak())
            return ["s4", "s4", "s3", "s1"]
        if kind in (5, 9):                                                      # a fuse or a switch, and a regulator behind it
            put("port s1", some(five, three), "i:500mA", leak())
            put("via s2 s1", some("r:0ohm..=0.5ohm", "r:20mohm..=50mohm", "r:1ohm..=2ohm"), some("i:200mA", "i:2A"), some("", "switched ir:1uA", "switched blocks ir:20uA"), leak())
            if kind == 5:
                return ["s2", "s2", "s1"]
            self.reg("s3", "s2", some("", "", "switched"), leak())
            return ["s3", "s3", "s2"]
        if kind == 6:
            put("port s1", five, "i:500mA", leak())
            self.reg("s2", "s1", "", leak())
            put("port s3", some("v:2V..=3.3V", three), some("i:10mA", "i:100mA"), some("", "leak:1uA", "leak:50uA"))
            return ["s2", "s2", "s3"]
        put("port s1", some("v:11V..=13V", "v:20V..=28V"), "i:1A", leak())
        put("port s2", three, amps, leak())
        return ["s2", "s2", "s1"]

    def reg(self, s, a, *more):
        v = " ".join(self.lines)                                                # mostly the kind that fits its input
        fits = "buckboost" if "3V..=4.2V" in v else self.some("linear", "linear", "buck")
        kind = fits if self.r.random() < 0.8 else self.some("linear", "buck", "buckboost", "boost")
        facts = {"linear": self.some("drop:0.25V", "drop:0.25V", "drop:1.1V") + self.some("", " p:0.3W", " p:1W", " p:1W", " p:2W"), "boost": "eta:0.85",
                 "buck": self.some("duty:0.9", "duty:1") + " eta:0.8", "buckboost": "eta:0.85"}[kind]
        self.put("reg", s, kind, a, "v:3.234V..=3.366V" if kind != "boost" or self.r.random() < 0.3 else "v:4.9V..=5.1V", self.some("in:1.8V..=30V", "in:1.8V..=30V",
                 "in:2.7V..=5.5V", "in:4V..=16V"), self.some("i:150mA", "i:800mA", "i:800mA", "i:50mA"), self.some("q:60uA", "q:60uA", "q:5mA"), facts, self.some("", "", "blocks"), *more)

    def pin(self, part, net, use, gate=False):
        some, out = self.some, use not in ("in", "analog")
        if gate:
            return self.put("pin", part + ".g", net, "in", some("leak:0.1uA", "leak:1uA", "leak:2uA"), some("max:20V", "max:20V", "max:12V", "max:8V"), "min:-20V",
                            some("vil:1.2V vih:2.4V", "vil:0.8V vih:2.5V", "vil:0.5V vih:2.5V", "vil:2V vih:4.5V"))
        words = [some("leak:50nA", "leak:1uA", "leak:0A"), some("max:vdd+0.3V", "max:vdd+0.3V", "max:vdd+0.3V", "max:6V", "max:6V", "max:4V", "max:vdd+4V")]
        if use == "in" or self.r.random() < 0.4:
            words.append(some("vil:0.3*vdd vih:0.7*vdd", "vil:0.3*vdd vih:0.7*vdd", "vil:0.8V vih:2V", "vil:0.8V vih:2V", "vil:1V vih:2.3V", "vil:0.2*vdd-0.1V vih:0.2*vdd+0.9V"))
        if "aout" in use:
            words.append(some("imax:10mA", "imax:25mA", "imax:1mA"))
        elif out:
            words += [some("vol:0.4V", "vol:0.1*vdd", "vol:0.2V"), some("iol:3mA", "iol:8mA", "iol:8mA", "iol:20mA"), some("", "", "imax:25mA", "imax:10mA")]
        if out and use != "od" and "aout" not in use:
            words += [some("voh:vdd-0.4V", "voh:vdd-0.4V", "voh:0.8*vdd", "voh:2.4V"), some("ioh:4mA", "ioh:8mA", "ioh:20mA")]
        if self.r.random() < 0.1:
            words.append(some("inj:0A", "inj:5mA"))
        if self.r.random() < 0.15:
            words.append(some("up:25kohm..=55kohm", "down:25kohm..=55kohm", "up0:25kohm..=55kohm", "down0:80kohm..=120kohm"))
        self.count += 1
        self.put("pin", "%s.p%d" % (part, self.count), net, use, *words)

    def res(self, a, b, big=False):
        lo, hi = self.r.choice(OHMS[3:] if big else OHMS)
        self.put("res", self.name("r"), a, b, "r:%s..=%s" % (lo, hi), self.some("p:0.1W", "p:0.1W", "p:1W", "p:1W", ""), self.some("", "", "", "", "", "i:10mA"))

    def led(self, a, b):
        self.put("diode", self.name("d"), a, b, *self.some(("vf:1.8V..=2.6V from:1mA", "i:20mA", "vr:5V", "leak:10uA"), ("vf:2.8V..=3.4V from:2mA i:20mA vr:5V", "leak:50uA"),
                                                           ("vf:0.2V..=0.45V from:0.1mA i:200mA vr:30V", self.some("leak:2uA", "leak:100uA")), ("vf:0.6V..=0.9V i:100mA vr:75V", "leak:25nA")))

    def feature(self, sup):
        r, put, some = self.r, self.put, self.some
        n = "n%d" % r.randint(1, self.nets) if self.nets and r.random() < 0.15 else self.net()     # now and then on a net of the feature before
        core, chip = "u1", some("u1", "u2")
        s, t, kind = r.choice(sup), sup[0], 10 if "--selects" in sys.argv and n in ("n1", "n2") else r.randrange(16)
        if kind == 0:                                                           # an LED at a pin, with or without its resistor
            m = self.net()
            self.pin(core, n, some("out", "out", "out", "io", "out or analog"))
            a, b = some((n, "gnd"), (n, "gnd"), (s, n))
            if r.random() < 0.15:
                self.led(a, b)
            elif r.random() < 0.5:
                self.res(a, m), self.led(m, b)
            else:
                self.led(a, m), self.res(m, b)
            if r.random() < 0.5:
                self.res(n, "gnd" if b == "gnd" else some("gnd", s), True)
                put("safe", n, "low" if b == "gnd" else some("low", "high", "high"))
        elif kind == 1:                                                         # a divider
            self.res(s, n), self.res(n, "gnd")
            self.pin(chip, n, some("analog", "analog", "in"))
        elif kind == 2:                                                         # a button
            self.pin(core, n, some("in", "in", "in", "in", "in or out"))
            a = some("gnd", "gnd", s)
            put("contact", self.name("k"), n, a, some("r:0ohm..=0.1ohm", "r:0ohm..=2ohm"), some("i:50mA", "i:50mA", "i:1mA"), some("v:12V", "v:12V", "v:3V"))
            if r.random() < 0.8:                                                # mostly its pull goes to the other side
                self.res(*(some(t, s), n) if (a == "gnd") == (r.random() < 0.85) else (n, "gnd"), True)
        elif kind == 3:                                                         # a line of a bus
            put("open_drain", n)
            for p in r.sample(["u1", "u2"], r.randint(1, 2)):
                self.pin(p, n, "od")
            for _ in range(r.choice([0, 1, 1, 1, 1, 1, 2])):
                self.res(*(some(t, t, s), n) if r.random() < 0.93 else (n, "gnd"), r.random() < 0.7)
        elif kind in (4, 5):                                                    # one chip drives the other
            a, b = r.sample(["u1", "u2"], 2)
            m = n if r.random() < 0.6 else self.net()
            self.pin(a, n, some("out", "out", "out", "io", "tri"))
            self.pin(b, m, some("in", "in", "in", "in", "in", "analog", "out"))
            if m != n:
                self.res(n, m)
            if r.random() < 0.4:
                low = r.random() < 0.6
                self.res(m, "gnd" if low else some(t, s), True)
                if r.random() < 0.5:
                    put("safe", m, "low" if low == (r.random() < 0.9) else "high")
        elif kind == 6:                                                         # a transistor that switches a load
            m, q, g = self.net(), self.name("q"), n if r.random() < 0.5 else self.net()
            self.pin(core, n, "out")
            self.pin(q, g, "in", True)
            if g != n:                                                          # a resistor before its gate
                self.res(n, g)
            if r.random() < 0.85:
                self.res(some(n, g), "gnd", True)
            put("safe", g, "low")
            self.res(s, m, r.random() < 0.7)
            put("contact", some(q, q, self.name("k")), m, "gnd", some("r:0.1ohm..=0.2ohm", "r:0ohm..=0.1ohm"), some("i:1A", "i:100mA"), "v:30V", some("", "leak:1uA", "leak:20uA"))
            if r.random() < 0.4:
                self.led(m, s)
            elif r.random() < 0.6:                                              # it pulls the gate of a transistor at the supply side
                p, k = self.name("q"), self.net()
                put("part", p, s, "i:0A..=0A")
                put("pin", p + ".g", m, "in leak:0.1uA", some("max:vdd+20V min:vdd-20V", "max:vdd+20V min:vdd-20V", "max:vdd+8V min:vdd-8V"), "vil:vdd-2.5V vih:vdd-1V")
                put("contact", some(p, self.name("k")), s, k, "r:0.1ohm..=0.2ohm i:1A v:30V", some("", "leak:1uA", "leak:20uA")), self.res(k, "gnd", True)
                if r.random() < 0.4:                                            # its body diode
                    put("diode", p + "b", k, s, some("vf:0.5V..=1.2V", "vf:0.5V..=1.2V from:1mA"), "i:1A vr:30V leak:1uA")
                if r.random() < 0.6:
                    put("safe", m, "high")
        elif kind == 7:                                                         # a level through a diode
            m = self.net()
            self.pin("u2", m, "out"), self.pin("u1", n, "in"), self.led(*some((n, m), (n, m), (m, n))), self.res(some(t, "gnd"), n, True)
        elif kind == 8:
            put("pot", self.name("p"), some(t, s), n, "gnd", some("r:8kohm..=12kohm", "r:800ohm..=1.2kohm"), "p:0.05W")
            self.pin("u1", n, some("analog", "analog", "in", "analog or out"))
        elif kind == 9:                                                         # anything between two supplies
            self.res(some(t, "gnd"), s)
        elif kind == 10:                                                        # two selects and one data line
            c, good = None, "--selects" in sys.argv and r.random() < 0.9        # good: mostly as somebody would do it who knows the rule
            for p in ("u2", "u3"):
                own = not c or good or r.random() < 0.8                                 # else both hang on one select, or this one is always selected
                c = self.net() if own else some(c, "gnd")
                self.pin(p, n, "tri")
                self.lines[-1] += " cs:" + c
                self.pin(p, c, "in")
                if own:
                    self.pin("u1", c, "out")
                    if good or r.random() < 0.8:
                        self.res(some(t, t, t, t, s) if good else some(t, s, t, s, "gnd"), c, True)
                    if not good and r.random() < 0.1:
                        put("safe", c, "low")
            self.pin("u1", n, "in")
        elif kind == 11:                                                        # an open-drain output with an LED or a pull to another supply
            put("open_drain", n)
            self.pin(chip, n, "od"), self.res(s, n), self.pin("u1", n, "in")
        elif kind == 12:                                                        # an amplifier, a resistor, a converter
            m = n if r.random() < 0.4 else self.net()
            self.pin(chip, n, some("aout", "aout", "aout", "aout or in")), self.pin("u1", m, some("analog", "analog", "analog", "in"))
            if m != n:
                self.res(n, m), put("cap", self.name("c"), m, "gnd", some("v:16V", "v:6.3V", "v:3V"))
        elif kind == 13:                                                        # an input that is tied to a supply, a pin that is one
            self.pin(chip, some(s, s, "gnd"), some("in", "in", "analog"))
            put("cap", self.name("c"), *some((s, "gnd"), (s, "gnd"), ("gnd", s)), some("v:16V", "v:6.3V", "v:4V"), some("", "", "vr:0V", "vr:1V"))
        elif kind == 14:                                                        # two transistors of which one is always open, and their load
            a, b, m = self.name("k"), self.name("k"), self.net()
            for k, x, y in ((a, s, n), (b, n, "gnd")):
                put("contact", k, x, y, some("r:0.1ohm..=0.2ohm", "r:0ohm..=0.1ohm"), some("i:1A", "i:100mA"), some("v:30V", "v:30V", "v:12V"), some("", "leak:1uA"))
                if r.random() < 0.3:
                    put("diode", k + "b", y, x, some("vf:0.5V..=1.2V", "vf:0.5V..=1.2V from:1mA"), "i:1A leak:1uA", some("vr:30V", "vr:30V", "vr:12V"))
            if r.random() < 0.8:
                put("apart", a, b)
            self.res(n, m), self.pin(chip, m, some("analog", "analog", "in"))
        else:                                                                   # a reset line: button, pull, capacitor, diode
            self.pin("u1", n, "in"), self.res(t, n, True)
            put("cap", self.name("c"), n, "gnd", some("v:16V", "v:6.3V", "v:3V"))
            if r.random() < 0.4:
                self.led(n, some(t, s))

    def board(self):
        r, some = self.r, self.some
        sup = self.supplies()
        for _ in range(1 if "--selects" in sys.argv else r.choice([1, 1, 1, 2, 2, 3])):
            self.feature(sup)
        used = {w.split(".")[0] for l in self.lines if l.startswith("pin") for w in l.split()[1:2]}
        parts = ["part %s %s %s %s %s %s" % (u, r.choice(sup) if u != "u1" and r.random() < (0.1 if "--selects" in sys.argv else 0.6) else sup[0],
                                          some("i:1mA..=10mA", "i:0mA..=18mA", "i:20mA..=60mA", "i:0A..=100uA sleep:0A..=1uA"), "program" if u == "u1" else "",
                                          some("inj:5mA", "inj:5mA", "inj:5uA", "inj:0.5mA", ""),
                                          some("", "", "", "", "most:20mA", "most:60mA", "most:80mA") + " " + some("low:1.71V", "low:2.7V", "low:2.7V", "low:2V", "low:3V", "low:4.5V", "low:2.7V", "")) for u in sorted(used) if u[0] == "u"]
        first = [l for l in self.lines if l.split()[0] in ("port", "reg", "via", "diodes")]
        rest = [l for l in self.lines if l not in first]
        first = [l + some("", " sink:1mA", " sink:1mA", " sink:10uA") * (l.startswith("port") and "sink:" not in l) for l in first]
        lines = first + parts + rest
        if r.random() < 0.1 and len(sup) > 1:
            lines.append("group g1 " + " ".join(sorted(set(sup))))
        if r.random() < 0.1:
            nets = [x for x in ["n%d" % k for k in range(1, self.nets + 1)] if any(x in l.split() for l in lines)]
            lines.append("require q1 " + some("%s.i <= %s" % (r.choice(sup), some("10mA", "50mA", "100mA")), "%s.v %s" % (r.choice(sup), some("<= 5V", "<= 3.4V", ">= 3V", ">= 4.5V")),
                                              "%s.v <= %s" % (r.choice(nets or sup), some("0.5V", "3.4V", "5V"))))
        if r.random() < 0.05 and self.nets:
            lines.append("leaves n%d" % r.randint(1, self.nets))
        if r.random() < 0.35:
            self.change(lines, len(first))
        lines = [" ".join(l.split()) for l in lines]
        for nets, links in ranges.read(lines).clusters:                         # how many corners a group has: no more than a few thousand
            size = 2 ** (len(nets) + sum(bool(l.r) and l.r[0] != l.r[1] for l in links) + sum(l.kind == "low" and l.pin.uses != ["in"] for l in links))
            for l in links:
                size *= 1 + (l.kind in ("diode", "clamp")) * (len(set(l.vf)) + 2 * (l.start > 0)) if l.vf else 1
            if size > 4000:
                self.lines, self.nets, self.count = [], 0, 0
                return self.board()
        return lines

    def change(self, lines, first):
        """one mistake: a wire moved, a value ten times off, a part or a number missing"""
        r, k = self.r, self.r.randrange(4)
        where = [i for i in range(first, len(lines)) if lines[i].split()[0] in ("res", "pin", "diode", "contact", "cap")]
        if not where:
            return
        i = r.choice(where)
        w = lines[i].split()
        nets = sorted({x for l in lines for x in l.split() if x[0] == "n" and x[1:].isdigit()} | {"gnd"} | {l.split()[1] for l in lines[:first]})
        if k == 0:
            w[2] = r.choice([n for n in nets if w[0] == "pin" or n != w[3]])
        elif k == 1:
            j = r.choice([j for j in range(len(w)) if ":" in w[j] and w[j][0] in "rlivp"] or [-1])
            if j >= 0 and "vdd" not in w[j]:
                key, v = w[j].split(":")
                f = r.choice([ranges.F(1, 10), ranges.F(10)])
                w[j] = key + ":" + "..=".join("%s%s" % (float(ranges.num(x) * f) if ranges.num(x) else 0, "ohm" if "ohm" in x else x[-1]) for x in v.split("..="))
                w[j] = w[j] if "e" not in w[j].split(":")[1] else key + ":" + v
        elif k == 2:
            lines.pop(i)
            return
        else:
            j = r.choice([j for j in range(len(w)) if ":" in w[j] and not w[j].startswith(("r:", "vf:", "from:", "cs:"))] or [-1])
            if j >= 0:
                w.pop(j)
        lines[i] = " ".join(w)


def verdicts(lines):
    return ranges.report(ranges.read(lines), True)


def names(findings):
    """(code, where) of each finding; the three codes about levels count as one"""
    return {("level" if c in LEVEL else c, who) for c, who in findings}


def compare(boards, attack, tries, count, talk):
    """both programs on some boards"""
    found, saids = attack(boards, tries), [verdicts(b) for b in boards]
    mines = [names((v.split()[1], v.split()[2].rstrip(":")) for v in said if v.startswith("broken")) for said in saids]
    longer = [k for k in range(len(boards)) if mines[k] - found[k] or saids[k] == ["holds"]]    # accepted, or a finding without a point
    for k, more in zip(longer, attack([boards[k] for k in longer], 10 * tries)):
        found[k] |= more
    for b, said, mine, real in zip(boards, saids, mines, found):
        blank, short = any(v.startswith("open") for v in said), any(x in v for v in said for x in ("nothing limits", "C50301", "C50303"))
        missed = real - mine if not mine and not blank else set()               # accepted, and yet a point breaks something
        alone = set() if short and mine & real else mine - real                 # refused without a point; after a short nothing else is certain
        for key, n in (("boards", 1), ("open", blank), ("refused", bool(mine) and not blank), ("accepted", said == ["holds"]),
                       ("findings", len(mine)), ("accepted but broken", bool(missed)), ("findings without a point", len(alone))):
            count[key] = count.get(key, 0) + n
        for what, x in (("BROKEN", missed), ("NO POINT", alone)):
            if x and talk:
                print("%s %s\n  %s\n  = %s\n" % (what, sorted(x), "\n  ".join(b), "\n  = ".join(said)))


def main():
    args = [a for a in sys.argv[1:] if a[0] != "-"]
    n, seed, tries, start, count = int(args[0]), int(args[1]), int((args + ["3000"])[2]), time.time(), {}
    if "--boards" in sys.argv:
        for k in range(n):
            b = Maker("%d %d" % (seed, k)).board()
            print("\n".join(b + ["= " + v for v in verdicts(b)]) + "\n")
        return
    if os.environ.get("RANGES"):                                                # another version of the judge, for ranges_wrong.py
        exec(compile(open(os.environ["RANGES"]).read(), "ranges", "exec"), ranges.__dict__)
    with tempfile.TemporaryDirectory() as tmp:
        exe, file = os.path.join(tmp, "attack"), os.path.join(tmp, "boards")
        subprocess.run(["gcc", "-O2", "-w", "-o", exe, os.path.join(HERE, "ranges_attack.c"), "-lm"], check=True)

        def attack(some, tries):
            """for each board the limits that a point breaks"""
            with open(file, "w") as f:
                f.write("\n\n".join("\n".join(b) for b in some) + "\n")
            out = subprocess.run([exe, file, str(tries), str(seed)], capture_output=True, text=True, check=True)
            count["points"] = count.get("points", 0) + int(out.stderr.split()[0])
            return [names(x.split(":") for x in line.split() if x != "-") for line in out.stdout.splitlines()]
        for k in range(0, n, 10):
            if time.time() - start > 100:                                       # no run is longer than two minutes
                break
            compare([Maker("%d %d" % (seed, i)).board() for i in range(k, min(n, k + 10))], attack, tries, count, True)
    print("seed %d: %s" % (seed, ", ".join("%d %s" % (v, k) for k, v in count.items())))


if __name__ == "__main__":
    main()
