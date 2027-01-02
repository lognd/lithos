#!/usr/bin/env python3
"""The second opinion on one_shot_bodies.py: every way through every body by itself. It is handles_paths.py with the kind `OneShot`, and it
shares nothing with the first judge. Beside the names a way has the list of the channels that are armed and that nobody has decided about,
each with the events that were cleared since. Behind it stands the writer of random programs. Python 3, standard library only.

usage: python3 -I one_shot_paths.py <file.qz>               one line for each finding
       python3 -I one_shot_paths.py --check <vectors>       the comparison that one_shot_bodies.py makes
       python3 -I one_shot_paths.py --random <seed> <n>     compares both on n random programs: the same are accepted, and each place that is
                                                            named here is named there. Behind a finding the first judge can name more, for it
                                                            does not know which states of two channels belong together; these are counted
"""
import collections
import os
import random
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import handles_paths as hp                                           # noqa: E402

hp.KINDS["OneShot"] = ("Safe", "Armed")
hp.OPS.update({("OneShot", "arm"): ("&mut", ("Safe",), {"ok": "Armed", "Used": "Safe"}, None),
               ("OneShot", "fire"): ("&mut", ("Armed",), {"ok": "Safe", "Lapsed": "Safe"}, "end"),
               ("OneShot", "disarm"): ("&mut", ("Safe", "Armed"), {"ok": "Safe"}, None)})
OPEN = "~open"                                                       # a name that no program has: ({(the channel, the events cleared)}, "const")
CLAIMED, OP_WAITS = hp.claimed, hp.Program.op_waits


def claimed(n):
    _, at, path, split, _ = n
    return ("hand", at, [("own", "OneShot", None, path, "Safe")]) if re.fullmatch(r"pyro_\w+", path) and not split else CLAIMED(n)


hp.claimed = claimed


class Program(hp.Program):
    def __init__(self, text):
        """the modes are cut out of the text first, their place stays empty"""
        self.modes = []
        for m in re.finditer(r"^mode +(\w+)( +entry)? *\{([^}]*)\}", text, re.M):
            here = lambda i: (text.count("\n", 0, i) + 1, i - text.rfind("\n", 0, i))
            lists = {w: [(k.group(), here(m.start(3) + part.start(1) + k.start())) for k in re.finditer(r"\w+", part.group(1))]
                     for w in ("stops", "arms") for part in re.finditer(r"\b%s *\[([^\]]*)\]" % w, m.group(3))}
            self.modes.append((bool(m.group(2)), lists.get("stops", []), lists.get("arms", [])))
            text = text[:m.start()] + re.sub(r"[^\n]", " ", m.group()) + text[m.end():]
        super().__init__(text)
        self.names[OPEN] = (frozenset(), "const")
        self.made = {}                                               # {the place where one of several channels comes out: these}

    @staticmethod
    def op_waits(n, how=("stop", "end")):
        return n[3] == "fire" and "end" in how or OP_WAITS(n, how)

    def heading(self, f):
        super().heading(f)
        for p in f["params"]:
            if p["kind"] == "OneShot" and (p["how"] == "shared" or self.keeps(f) and p["how"] == "own") and set(hp.wanted(p)) != {"Safe"}:
                self.found.add(("Q20001", p["at"]))

    def arms(self, g, x):
        """whether a call of g can arm its parameter x"""
        if g["body"]:
            return any(n["name"] == g["name"] and y == x for n, y, _ in self.arming)
        p = next(p for p in g["params"] if p["name"] == x)
        if p["how"] == "own":
            return bool(g["gives"]) and g["gives"]["kind"] == "OneShot" and "Armed" in hp.wanted(g["gives"])
        return p["post"] is not None and any(s == "_" or s != "same" and "Armed" in s for s in [p["post"]] + [s for _, s in p["exits"]])

    def run(self):
        self.arming = []                                             # filled again and again, until no call leads to another `arm`
        for n in self.items:
            if n[0] == "shared" and n[3]["kind"] == "OneShot" and set(hp.wanted(n[3])) != {"Safe"}:
                self.found.add(("Q20001", n[3]["at"]))
        while True:
            before = len(self.arming)
            found = super().run()
            if len(self.arming) == before:
                break
        for m in [m for m in self.modes if m[0]]:
            self.found |= {("Q34717", at) for _, at in m[2]}
        for n in self.items:
            if n[0] != "begin":
                continue
            f = self.fns[n[2]]
            left = list(f["params"])
            for label, _, e, _ in n[3]:
                p = next(p for p in left if label in (None, p["name"]))
                left.remove(p)
                for entry, stops, arms in self.modes or [(True, [], [])]:
                    if p["kind"] == "OneShot" and n[2] not in [x for x, _ in stops] and (entry or e[2] not in [x for x, _ in arms]):
                        self.found |= {("Q34717", at) for g, x, at in self.arming if g is f and x == p["name"]}
        return found


class Body(hp.Body):
    def value(self, n, st, limits):
        if n[0] == "wait" and n[3] and n[2][0][0] == "name" and self.see(n[2][0][2], st, n[1]) == ("event",):
            st = {**st, OPEN: (frozenset(x for x in st[OPEN][0] if n[2][0][2] not in x[1]), "const")}
        return super().value(n, st, limits)

    def fails(self, n, st):
        return n[0] == "op" and n[3] in ("arm", "fire") or super().fails(n, st)

    @staticmethod
    def without(st, event, clear=False):
        """the event is used by somebody, or it is cleared"""
        return {**st, OPEN: (frozenset((c, e | {event} if clear else e - {event}) for c, e in st[OPEN][0]), "const")}

    def call(self, n, st, limits):
        out = super().call(n, st, limits)
        if n[0] == "op" and self.see(n[2], st, n[1]) == ("event",):
            return [(way, self.without(e, n[2], n[3] == "clear"), got) for way, e, got in out]
        return out

    def whose(self, c):
        """the names of the parameters that the channel c can have come as"""
        if c[0] == "made" and isinstance(c, tuple):
            return sorted({x for y in self.p.made.get(c, ()) for x in self.whose(y)})
        return [c[1] if isinstance(c, tuple) else c]                     # a tuple: it comes out of a `lock`

    def refused(self, n, f, op, hands, st):
        end = False
        for how, kind, states, x, _, p in hands:
            v = self.see(x, st, n[1])
            if kind == "OneShot" and how != "&" and "Safe" in states and (op == "arm" or f and self.p.arms(f, p["name"])):
                for c in self.whose(v[3] if len(v) == 5 else x):
                    if (self.f, c, n[1]) not in self.p.arming:
                        self.p.arming.append((self.f, c, n[1]))
            if kind != "OneShot" or len(v) != 5:
                continue
            if how != "&" and set(states) == {"Armed"} and v[4] == "Armed" and any(c == v[3] for c, _ in st[OPEN][0]):
                self.bad.add(("Q34716", n[1]))
                end = True
        return super().refused(n, f, op, hands, st) or end

    def called(self, n, f, op, ways, hands, st, limits, loan):
        out = []
        if f and f["gives"] and f["gives"]["kind"] == "OneShot":
            self.p.made["made", n[1]] = [st[x][3] for how, kind, _, x, _, _ in hands if how == "own" and kind == "OneShot"]
        for way, e, got in super().called(n, f, op, ways, hands, st, limits, loan):
            for how, kind, _, x, _, _ in hands:
                if kind == "OneShot" and how != "&" and len(st[x]) == 5:
                    c = st[x][3]
                    rest = frozenset(y for y in e[OPEN][0] if y[0] != c)
                    e = {**e, OPEN: (rest | {(c, frozenset())} if e[x][4] == "Armed" else rest, "const")}
                elif kind == "event":
                    e = self.without(e, x)
            for v in got[2] if got and got[0] == "hand" else ():
                if v and v[1] == "OneShot" and v[4] == "Armed":
                    e = {**e, OPEN: (e[OPEN][0] | {(v[3], frozenset())}, "const")}
            out.append((way, e, got))
        return out


def edited(text, edit):
    """as in handles_paths.py, but the statement may hold a block with statements of its own"""
    place, new = edit.split(" ", 1)
    t, deep = hp.Text(text), 0
    k = t.at.index(tuple(map(int, place.split(":"))))
    while deep or t.w[k] != ";":
        deep += (t.w[k] == "{") - (t.w[k] == "}")
        k += 1
    line, column = t.at[k]
    lines = text.split("\n")
    lines[line - 1] = lines[line - 1][:column] + " " + new + lines[line - 1][column:]
    return "\n".join(lines)


def same(ways):
    """as in handles_paths.py, but a value that comes out of a `catch` can be a list of channels"""
    out = {}
    for w in ways:
        out.setdefault((w[0], frozenset(w[1].items()), repr(w[2:])), w)
    return list(out.values())


hp.Program, hp.Body, hp.edited, hp.same = Program, Body, edited, same


# ---- random programs
HEADS = """fn ready() -> bool;
fn note(k: u8);
fn volts() -> void!Low;
fn nap() waits;
fn signals(e: event);
fn shot(s: &mut OneShot[Armed -> Safe]) -> bool;
fn both(a: &mut OneShot[Armed -> Safe, on error -> Armed], b: &mut OneShot[Armed -> Safe, on error -> Safe]) -> void!Lapsed waits to its end;
fn ready_up(s: &mut OneShot[Safe -> Armed, on error | cancelled -> Safe]) -> void!Used waits;
fn rest(s: &mut OneShot[Safe]) -> void!Low waits;
fn look(s: &OneShot) -> bool;
fn off(s: &mut OneShot[_ -> Safe]);
fn turn(s: &mut OneShot[Safe -> Armed, on none -> Armed]) -> ?u8;
"""
RAISE = """fn prepare(s: &mut OneShot[Safe -> Armed, on error -> Safe]) -> void!(Used | Low) {
    try s.arm(hold: 10s);
    %s
}
"""
SHOOT = """%sfn shoot(s: &mut OneShot[Safe], go: event) -> void!(Used | Lapsed) {
    try s.arm(hold: 10s);
    %s
    go.clear();
    await go;
    try s.fire(for: 50ms);
}
"""


class Gen:
    """Programs that arm and fire in many orders, most of them nearly right."""
    def __init__(self, r):
        self.r, self.loop, self.clean = r, 0, 0

    def program(self):
        r = self.r
        if r.random() < .15:
            return self.shape()
        self.two, kind = r.random() < .25, r.random()
        self.names = ["a", "b"] if self.two else ["sq"]
        self.task, own = kind < .7, ""
        if r.random() < .15:
            own += RAISE % r.choice(["if ready() { return error.Low; }", "volts() catch { s.disarm(); return error.Low; };", "errdefer s.disarm(); try volts();",
                                     "if ready() { s.disarm(); return error.Low; }"])
        if r.random() < .15:
            own += SHOOT % (r.choice(["pub ", ""]), r.choice(["defer s.disarm();", "", "errdefer s.disarm();"]))
        self.own = own
        self.errors = "Low | Used | Lapsed | Timeout"
        if self.task:
            odd = r.random() < .05
            head = "task f(%s, go: event, alt: event)" % ", ".join("%s: OneShot[%s]" % (n, "Safe | Armed" if odd else "Safe") for n in self.names)
        else:
            self.two, self.names = False, ["sq"]
            head = "fn f(sq: &mut OneShot[%s], go: event, alt: event) -> void!(%s)" % (r.choice(
                ["Safe", "Armed -> Safe, on error | cancelled -> Safe", "Safe -> Armed, on error | cancelled -> Safe", "_ -> Safe, on error | cancelled -> Safe", "Armed"]), self.errors)
        body = head + " {\n" + "".join("    %s\n" % x for x in self.plan(3)) + "}\n"
        if not self.task:                                               # a reference is passed on as it is
            body = body.replace("&mut sq)", "sq)").replace("&mut sq,", "sq,")
            if not re.search(r"await|nap|sleep|shoot|rest|ready_up", body):
                body = body.replace("error | cancelled ->", "error ->")
        text = own + body
        used = [x for x in HEADS.splitlines() if re.search(r"\b%s\b" % re.match(r"fn (\w+)", x).group(1), text)]
        around = ""
        if self.task and r.random() < .5:
            around = self.around()
        return ("error Bad = Low;\n" if "Low" in "".join(used) + text else "") + "\n".join(used) + "\n" * bool(used) + text + around

    def shape(self):
        """Forms that the other programs seldom have, each in many dresses."""
        r = self.r
        pick = lambda *x: r.choice(x)
        d = pick("defer sq.disarm();", "defer sq.disarm();", "")
        arm, fire = "sq.arm(hold: %ds) catch return;" % r.randint(2, 20), "sq.fire(for: %dms) catch %s;" % (r.randint(1, 90), pick("return", "return", "{ note(1); }"))
        wait = "await go within %ds catch %s;" % (r.randint(1, 9), pick("return", "return", "{ sq.disarm(); return; }"))
        note, sig = "fn note(k: u8);", "fn signals(e: event);"
        k = r.randrange(11)
        if k > 7:
            return self.moved(r, pick)
        if k == 0:                                                      # somebody signals behind the clear
            body, heads = [arm, d, "go.clear();", pick("go.signal();", "signals(go);", "if ready() { go.signal(); }", "if ready() { signals(go); }", "alt.signal();"), pick("", "", "go.clear();"), wait, fire], [note, sig, "fn ready() -> bool;"]
        elif k == 1:                                                    # an await in a cleanup
            inner = "await go within 1s catch { note(2); };"
            body, heads = [arm, d, pick("go.clear();", "go.clear();", ""), pick("if ready() { defer { %s } note(3); }", "{W} { defer { %s } sleep(1ms); } catch { return; }".replace("{W}", "within 1s"), "for i in 0..2 { defer { %s } }") % inner, fire], [note, "fn ready() -> bool;"]
        elif k == 2:                                                    # a fire in a cleanup
            body, heads = [arm, pick("go.clear();", "go.clear();", ""), pick(wait, wait, ""), pick("defer { sq.fire(for: 5ms) catch { note(4); }; }", "defer { sq.fire(for: 5ms) catch { note(4); }; }", "errdefer { sq.disarm(); }"), "note(5);"], [note]
        elif k == 3:                                                    # a shared channel
            state = pick("Safe", "Safe", "Safe | Armed", "Armed", "_")
            use = pick("s.disarm();", "s.arm(hold: 1s) catch { note(1); };", "s.arm(hold: 1s) catch { return; }; s.disarm();")
            return "%s\n%s%s(s: shared OneShot[%s]) {\n    lock s { %s }\n}\n" % (note, pick("fn ", "task ", "fn "), pick("check", "look", "test"), state, use)
        elif k == 4:                                                    # a stopped call, and its error, leave other states
            a, b = pick(("Safe", "Armed"), ("Armed", "Safe"), ("Safe", "Safe"))
            heads = ["fn ready_up(s: &mut OneShot[Safe -> Armed, on error -> %s, on cancelled -> %s]) -> void!Used waits;" % (a, b), note]
            body = [pick("ready_up(&mut sq) within 1s catch return;", "within 1s { ready_up(&mut sq) catch %s; } catch { return; }" % pick("return", "{ sq.disarm(); return; }"),
                         "match (ready_up(&mut sq) within 1s) { ok => { }, error.Used => %s, error.Timeout => %s }" % (pick("return", "{ sq.disarm(); return; }"), pick("return", "{ sq.disarm(); return; }"))), d, "go.clear();", wait, fire]
        elif k == 5:                                                    # two channels in one call, each with its own states
            e, f = pick(("Armed", "Safe"), ("Safe", "Armed"), ("Safe", "Safe"))
            heads = ["fn both(a: &mut OneShot[Armed -> Safe, on error -> %s], b: &mut OneShot[Armed -> Safe, on error -> %s]) -> void!Lapsed waits to its end;" % (e, f)]
            body = ["sq.arm(hold: 9s) catch return;", "b.arm(hold: 9s) catch { sq.disarm(); return; };", "go.clear();", "await go within 1s catch { sq.disarm(); b.disarm(); return; };",
                    "both(&mut %s, &mut %s) catch %s;" % (pick(("sq", "b"), ("b", "sq")) + (pick("return", "{ sq.disarm(); return; }", "{ b.disarm(); return; }"),))]
            return "\n".join(heads) + "\ntask f(sq: OneShot[Safe], b: OneShot[Safe], go: event) {\n" + "".join("    %s\n" % x for x in body) + "}\n"
        elif k == 6:                                                    # two channels, two decisions
            heads, two = [], ["sq.arm(hold: 9s) catch return;", "defer sq.disarm();", "b.arm(hold: 9s) catch return;", "defer b.disarm();"]
            body = two + [pick("go.clear();", "go.clear();", "alt.clear();"), pick("", "alt.clear();"), "await %s within 1s catch return;" % pick("go", "go", "alt"), pick("sq", "b") + ".fire(for: 5ms) catch return;",
                          pick("", "go.clear(); await go within 1s catch return;"), pick("sq", "b") + ".fire(for: 5ms) catch return;"]
            return "task f(sq: OneShot[Safe], b: OneShot[Safe], go: event, alt: event) {\n" + "".join("    %s\n" % x for x in body if x) + "}\n"
        else:                                                           # a look through a `&`
            heads = ["fn closed(s: &OneShot%s) -> bool;" % pick("[Armed]", "[Armed]", "", "[Safe]"), note]
            body = [arm, d, pick("if closed(&sq) { note(1); }", "note(if closed(&sq) { 1 } else { 2 });", "while closed(&sq) bound 2 { note(1); } orelse { }"), pick("", "go.clear();"), wait, fire]
        text = "task f(sq: OneShot[Safe], go: event, alt: event) {\n" + "".join("    %s\n" % x for x in body if x) + "}\n"
        return "\n".join([h for h in heads if re.search(r"\b%s\(" % re.match(r"fn (\w+)", h).group(1), text)] + [text])

    def moved(self, r, pick):
        """A channel that goes by value or through a `shared` to where it is armed, and the modes around it."""
        names, how, heads = ["sq"], pick("value", "value", "shared", "two"), []
        up = pick("s.arm(hold: 9s) catch panic(.no);", "s.arm(hold: 9s) catch panic(.no);", "s.disarm();")
        give = "Armed" if "arm(hold" in up and up[:3] == "s.a" else "Safe"
        if how == "value":
            heads = pick(["fn up(s: OneShot[Safe]) -> OneShot[%s] {\n    %s\n    return s;\n}" % (give, up)], ["fn up(s: OneShot[Safe]) -> OneShot[%s];" % give])
            if r.random() < .3:
                heads.append("fn over(s: OneShot[Safe]) -> OneShot[%s] {\n    let s = up(s);\n    return s;\n}" % give)
            call = "let sq = %s(sq);" % ("over" if len(heads) > 1 else "up")
            if len(heads) == 1 and r.random() < .4:                    # it can end with an error, and then the channel is gone
                heads = ["error Bad = Low;", "fn up(s: OneShot[Safe]) -> OneShot[%s]!Low;" % give]
                call = "let sq = up(sq) catch %s;" % pick("panic(.no)", "panic(.no)", "return")
            body = [call, pick("sq.disarm();", "sq.disarm();", "defer sq.disarm(); go.clear(); await go within 1s catch return; sq.fire(for: 5ms) catch return;" if give == "Armed" else "")]
        elif how == "two":
            names, give = ["sq", "b"], pick("Safe", "Armed")
            heads = ["fn one(a: OneShot[Safe], b: OneShot[Safe]) -> OneShot[%s];" % give]
            body = ["let c = one(sq, b);", "c.disarm();" if give == "Armed" else pick("c.arm(hold: 1s) catch return;", "", "let c = up(c);"), "c.disarm();"]
            if "up(c)" in body[1]:
                heads.append("fn up(s: OneShot[Safe]) -> OneShot[Armed];")
        else:
            inner = pick("s.arm(hold: 1s) catch { return; }; s.disarm();", "s.arm(hold: 1s) catch { return; }; s.disarm();", "s.disarm();", "try_out(s);")
            if "try_out" in inner:
                heads.append("fn try_out(s: &mut OneShot[Safe]) { s.arm(hold: 1s) catch return; s.disarm(); }")
            if r.random() < .5:
                heads.append("fn held(s: shared OneShot[Safe]) {\n    lock s { %s }\n}" % inner)
                body = ["held(sq);"]
            else:
                body = ["lock sq { %s }" % inner.replace("s.", "sq.").replace("(s)", "(sq)")]
        kind = "shared " if how == "shared" else ""
        text = "\n".join(heads) + "\ntask f(%s, go: event) {\n" % ", ".join("%s: %sOneShot[Safe]" % (n, kind) for n in names) + "".join("    %s\n" % x for x in body if x) + "}\n"
        chans, modes = ["drogue", "main"][:len(names)], []
        for c, k in zip(chans, "ab"):
            modes.append("shared %s: OneShot[Safe] = board.pyro_%s.claim();" % (c, k) if kind else "let %s = board.pyro_%s.claim();" % (c, k))
        for k, name in enumerate(["pad", "flight", "ground"][:pick(0, 2, 2, 3)]):
            some = [c for c in chans if k and r.random() < .7]
            modes.append("mode %s%s { %s%s}" % (name, " entry" * (k == 0), "stops [f]; " * (r.random() < (.2 if k == 1 else .8)), "arms [%s]; " % ", ".join(some) if some else ""))
        return "event e1;\n" + text + "\n".join(modes) + "\nrun f(%s, e1) every 20s budget 50us;\n" % ", ".join(chans)

    def around(self):
        r = self.r
        chans = ["drogue", "main"][:len(self.names)]
        out = ["event start;", "event e1;", "event e2;"] + ["let %s = board.pyro_%s.claim();" % (c, k) for c, k in zip(chans, "ab")]
        few = lambda p: ", ".join(c for c in chans if r.random() < p)
        for k, name in enumerate(["pad", "flight", "coast", "ground"][:r.choice([0, 2, 3, 3, 4])]):
            lines = []
            if r.random() < (.85 if k in (0, 3) else .1):
                lines.append("stops [f];")
            if few(1) and r.random() < (.06 if k == 0 else .9):
                lines.append("arms [%s];" % (few(1) if r.random() < .9 else chans[0]))
            out.append("mode %s%s { %s }" % (name, " entry" * (k == 0), " ".join(lines + ["on .e1 -> flight;"])))
        out.append("start -> run f(%s, e1, e2) deadline 11s budget 50us;" % ", ".join(chans))
        return "\n".join(out) + "\n"

    def answer(self):
        r = self.r
        return r.choice(["return", "return", "return", "{ note(1); }", "{ return; }", "{ %s.disarm(); return; }" % r.choice(self.names), "panic(.no)"] +
                        ["return error.Low"] * (not self.task) + ["continue", "break"] * (self.loop > 0))

    def end(self, e):
        r = self.r
        if not self.task and not self.clean and r.random() < .4:
            return "try " + e + ";"
        if self.clean:
            return e + " catch { note(7); };"
        if r.random() < .12:
            return "match (%s) { ok => { %s }, %s }" % (e, "" if r.random() < .5 else "note(2);", r.choice(["error(e) => return", "_ => { note(3); }", "_ => return"]))
        return e + " catch " + self.answer() + ";"

    def step(self, n, k):
        r = self.r
        if k == "arm":
            return self.end(r.choice(["%s.arm(hold: 10s)" % n] * 5 + ["ready_up(&mut %s)" % n, "ready_up(&mut %s) within 1s" % n] + ["prepare(&mut %s)" % n] * 2 * ("prepare" in self.own)))
        if k == "fire":
            if r.random() < .15:
                return r.choice(["if shot(&mut %s) { return; }", "if ready() and shot(&mut %s) { note(8); }", "note(if shot(&mut %s) { 1 } else { 2 });", "while shot(&mut %s) bound 2 { note(9); } orelse { }"]) % n
            if self.two and r.random() < .3:
                return self.end("both(&mut a, &mut b)")
            return self.end("%s.fire(for: 50ms)" % n)
        if k == "off":
            return r.choice(["%s.disarm();" % n] * 5 + ["off(&mut %s);" % n])
        if k == "defer":
            return r.choice(["defer", "defer", "defer", "errdefer"]) + " %s.disarm();" % n
        if k == "clear":
            return r.choice(["go.clear();"] * 8 + ["alt.clear();"])
        if k == "await":
            return self.end(r.choice(["await go within 10s"] * 7 + ["await alt within 10s", "await ready() within 1s"])) if r.random() < .85 or not self.task else "await go;"
        return r.choice(["note(4);", "nap();", "sleep(5ms);", self.end("volts()"), self.end("rest(&mut %s)" % n) if r.random() < .3 else "note(5);", "if ready() { return; }" if self.task and not self.clean else "note(6);",
                         "go.signal();", "signals(go);", "if look(&%s) { note(1); }" % n if self.task else "note(3);", "let k = turn(&mut %s) orelse 0;" % n if r.random() < .2 and not self.loop else "note(3);"]
                        + [self.end("shoot(&mut %s, go)%s" % (n, r.choice([" within 12s", ""])))] * ("shoot" in self.own))

    def plan(self, deep):
        r, out = self.r, []
        for n in r.sample(self.names, len(self.names)):
            some = ["arm", "defer", "clear", "await", "fire"]
            for _ in range(r.choice([0, 0, 0, 0, 1, 1, 2, 3])):             # what a hand gets wrong
                k, x = r.randrange(len(some) + 1), r.choice(["drop", "swap", "add", "add", "other"])
                if x == "drop" and some:
                    some.pop(min(k, len(some) - 1))
                elif x == "swap" and len(some) > 1:
                    k = min(k, len(some) - 2)
                    some[k], some[k + 1] = some[k + 1], some[k]
                else:
                    some.insert(k, r.choice(["arm", "off", "defer", "clear", "await", "fire", "x", "x"]))
            out += [self.step(n, k) for k in some]
        if self.two and r.random() < .6:                                 # the two channels in one another
            r.shuffle(out)
        out = list(dict.fromkeys(x for x in out if x.startswith("let "))) [:1] + [x for x in out if not x.startswith("let ")]
        if deep and r.random() < .6 and out:                             # some of it in a block
            i = r.randrange(len(out))
            j, k = r.randrange(i, len(out)) + 1, r.random()
            part = " ".join(out[i:j])
            if k < .3:
                body = "if ready() { %s }" % part + (" else { %s }" % self.step(self.names[0], r.choice(["await", "off", "x"])) if r.random() < .4 else "")
            elif k < .5:
                body = "within 12s { %s } catch { %s }" % (part, r.choice(["note(6);", self.names[0] + ".disarm();"] + ["return;"] * self.task))
            elif k < .6 and "return" not in part and "try" not in part and "defer" not in part and "break" not in part and "continue" not in part:
                body = "defer { %s }" % part
            elif k < .8:
                body = "for i in 0..2 { %s %s }" % (part, r.choice(["", "if ready() { continue; }", "if ready() { break; }"]))
            else:
                body = "while ready() bound 2 { %s } orelse { %s }" % (part, r.choice(["", self.names[0] + ".disarm();"] + ["return;"] * self.task))
            out[i:j] = [body]
        return out


def main():
    if "--random" not in sys.argv:
        return hp.main()
    import handles
    import one_shot_bodies                                           # noqa: F401  it puts its own parts into handles.py
    seed, count = [int(x) for x in sys.argv[1:] if x[:2] != "--"]
    r, differ, more, unread, seen = random.Random(seed), 0, 0, 0, collections.Counter()
    for k in range(count):
        text = Gen(r).program()
        try:
            one = {(at, code) for at, code, _ in handles.judge(text)}
        except handles.NotRead as e:
            unread += 1
            if unread <= int(os.environ.get("UNREAD", 0)):
                print("not read %s %s\n%s" % (e.at, e.text, text))
            continue
        try:
            two = set(hp.judge(text))
        except hp.Unread as e:
            two = {("not read", str(e))}
        seen.update({c for _, c in one} or {"accepted"})
        more += one > two
        if one != two and not (two and one > two):
            differ += 1
            if differ <= int(os.environ.get("SHOW", 2)):
                print("%s\nfirst alone %s, second alone %s" % (text, sorted(one - two), sorted(two - one)))
    print("programs %d, not read %d, more places named by the first judge %d, differ %d; %s" %
          (count, unread, more, differ, ", ".join("%s %d" % x for x in sorted(seen.items()))))
    sys.exit(differ > 0)


if __name__ == "__main__":
    main()
