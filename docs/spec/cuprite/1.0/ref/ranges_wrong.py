#!/usr/bin/env python3
"""Wrong versions of ranges.py, each with one plausible mistake. Every one must give another verdict on at least five boards of
ranges.txt, and on one of these boards the opponent (ranges_attack.c) must show that the right version is right.

usage: python3 -I ranges_wrong.py [<first> <last>]      tries the versions with these numbers, all without them
"""
import os
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ranges                                                                   # noqa: E402
import ranges_attack                                                            # noqa: E402

WRONG = [
    ("a pin leaks only into its net, never out of it", "for x in {*leak[n]}]", "for x in {leak[n][1]}]"),
    ("a supply that is off is at 0 V, whatever feeds it", "max(v.values()), fed.get(s.n, NO)))", "NO))"),
    ("a supply that is off is at 0 V also when no part stands on it", "NO if s.n in self.taken and not lifts else", "NO if not lifts else"),
    ("a supply that is off can have any voltage, also when nothing feeds it", "max(v.values()), fed.get(s.n, NO)))", "max(v.values())))"),
    ("a resistor to ground holds an empty supply at 0 V, however large it is", "max(NO, into[s.n]) * way)", "NO)"),
    ("an empty supply never stands above its own largest voltage", "self.high[s.n] if s.n in self.taken else HUGE", "self.high[s.n]"),
    ("a regulator takes nothing from a supply on which nothing else stands", 's.kind[0] in "lb" or s.kind == "via" and', 's.kind == "via" and'),
    ("a diode also carries current backwards", "if not back else ()", "if True else ()"),
    ("the current of an LED is taken at its largest forward voltage", "[None, *sorted(set(l.vf))]", "[None, l.vf[1]]"),
    ("below the first current of its table a diode is taken as open", '["zero", "cur"] * (l.start > 0)', "[]"),
    ("a diode that can conduct is never taken as open", 'if r.shut <= stops[""] | stops["zero"] & stops["cur"]]', "if not r.shut]"),
    ("resistors are taken at their middle value", "sorted(set(l.r)) for l in use]", "[(l.r[0] + l.r[1]) / 2] for l in use]"),
    ("an output that is high stands at its supply", "max(NO, s - p.voh(s)) if p.voh", "NO if p.voh"),
    ("an output that is low can push current into its net", "[self.bound(released, {}, stops[0])]", "[self.bound([links], {}, stops[0])]"),
    ("a contact is always closed", '[(l.n + " open", [], None), (l.n + " closed", [l], None)]', '[(l.n + " closed", [l], None)]'),
    ("the input current of a regulator is left out", "if s.vf else (1, 1)", 'if s.vf else (1, int(s.kind == "via"))'),
    ("the losses of a switching regulator are left out", "(ratio, ratio / s.eta) if s.eta", "(ratio, ratio) if s.eta"),
    ("the dropout of a regulator is left out", "u - s.drop if s.drop", "u if s.drop"),
    ("what an output gives is not taken from its supply", "lambda l: w.get(l.a, 0) - w.get(l.b, 0))", 'lambda l: (w.get(l.a, 0) - w.get(l.b, 0)) * (l.kind != "high"))'),
    ("a pin with a stated injection current stands any current", '(amps, p.inj, "A")', '(amps, None, "A")'),
    ("a part without supply takes no current from a net", 'l.kind == "clamp" and roof > volt[l.b] + l.vf[0]]', 'l.kind == "clamp" and l.b in self.on and roof > volt[l.b] + l.vf[0]]'),
    ("all ports are always plugged in", '* (not fed or s.kind == "port" or s.switched)]', "* (not fed or s.switched)]"),
    ("a processor drives its pins from the first moment on", "* bool(p.part.program and (acts or start or later))", "* bool(p.part.program and not acts and (start or later))"),
    ("the pulls of a processor count before the program sets them", '[(name + " waits", start, p)]', '[(name + " waits", later, p)]'),
    ("a level that has to be high may as well be low", 'x, text = low if level == "low" else high if level else', 'x, text = low if level else'),
    ("a level that follows the supply is read at the largest supply", "s, key = volt.get(q.part.sup, NO),", "s, key = self.high.get(q.part.sup, NO),"),
    ("an output holds its level at any current", "p.net, amps, stated if read else None,", "p.net, amps, None,"),
    ("the parts of a supply are added up at their smallest currents", "NO) for s in volt} for k in (0, 1)]", "NO) for s in volt} for k in (0, 0)]"),
    ("a current into a supply that is off is not looked at", "if s.n not in self.on and into[s.n] < HUGE:", "if False:"),
    ("a current into a supply that is on is not looked at", "n, -low[s.n], s.sink", "n, NO, s.sink"),
    ("of two supplies behind diodes only one carries the load", "(len(self.on & {*s.src}) == 1, ratio <= 1) if s.vf", "(len(self.on & {*s.src}) == 1, len(self.on & {*s.src}) == 1) if s.vf"),
    ("the reverse current of a diode in front of a supply is left out", "back = sum(x.ir or NO for", "back = sum(NO for"),
    ("a fuse drops no voltage", "self.fall = {s.n: s.r[1] *", "self.fall = {s.n: NO *"),
    ("two outputs that both can let go may share a net", "any(not {p.cs, q.cs} <= {*over} or over[p.cs] & over[q.cs] for (p, _), (q, _) in combinations(act, 2))",
     'len(act) > 1 and not all(u in ("tri", "io") for _, u in act)'),
    ("a diode or capacitor the wrong way round stands as much", "-lo, l.v if l.vr is None else l.vr,", "-lo, l.v,"),
    ("a potentiometer stands in its middle", 'for k, track in [(k, b.links[-1]) for k in (1, 3)]:\n                link("wiper", args[0] + ".wiper", args[k], args[2], r=(NO, r.r[1] / 4), track=track)',
     'for k in (1, 3):\n                link("res", args[0] + ".half", args[k], args[2], r=(r.r[0] / 2, r.r[1] / 2), p=F(1))'),
    ("a pin with two uses is looked at in its first alone", "for uses in product(*[p.uses for p in pins]):", "for uses in product(*[p.uses[:1] for p in pins]):"),
    ("supplies that belong together may be on alone", "len({s in self.on for s in sup}), 1,", "len({s in self.on for s in sup}), 2,"),
    ("a missing number is passed over", "self.lack.update([", "[].extend(["),
    ("an input may read the other level than the output gives", "level = now.get(n, near[0] if len(near) == 1 else", "level = (None if near else"),
    ("a line of open-drain outputs may be low when all let go", '"high" if only and self.up and not push else None)', "None)"),
    ("a line of open-drain outputs is high also while the supply of its pull is off", "self.up = far & self.on or not far & {*self.b.sup}", "self.up = True"),
    ("a key need not change what an input reads", "shut == open_ in ({(True, False)}, {(False, True)})", "False"),
    ("behind a resistor a net is not driven", "b.over, b.near = {n: over({n}) for n in free}", "b.over, b.near = {n: {n} for n in free}"),
    ("a transistor can be closed while no program drives its gate", '[(l.n + " waits", [], l)] * ruled', '[(l.n + " waits", [l], l)] * ruled'),
    ("a regulator lets current flow back into its source", 'max(low[s.n], NO if s.kind != "via" else low[s.n])', "low[s.n]"),
    ("what feeds a supply that is off stays there", "into[a] + max(NO, into[s.n])", "into[a]"),
    ("both transistors of a bridge can be closed", "and not both:", ":"),
    ("an input that is tied to a supply is not looked at", 'if r.uses == ["in"] and r.net in ("gnd", *b.sup):', "if False:"),
    ("a linear regulator may burn what it likes", 'if s.kind == "linear" else NO', "if False else NO"),
    ("the least voltage of a supply pin counts while the supply is off", 'for n in ("gnd", *self.on) for p in self.b.at[n]', "for n in volt for p in self.b.at[n]"),
    ("an amplifier stands at ground or at its supply, nowhere between", '((name + " " + l.kind) * (p.use != "aout")', '((name + " " + l.kind)'),
    ("two parts of a group that float stand at one voltage", "for zs in product(*[{NO, *(tops[n] for n in some)} for some in loose])", "for zs in [(z,) * len(loose) for z in {NO, *tops.values()}]"),
    ("whether a diode can be open is asked at each end of a supply alone", "self.stops.setdefault((self.on, nets, way.name), (defaultdict(set), defaultdict(set)))", "(defaultdict(set), defaultdict(set))"),
    ("a net is cut off at its supply before a difference is taken", "V={**volt, **V, **{n: z for some, z in zip(loose, zs) for n in some}},",
     "V={**volt, **{n: min(max(v, NO), roof) for n, v in [*V.items(), *((n, z) for some, z in zip(loose, zs) for n in some)]}},"),
    ("two outputs on one select may share a net", " or over[p.cs] & over[q.cs] for", " for"),
    ("a board may call the wrong level of a select safe", '{x, "high" if (n, True) in selects else x}', "{x}"),
    ("a select is judged by the last output that it releases", "if (n, True) in selects else x}", "if dict(selects).get(n) else x}"),
    ("what a diode or a transistor leaks while it blocks is left out", "if l.leak and l.id not in way.on]", "if False]"),
    ("the pins of a part are looked at one by one alone", '("clamp", p.inj)) if x is not None]', '("clamp", p.inj)) if False]'),
    ("a chip without its supply has no pulls", ' + [(name + " pulls", later, p)] * bool(later and not p.part.program)', ""),
    ("the pull of a processor holds also while a converter reads its pin", 'bool(p.part.program and p.use == "analog" and later)', "0"),
    ("a switch that is open lets nothing through", " + (s.ir or NO) * bool(self.on & {*s.src})", ""),
    ("no diode leaks into a source that is on", ".items())) - back", ".items()))"),
    ("a stated limit counts only beyond what the pins of the board leak", 'if lifts else s.leak, "A")', 'if lifts else None, "A")'),
    ("of two pins of a processor on one net only one pulls", 'for k in {"up", "down", "up0", "down0"} & set(keys):',
     'for k in {k for k in {"up", "down", "up0", "down0"} & set(keys) if not any(l.kind == "pull" and r.net in (l.a, l.b) and l.pin.part is r.part for l in b.links)}:'),
    ("nobody asks what holds a select while supplies rise", "        self.rise(fed)\n", ""),
    ("any pull of a select will do, wherever it goes", "for y in {min(least(v), top), top}]", "for y in {top}]"),
    ("a boost holds its source up", "if c.eta and not c.duty else v[c.n]", "if False else v[c.n]"),
    ("the supply in front of a part may come later than it", "NO if not c else (getattr", "NO if True else (getattr"),
    ("the least supply of a part is not asked for", "if (miss > 0 or x == \"high\" and not s) and self.need(p.part, \"low\") is not None:", "if miss > 0 and p.part.low:"),
]


def version(old, new):
    text = open(os.path.join(HERE, "ranges.py")).read()
    assert text.count(old) == 1, (text.count(old), old)
    space = {"__name__": "wrong"}
    exec(compile(text.replace(old, new), "wrong", "exec"), space)
    return lambda lines: space["report"](space["read"](lines), True)


def boards():
    text = open(os.path.join(HERE, "ranges.txt")).read()
    for chunk in ranges.re.split(r"\n\s*\n", ranges.re.sub(r"[ \t]*#.*", "", text)):
        lines = [line for line in chunk.splitlines() if line.strip()]
        if lines:
            yield [x for x in lines if x[0] != "="], [x[1:].strip() for x in lines if x[0] == "="]


def main():
    first, last = (int(a) for a in (sys.argv[1:] + [0, len(WRONG) - 1])[:2]) if len(sys.argv) != 2 else (int(sys.argv[1]),) * 2
    every, unseen = list(boards()), 0
    with tempfile.TemporaryDirectory() as tmp:
        exe, file = os.path.join(tmp, "attack"), os.path.join(tmp, "board")
        subprocess.run(["gcc", "-O2", "-w", "-o", exe, os.path.join(HERE, "ranges_attack.c"), "-lm"], check=True)
        for k, (name, old, new) in list(enumerate(WRONG))[first:last + 1]:
            judge, seen, shown = version(old, new), 0, False
            for lines, want in every:
                got = judge(lines)
                if got == want:
                    continue
                seen += 1
                if not shown:                                                   # who is right? ask for a point
                    mine, right = [ranges_attack.names((v.split()[1], v.split()[2].rstrip(":")) for v in x if v[:6] == "broken") for x in (got, want)]
                    with open(file, "w") as f:
                        f.write("\n".join(lines) + "\n")
                    out = subprocess.run([exe, file, "30000", "1"], capture_output=True, text=True, check=True).stdout.split()
                    real = ranges_attack.names(x.split(":") for x in out if x != "-")
                    shown = bool((right - mine) & real or mine - right and not (mine - right) & real) or len(got) < len(want) and "open" in str(want)
                if seen >= 5 and shown:
                    break
            unseen += seen < 5 or not shown
            print("%2d %s: %d boards%s" % (k, name, seen, "" if shown else ", and no point shows it"), flush=True)
    print("%d wrong versions, %d not seen" % (last + 1 - first, unseen))


if __name__ == "__main__":
    main()
