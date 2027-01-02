#!/usr/bin/env python3
"""Random programs for the attack on handles.py. Python 3, standard library only.

usage: python3 -I handles_programs.py <seed> [<feature>=0 ..]      prints one program

While it writes a body it keeps in mind roughly where each handle is, so that most statements fit and about one program in three is
accepted; now and then it writes something that does not fit. Among the forms are all that an audit found trouble with: transfers that
come in from outside and are taken apart, restarted or swapped, names that change places, elements and parts of memory in calls, copies,
sends of n bytes, a lock inside a lock, one object under two names, tasks that end in another state, run lines that pass one handle twice.
Features that can be switched off: errors, limits, locks, top, copy (the copy hardware), heads (functions without a body that change a
state), store (the store beside the flash), wild (what does not fit).
"""
import random
import re
import sys

L, U, R, D = "Locked", "Unlocked", "Running", "Done"
ALL = {"Flash": {L, U}, "Transfer": {R, D}}
HEAD = [("E", "error E = Protected | Failed | Bus;"), ("look", "fn look(v: u8);"), ("sum", "fn sum(b: &[]u8);"), ("fill", "fn fill(d: &mut []u8);"),
        ("move", "fn move(d: &mut []u8, s: &[]u8);"), ("inc", "fn inc(x: &mut u8);"), ("see", "fn see(x: &u8);"),
        ("swap", "fn swap(a: &mut u8, b: &mut u8);"), ("less", "fn less(a: &u8, b: &u8);"), ("mix", "fn mix(x: &mut u8, b: &[]u8);"),
        ("take", "fn take(h: [4]u8);"), ("two", "fn two(a: event, b: event);"), ("more", "fn more(k: u8) -> bool waits;"),
        ("open", "fn open(f: &mut Flash[Locked -> Unlocked]);"),
        ("shut", "fn shut(f: &mut Flash[_ -> Locked]);"),
        ("burn", "fn burn(f: &mut Flash[Unlocked -> Locked, on error | cancelled -> Unlocked]) -> void!E waits;")]
KEEP = """task keep(st: Store<Setup>) {
    let s = st.load() orelse return;
    st.save(s) catch { };
}"""
MEMBERS = {"FlashError": ["Protected", "Failed"], "DmaError": ["Bus"], "E": ["Protected", "Failed", "Bus"]}


GROUPS = [                                                           # what a program needs of each group, the last one first
    ("transfers", r"\.start\(|Transfer|\[\w*\]u8", "Q43204 Q25205"),
    ("claims and run lines", r"\btask |\brun |\bboard\.|\binside interrupt|\bstatic |\blayout |\bStore<", "Q20331 Q34030 Q43021 Q43001"),
    ("lock and shared", r"\bshared |\block [\w(]", "Q34006 Q34135"),
    ("limits", r"\bwithin |\bawait |\bsleep\(|\.print\(|\bwaits\b|\bcancelled\b|\bpub ", "Q43009"),
    ("ways out", r"\breturn\b|\btry |\b(err)?defer\b|\bon \w+( \| \w+)* ->|\bcatch\b|[^}] orelse\b|\berror\b|-> [?]", "Q43103 Q43104 Q43008 Q20001 Q20323 Q20325 R20201 R20203 R25816")]


def group(text, found):
    """the group of a program: the last one of which it has a form or a finding, `line:column code`"""
    for name, forms, codes in GROUPS:
        if re.search(forms, text) or any(x.split()[1] in codes.split() for x in found):
            return name
    for x in found:                                                  # left over at the end of a block, or where it is left
        line, column = map(int, x.split()[0].split(":"))
        if x.endswith("Q43007") and re.match(r"[}]|break|continue", text.split("\n")[line - 1][column - 1:]):
            return "ways out"
    return "core"


class Thing:
    """a name in scope: kind, how it is held, its states (`gone` among them), and what it stands for"""
    def __init__(self, name, kind, how, states, thing, promise=None, local=False):
        self.name, self.kind, self.how, self.states, self.thing, self.promise, self.local = name, kind, how, set(states), thing, promise, local

    def there(self, *states):
        return bool(self.states) and "gone" not in self.states and (not states or self.states <= set(states))


class Program:
    def __init__(self, seed, **features):
        self.r = random.Random(seed)
        self.on = dict(errors=1, limits=1, locks=1, top=1, copy=1, heads=1, store=1, wild=1)
        self.on.update(features)
        self.lines, self.fns, self.count = [], [], 0

    def chance(self, x):
        return self.r.random() < x

    def odd(self, x=0.03):
        return self.on["wild"] and self.chance(x)

    def fresh(self, stem):
        self.count += 1
        return "%s%d" % (stem, self.count)

    # ---- headers
    def set(self, states):
        return "_" if states in ALL.values() and self.chance(0.4) else " | ".join(sorted(states))

    def some(self, kind="Flash"):
        s = {x for x in sorted(ALL[kind]) if self.chance(0.5)}
        return s or {self.r.choice(sorted(ALL[kind]))}

    def bracket(self, kind, errors, none, stop):
        """a bracket for a `&mut`, and what it promises: {way: states or `same`}"""
        start = self.some(kind)
        ways = errors + ["none"] * none + ["cancelled"]
        if len(start) == 1 and self.chance(0.5 if kind != "Transfer" else 0.2):
            return "[%s]" % self.set(start), start, {w: start for w in ["ok"] + ways}

        def side():
            if self.chance(0.25):
                return "same", "same"
            s = self.some(kind)
            return self.set(s), s
        t, s = side()
        promise, exits = {"ok": s}, []
        groups = ([["error"]] if self.chance(0.7) or len(errors) < 2 else [[e] for e in errors]) if errors else []
        for w in ["none"] * none + ["cancelled"] * stop:
            if groups and self.chance(0.4):
                self.r.choice(groups).append(w)
            else:
                groups.append([w])
        for g in groups:
            x, s = side()
            exits.append(", on %s -> %s" % (" | ".join(g), x))
            for w in errors if "error" in g else []:
                promise.setdefault(w, s)
            promise.update({w: s for w in g if w != "error"})
        return "[%s -> %s%s]" % (self.set(start), t, "".join(exits)), start, promise

    def header(self, name, kind, body):
        """parameters: (text, what is in scope)"""
        r, on = self.r, self.on
        self.kind, self.scope = kind, {}
        self.set_ = r.choice(["", "", "FlashError", "DmaError", "E"]) if on["errors"] and kind == "fn" else ""
        self.none = bool(on["errors"]) and kind == "fn" and self.chance(0.15)
        self.errors = MEMBERS.get(self.set_, [])
        stop = on["limits"] and self.chance(0.7)
        copy = on["copy"] and self.chance(0.6)
        holds = kind in ("task", "handler")
        out, self.gives = [], None

        def add(x, text, *more, **kw):
            out.append("%s: %s" % (x, text))
            self.scope[x] = Thing(x, *more, **kw)
        for x in r.sample(["a", "b"], r.randint(0 if copy else 1, 2)):
            q = r.random()
            if holds:
                s = self.some()
                if self.odd():
                    add(x, "&mut Flash[%s]" % self.set(s), "Flash", "&mut", s, x, {w: s for w in ["ok"]})
                else:
                    add(x, "Flash[%s]" % self.set(s) if len(s) == 1 or self.chance(0.9) else "Flash", "Flash", "own", s, x, {"ok": s})
            elif q < 0.12 and not self.set_ and not self.none and not self.gives:
                s, g = self.some(), self.some()
                add(x, "Flash[%s]" % self.set(s), "Flash", "own", s, x)
                self.gives = g
            elif q < 0.27:
                s = self.some()
                add(x, "&Flash%s" % ("[%s]" % self.set(s) if len(s) == 1 or self.chance(0.7) else ""), "Flash", "&", s, x)
            elif q < 0.32:
                add(x, "&mut Flash", "Flash", "&mut", {L, U}, x, dict.fromkeys(["ok", "none", "cancelled"] + self.errors, "same"))
            else:
                t, s, p = self.bracket("Flash", self.errors, self.none, stop)
                add(x, "&mut Flash" + t, "Flash", "&mut", s, x, p)
        if on["locks"] and self.chance(0.12):
            add("n", "shared queue<u8, 4>", "cell", "shared", (), "n")
        if copy:
            for x in r.sample(["ch", "dh"], r.randint(1, 2)):
                add(x, "DmaChannel" if holds else "&mut DmaChannel", "DmaChannel", "own" if holds else "&mut", {""}, x)
            for x in r.sample(["buf", "bug", "out", "oud"], r.randint(1, 3)):
                if holds:                                            # a task has its memory in its body
                    self.scope[x] = Thing(x, "memory", "own", {""}, x)
                else:
                    add(x, "&[8]u8" if x[0] == "o" else "&mut [8]u8", "memory", "&" if x[0] == "o" else "&mut", {""}, x)
            if not holds and self.chance(0.4):
                m = r.choice(["&mut [8]u8", "&mut [8]u8", "&[8]u8"])
                t, s, p = self.bracket("Transfer", self.errors, self.none, stop)
                add("t", "&mut Transfer<%s>%s" % (m, t), "Transfer", "&mut", s, ("ct", "mt"), p)
                self.scope["t"].memory = m
            add("rx", "Usart<Rx>" if holds else "&Usart<Rx>", "Rx", "own" if holds else "&", {""}, "rx")
            add("tx", "Usart<Tx>" if holds else r.choice(["&Usart<Tx>", "&mut Usart<Tx>"]), "Tx", "own" if holds else "&", {""}, "tx")
            self.scope["tx"].how = "own" if holds else "&mut" if "tx: &mut" in out[-1] else "&"
        if on["locks"] and self.chance(0.3):
            for x in r.sample(["s", "r"], r.randint(1, 2)):
                s = self.some()
                add(x, "shared Flash[%s]" % self.set(s), "shared", "shared", (), x, s)
        if on["limits"] and self.chance(0.3):
            add("go", "event", "event", "own", (), "go")
        r.shuffle(out)
        out.append("k: u8")
        result = "Flash[%s]" % self.set(self.gives) if self.gives else "" if holds else \
            ("?" if self.none else "") + ("u8" if self.chance(0.3) else "void") if self.none or self.set_ or self.chance(0.2) else ""
        self.data = result.endswith("u8")
        result = " -> %s%s" % (result, "!" + self.set_ if self.set_ else "") if result else ""
        text = "%s %s(%s)%s" % ("task" if kind == "task" else "fn", name, ", ".join(out), result)
        waits = None if body else r.choice([None, "stop", "stop", "end"]) if on["limits"] else None
        self.fns.append(dict(name=name, kind=kind, order=[x.split(":")[0] for x in out], scope=dict(self.scope), errors=self.errors,
                             none=self.none, gives=self.gives, waits=waits, body=body, stops=waits == "stop", data=self.data,
                             start={x: set(t.states) for x, t in self.scope.items()}))
        text = text if body or waits == "stop" or self.odd() else uncancelled(text)
        end = {None: "", "stop": " waits", "end": " waits to its end"}[waits] + ";" if not body else " {"
        return text + (" inside interrupt" if kind == "handler" else "") + end

    # ---- bodies
    def function(self, name, kind):
        text = self.header(name, kind, True)
        self.depth, self.loops, self.cleaning, self.locked, self.code, self.left = 1, 0, False, False, [], self.r.randint(3, 12)
        for t in list(self.scope.values()):
            if t.kind == "memory" and t.how == "own":
                self.say("static %s: [8]u8 = .zero;" % t.name)
        ended = self.some_statements(self.left)
        if not ended:
            self.tidy(None)
            if self.gives:
                x = self.pick(lambda t: t.kind == "Flash" and t.how == "own" and t.there())
                if x:
                    self.bring(x, self.gives)
                    self.say("return %s;" % x.name)
            elif self.data:
                self.say("return 1;")
        code, clean = [], None                                       # whether a limit can stop it: a wait outside of its cleanups
        for x in self.code:
            deep = len(x) - len(x.lstrip())
            if clean is None and re.match(r"\s*(err)?defer", x):
                clean = deep if x.endswith("{") else None
            elif clean is None:
                code.append(x)
            elif deep == clean:
                clean = None
        calls = set(re.findall(r"\b([fh]\d+)\(", "\n".join(code)))
        me = self.fns[-1]
        me["stops"] = bool(re.search(r"sleep\(|await |\.wait\(|print\(", "\n".join(code))) or any(f["name"] in calls and f["stops"] for f in self.fns[:-1])
        if not me["stops"] and not self.odd():
            text = uncancelled(text)
        if self.odd(0.02) and self.kind == "fn":
            text = "pub " + text
        self.lines += [text] + self.code + ["}"]

    def say(self, x):
        self.code.append("    " * self.depth + x)

    def pick(self, test):
        xs = [t for t in self.scope.values() if test(t)]
        return self.r.choice(xs) if xs else None

    def snapshot(self):
        return {x: (t, set(t.states)) for x, t in self.scope.items()}

    def back(self, old):
        self.scope = {x: t for x, (t, _) in old.items()}
        for t, s in old.values():
            t.states = set(s)

    def merge(self, old):
        self.scope = {x: t for x, t in self.scope.items() if x in old}
        for x, t in self.scope.items():
            t.states |= old[x][1]

    def some_statements(self, n):
        for _ in range(n):
            if self.left <= 0:
                return False
            self.left -= 1
            if self.statement():
                return True
        return False

    def inner(self, n=None):
        """a nested block: whether its end is not reached"""
        have = set(self.scope)
        self.depth += 1
        ended = self.some_statements(self.r.randint(0, 3) if n is None else n)
        if not ended:
            self.tidy(have)
        self.depth -= 1
        self.scope = {x: t for x, t in self.scope.items() if x in have}
        return ended

    def tidy(self, have):
        """what a block leaves behind is ended or goes back; at the end of the body the handles go into the states that are promised"""
        if self.odd(0.04):
            return
        for _ in range(3):
            for t in list(self.scope.values()):
                if (have is None or t.name not in have) and t.local and t.there():
                    home = self.pick(lambda x: x.thing == t.thing and x.name != t.name and x.states == {"gone"} and (have is None or x.name in have))
                    if home and not self.odd():
                        self.say("let %s = %s;" % (home.name, t.name))
                        home.states, t.states = set(t.states), {"gone"}
                    elif t.kind == "Transfer":
                        self.end(t)
        for t in list(self.scope.values()) if have is None else ():
            if t.promise and t.kind == "Flash" and t.how != "&" and t.there() and t.promise.get("ok") not in (None, "same"):
                self.bring(t, t.promise["ok"])

    def bring(self, t, want):
        if not t.states <= want and not self.odd(0.05):
            if t.states != {L}:
                self.say("%s.lock();" % t.name)
            if L not in want:
                self.say("%s.unlock();" % t.name)
            t.states = {L} if L in want else {U}

    @staticmethod
    def lent(t, how="&mut"):
        return ((how + " ").replace("& ", "&") if t.how in ("own", "array") else "") + t.name

    def part(self, t, how):
        """an element or a part of memory in a call: `&mut buf[2..]`"""
        return "%s%s[%s]" % ((how + " ").replace("& ", "&"), t.name, self.r.choice(["0..4", "..k", "2..", "4..8", "k..=6"]))

    def some_of(self, t, how):
        return self.part(t, how) if self.chance(0.5) else self.lent(t, how)

    def one_of(self, t, how):
        return "%s%s[%s]" % ((how + " ").replace("& ", "&"), t.name, self.r.choice(["0", "1", "k"]))

    def cond(self, call=True):
        """what stands behind `if` or `while`"""
        q, m = self.r.random(), self.pick(lambda t: t.kind == "memory" and (t.there() or self.odd()))
        v = self.pick(lambda t: t.kind == "copy")
        n = self.pick(lambda t: t.kind == "cell")
        if m and q < 0.12:
            return "%s[0] > 3" % m.name
        if v and q < 0.2:
            return "%s[k] > 3 and k > 2" % v.name
        if n and q < 0.3:
            return "not %s.is_empty()" % n.name
        return "more(k)" if q > 0.95 and self.on["limits"] and call else "k > %d" % self.r.randint(1, 9)

    def target(self, thing, kind, how):
        """a name for what comes out: the one that stood for it, seldom another empty one, else a new one"""
        same = [t for t in self.scope.values() if t.kind == kind and t.thing == thing and t.states == {"gone"}]
        gone = [t for t in self.scope.values() if t.kind == kind and t.states == {"gone"}]
        if self.odd(0.05) and gone:
            t = self.r.choice(gone)
        elif same and self.chance(0.95):
            t = self.r.choice(same)
        else:
            t = Thing(self.fresh("x"), kind, how, {"gone"}, thing, local=True)
            self.scope[t.name] = t
        return t

    def end(self, t):
        """finish or cancel"""
        word = "finish" if t.states == {D} and self.chance(0.6) or self.odd() else "cancel"
        mutable = getattr(t, "memory", "&mut").startswith("&mut")
        c, m = self.target(t.thing[0], "DmaChannel", "own"), self.target(t.thing[1], "memory", "&mut" if mutable else "&")
        self.say("let (%s, %s, %s) = %s.%s();" % (c.name, m.name, self.fresh("n") if self.chance(0.3) else "_", t.name, word))
        t.states, c.states, m.states = {"gone"}, {""}, {""}

    def handler(self, void=True):
        """what stands behind `catch`: (text, whether the body goes on behind it)"""
        x = self.r.random()
        if x < 0.45 or self.cleaning:
            return "{}" if void else "0", True
        if self.loops and x < 0.65:
            return self.r.choice(["break", "continue"]), False
        if x < 0.75 and self.errors:
            return "return error.%s" % self.r.choice(self.errors), False
        return ("return 0" if self.data else "return") if not self.gives else "panic_", False

    def outcome(self, call, t, good, bad, errors, none=False):
        """a call that can end in several ways; the handle t is in `good` behind the good one and in `bad` behind the others"""
        lim = self.on["limits"] and self.chance(0.25)
        more = " within %dms" % self.r.choice([5, 20, 200]) if lim else ""
        word = "orelse" if none and not lim and not errors else "catch"
        fits = set(errors) <= set(self.errors) and (not none or self.none) and not lim
        q = self.r.random()
        after = set(good)
        if q < 0.35 and fits and not self.cleaning:
            self.say("try %s;" % call)
        elif q < 0.45 and fits and not self.cleaning and not self.data and not self.gives and self.depth > 1:
            self.say("return %s;" % call)
            return True
        elif q < 0.55 and not self.cleaning:
            old = self.snapshot()
            ends = []
            self.say("match %s {" % ("(%s%s)" % (call, more) if more else call))
            arms = [("ok", good)] + ([("none", bad)] if none else []) + ([("error(e)", bad)] if errors or lim else [])
            for who, s in arms:
                self.back(old)
                if t:
                    self.scope[t.name].states = set(s)
                self.say("%s => {" % who)
                if not self.inner():
                    ends.append(self.snapshot())
                self.say("},")
            self.say("}")
            if not ends:
                return True
            self.back(ends[0])
            for e in ends[1:]:
                self.merge(e)
            return False
        elif q < 0.6 and not lim:
            x = self.fresh("r")
            self.say("let %s = %s;" % (x, call))
            after |= set(bad)
            if self.chance(0.4):
                words = ["%s %s {};" % (x, "orelse" if none and not errors else "catch")] * (not (none and errors))
                words += ["try %s;" % x] * bool(fits and not self.cleaning)
                self.say(self.r.choice(words or ["look(k);"]))
        elif q < 0.7 and not self.cleaning:
            self.say("%s%s %s {" % (call, more, word))
            old = self.snapshot()
            if t:
                t.states = set(bad)
            if self.inner():
                self.back(old)
            else:
                after |= t.states if t else set()
            self.say("};")
        else:
            h, on = self.handler()
            if h == "panic_":
                h, on = "{}", True
            self.say("%s%s %s %s;" % (call, more, word, h))
            after |= set(bad) if on else set()
        if t and t.name in self.scope:
            self.scope[t.name].states = after
        return False

    # ---- statements: each gives whether nothing goes on behind it
    def statement(self):
        r, on = self.r, self.on
        if self.chance(0.05):
            return self.values()
        q = r.random()
        if q < 0.30:
            t = self.pick(lambda t: t.kind == "Flash" and (t.how != "&" or self.odd()) and (t.there() or self.odd()))
            return False if not t else self.head(t) if on["heads"] and self.chance(0.25) else self.flash(t)
        if q < 0.45 and on["copy"]:
            return self.start()
        if q < 0.60 and on["copy"]:
            t = self.pick(lambda t: t.kind == "Transfer" and (t.there() or self.odd()))
            if t and t.states == {R} and self.chance(0.6) and on["errors"]:
                return self.outcome("%s.wait()" % t.name, t, {D}, {R}, ["Bus"])
            return self.end(t) if t else False
        if q < 0.66 and on["copy"]:
            return self.memory()
        if q < 0.70:
            t = self.pick(lambda t: t.there() and t.kind in ("Flash", "DmaChannel", "memory", "Transfer") and (t.how != "&" or self.odd()))
            if t and not self.cleaning and (t.kind != "memory" or t.how != "own"):
                x = self.target(t.thing, t.kind, t.how if t.kind == "memory" else "own")
                if x is t:
                    return False
                self.say("let %s = %s;" % (x.name, t.name))
                x.states, t.states = set(t.states), {"gone"}
                if t.kind == "Transfer":
                    x.memory = getattr(t, "memory", "&mut")
            return False
        if q < 0.79:
            return self.call()
        if q < 0.82 and on["limits"]:
            go, tx, n = "go" in self.scope and not self.locked, self.scope.get("tx"), self.scope.get("n")
            if tx and tx.how != "&" and self.chance(0.4):
                self.say('tx.print("x");')
            elif n and self.chance(0.6):
                self.say(r.choice(["await not n.is_empty() within 5ms catch {};", "n.push(3) orelse {};", "n.push(3);",
                                   "let %s = n.pop() orelse 0;" % self.fresh("n")] +
                                  ["let %s = n.pop() orelse return;" % self.fresh("n")] * (not self.cleaning and not self.data and not self.gives)))
            else:
                out = "(await go within 5ms) catch return;" if not self.cleaning and not self.data and not self.gives else "sleep(2ms);"
                self.say(r.choice(["sleep(1ms);"] * 2 + ["await go within 5ms catch {};", out] * go))
            return False
        if q < 0.93 and self.depth < 5:
            return self.nested()
        if q < 0.96 and not self.cleaning and self.depth < 5:
            return self.cleanup()
        if self.depth > 1 and not self.cleaning or self.odd(0.2):
            return self.leave()
        return False

    def flash(self, t):
        x = self.r.random()
        if t.states == {L} and x < 0.75 or self.odd():
            self.say("%s.unlock();" % t.name)
            t.states = {U}
        elif t.states == {U} and x < 0.7 and self.on["errors"]:
            return self.outcome("%s.%s" % (t.name, self.r.choice(["erase(1)", "write(0, 7)", "write(k, 7)"])), t, {U}, {U}, ["Protected", "Failed"])
        else:
            self.say("%s.lock();" % t.name)
            t.states = {L}
        return False

    def head(self, t):
        """a function without a body that changes the state"""
        x = self.r.random()
        if t.states == {L} and x < 0.8 or self.odd():
            self.say("open(%s);" % self.lent(t))
            t.states = {U}
        elif t.states == {U} and x < 0.7 and self.on["errors"] and self.on["limits"]:
            return self.outcome("burn(%s)" % self.lent(t), t, {L}, {U}, ["Protected", "Failed", "Bus"])
        else:
            self.say("shut(%s);" % self.lent(t))
            t.states = {L}
        return False

    def start(self):
        r = self.r
        c = self.pick(lambda t: t.kind == "DmaChannel" and (t.there() or self.odd()))
        m = self.pick(lambda t: t.kind == "memory" and (t.there() or self.odd()))
        if not c or not m or not ("rx" in self.scope or "tx" in self.scope):
            return False
        send = m.how == "&" and not self.odd() or "rx" not in self.scope or self.chance(0.2)
        send = send and "tx" in self.scope
        how = "&" if send and (m.how == "&" and not self.odd() or self.chance(0.7)) else "&mut"
        end = self.part(m, how) if self.chance(0.4) else self.lent(m, how)
        type = "&[8]u8" if m.how == "&" or m.how == "own" and how == "&" else "&mut [8]u8"
        if self.odd(0.03):
            x = self.fresh("raw")
            self.say("%s %s: [8]u8 = .zero;" % (r.choice(["let", "var"]), x))
            end = ("&" if send else "&mut ") + x
        name = [t for t in self.scope.values() if t.kind == "Transfer" and t.states == {"gone"} and (t.thing == (c.thing, m.thing) or self.odd(0.05))]
        t = r.choice(name) if name and self.chance(0.9) else None
        if t is None:
            t = Thing(self.fresh("t"), "Transfer", "own", {"gone"}, (c.thing, m.thing), local=True)
        t.memory = type if t.how == "own" else t.memory
        self.say("let %s = %s.start(%s);" % (t.name, c.name, "to: tx.txd, from: %s" % end if send else "to: %s, from: rx.rxd" % end))
        self.scope[t.name] = t
        c.states, m.states, t.states = {"gone"}, {"gone"}, {R}
        if self.chance(0.45) and not self.cleaning:
            self.say("errdefer { let (%s, %s, _) = %s.cancel(); }" % (c.name, m.name, t.name))
        return False

    def values(self):
        """values that are lent, and an event: one name of each in a call"""
        r, have = self.r, [t.name for t in self.scope.values() if t.kind == "value"]
        if "go" in self.scope and self.odd(0.1):
            self.say("two(go, go);")
        elif len(have) < 2:
            x = self.fresh("c")
            self.say("var %s: u8 = %s;" % (x, r.choice(["3", "k"])))
            self.scope[x] = Thing(x, "value", "own", {""}, x)
        else:
            a, b = r.sample(have, 2)
            b = a if self.odd(0.1) else b
            self.say(r.choice(["swap(&mut %s, &mut %s);", "less(&%s, &%s);", "inc(&mut %s); look(%s);"]) % (a, b))
        return False

    def memory(self):
        """a line that reads or writes memory or a copy, whole, a part or an element"""
        q, r = self.r.random(), self.r
        m = self.pick(lambda t: t.kind in ("memory", "copy") and (t.there() or self.odd()))
        if not m:
            return False
        writes = m.how != "&" or self.odd(0.1)
        if q < 0.15:
            x = self.fresh("v")
            self.say(r.choice(["let %s = %s[%s];", "var %s: [4]u8 = %s[%s];"]) % (x, m.name, r.choice(["0..4", "..4", "..=3"])))
            self.scope[x] = Thing(x, "copy", "array", {""}, x)
        elif q < 0.27 and writes:
            v = self.pick(lambda t: t.kind == "copy")
            self.say(r.choice(["%s[0] = 7;", "%s[k] = 7;", "%s = .zero;", "%s[..4] = " + (v.name if v else "[1, 2, 3, 4]") + ";"]) % m.name)
        elif q < 0.38:
            self.say("sum(%s);" % self.some_of(m, "&"))
        elif q < 0.46:
            self.say("for w%d in %s { }" % (self.count, m.name + r.choice(["", "[0..4]"])))
            self.count += 1
        elif q < 0.56 and writes:
            self.say("fill(%s);" % self.some_of(m, "&mut"))
        elif q < 0.64 and writes:
            self.say("inc(%s);" % self.one_of(m, "&mut"))
        elif q < 0.68:
            self.say("see(%s);" % self.one_of(m, "&"))
        elif q < 0.86:
            o = self.pick(lambda t: t.kind in ("memory", "copy") and t.there() and (t is not m or self.odd(0.2)))
            if o and writes:
                self.say(r.choice(["move({}, {});".format(self.some_of(m, "&mut"), self.some_of(o, "&")),
                                   "mix({}, {});".format(self.one_of(m, "&mut"), self.some_of(o, "&")),
                                   "less({}, {});".format(self.one_of(m, "&"), self.one_of(o, "&"))]))
                if o.how != "&" and self.chance(0.3):
                    self.say("swap(%s, %s);" % (self.one_of(o, "&mut"), self.one_of(m, "&mut")))
        else:
            self.say(r.choice(["look(%s[0]);", "look(%s[k]);", "take(%s[0..4]);"]) % m.name)
        return False

    def call(self):
        f = self.r.choice([f for f in self.fns[:-1] if f["kind"] in ("fn",) or self.odd(0.1)] or [None])
        if not f or f["kind"] == "task" or self.locked and any(t.kind == "shared" for t in f["scope"].values()) and not self.odd(0.2):
            return False
        args, used, mine = [], [], {}
        for x in f["order"]:
            if x == "k":
                args.append(self.r.choice(["k", "3"]))
                continue
            p = f["scope"][x]
            fits = [t for t in self.scope.values() if t.kind == p.kind and (t not in used or self.odd(0.05) or p.how == "&" and self.chance(0.4))]
            fits = [t for t in fits if t.kind in ("shared", "event") or t.there() or self.odd()]
            if p.kind == "Flash":
                fits = [t for t in fits if t.states <= f["start"][x] or self.odd()]
            if p.kind == "shared":
                fits = [t for t in fits if t.promise == p.promise or self.odd(0.1)]
            if p.kind == "Transfer":
                fits = [t for t in fits if getattr(t, "memory", None) == p.memory and (t.states <= f["start"][x] or self.odd())]
            fits = [t for t in fits if t.how != "&" or p.how == "&" or self.odd()]
            if not fits:
                return False
            t = self.r.choice(fits)
            used.append(t)
            mine[x] = t
            lend = p.how in ("&", "&mut") and t.how == "own"
            whole = p.how + (" " if p.how == "&mut" else "") + t.name if lend else t.name
            args.append("%s[0..8]" % (whole if lend else p.how + " " * (p.how == "&mut") + whole) if p.kind == "memory" and self.chance(0.15) else whole)
        text = "%s(%s)" % (f["name"], ", ".join(args))

        def after(way):
            for x, t in mine.items():
                p = f["scope"][x]
                if t.kind in ("Flash", "Transfer") and p.how != "&":
                    s = {"gone"} if p.how == "own" else (p.promise or {}).get(way, "same")
                    t.states = set(t.states) if s == "same" else set(s)
        if f["gives"]:
            t = next(t for x, t in mine.items() if f["scope"][x].how == "own")
            x = self.target(t.thing, "Flash", "own")
            if self.cleaning:
                return False
            after("ok")
            self.say("let %s = %s;" % (x.name, text))
            x.states = set(f["gives"])
            return False
        ways = f["errors"] + ["none"] * f["none"]
        lim = self.on["limits"] and self.chance(0.3) and not f["none"]
        old = self.snapshot()
        if not ways and not lim:
            after("ok")
            words = ["let %s = %%s + 1;" % self.fresh("n"), "if %s > 3 { }", "if k > 3 and %s > 3 { }", "look(%s);", "%s;"]
            word = self.r.choice(words) if f["data"] else "%s;"
            self.say(word % text)
            if word.startswith("if k"):
                self.merge(old)
            return False
        self.back(old)
        bad = {x: (t, set()) for x, (t, _) in old.items()}
        for w in ways + ["cancelled"] * lim:
            self.back(old)
            after(w)
            for x in old:
                bad[x][1].update(self.scope[x].states)
        self.back(old)
        after("ok")
        fits = set(f["errors"]) <= set(self.errors) and (not f["none"] or self.none) and not lim and not self.cleaning
        if fits and self.chance(0.5):
            self.say(self.r.choice(["try %s;", "let %s = 1 + (try %%s);" % self.fresh("n")] if f["data"] else ["try %s;"]) % text)
            return False
        h, on = self.handler(not f["data"])
        if h == "panic_":
            h, on = "{}" if not f["data"] else "0", True
        text += " within %dms" % self.r.choice([5, 200]) if lim else ""
        self.say("%s%s %s %s;" % ("let %s = " % self.fresh("n") if f["data"] else "", text, "orelse" if f["none"] and not f["errors"] else "catch", h))
        if on:
            self.merge(bad)
        return False

    def nested(self):
        r, q = self.r, self.r.random()
        old = self.snapshot()
        if q < 0.45:
            if self.chance(0.12):
                self.say("match k {")
                ends = []
                for who in ("1", "2 | 3", "_"):
                    self.back(old)
                    self.say("%s => {" % who)
                    if not self.inner():
                        ends.append(self.snapshot())
                    self.say("},")
                self.say("}")
            else:
                ends = []
                self.say("if %s {" % self.cond())
                if not self.inner():
                    ends.append(self.snapshot())
                self.back(old)
                if self.chance(0.6):
                    self.say("} else {")
                    if not self.inner():
                        ends.append(self.snapshot())
                else:
                    ends.append(self.snapshot())
                self.say("}")
            if not ends:
                return True
            self.back(ends[0])
            for e in ends[1:]:
                self.merge(e)
            return False
        if q < 0.62 and self.on["limits"]:
            self.say("within %dms {" % r.choice([5, 200]))
            ended = self.inner()
            end = self.snapshot()
            self.back(old)
            for x in end:
                if x in self.scope:
                    self.scope[x].states |= end[x][1]                # a guess: the reference decides
            self.say("} catch {")
            late = self.inner()
            self.say("}")
            if ended and late:
                return True
            if late:
                self.back({x: s for x, s in end.items() if x in old})
            elif not ended:
                self.merge(end)
            return False
        if q < 0.85:
            m = self.pick(lambda t: t.kind == "memory" and (t.there() or self.odd()))
            word = r.choice(["while %s {" % self.cond(), "loop {", "loop bound 3 {", "loop bound 3 {", "while %s bound 4 {" % self.cond(),
                             "for w%d in %s {" % (self.count, m.name if m and self.chance(0.4) else "0..8")])
            self.count += 1
            self.say(word)
            self.loops += 1
            self.depth += 1
            if self.chance(0.6) or word == "loop {":
                self.say("if k > 4 { break; }")
            self.depth -= 1
            self.inner()
            self.loops -= 1
            end = self.snapshot()
            self.back(old)
            if "bound" in word:
                self.say("} orelse {")
                self.inner()
                self.back(old)
            self.say("}")
            if self.chance(0.5):
                self.merge(end)
            return False
        if self.on["locks"] and (not self.locked or self.odd(0.1)) and not self.cleaning:
            xs = [t for t in self.scope.values() if t.kind in ("shared", "cell")]
            if xs:
                r.shuffle(xs)
                xs = xs[:r.randint(1, len(xs))]
                if self.odd(0.04):
                    xs = xs[:1] * 2
                self.say("lock %s {" % (xs[0].name if len(xs) == 1 else "(%s)" % ", ".join(t.name for t in xs)))
                keep = {t.name: t for t in xs}
                for t in xs:
                    if t.kind == "shared":
                        self.scope[t.name] = Thing(t.name, "Flash", "&mut", t.promise, ("shared", t.name))
                outer, self.locked, errors, limits = self.locked, True, self.on["errors"], self.on["limits"]
                if not self.odd(0.1):
                    self.on["errors"] = self.on["limits"] = 0
                ended = self.inner()
                self.on["errors"], self.on["limits"] = errors, limits
                self.depth += 1
                for t in xs:
                    if t.kind == "shared" and not ended and self.scope[t.name].there():
                        self.bring(self.scope[t.name], t.promise)
                self.depth -= 1
                self.say("}")
                self.locked = outer
                self.scope.update(keep)
                return ended
        return False

    def cleanup(self):
        word = self.r.choice(["defer", "errdefer", "errdefer"])
        t = self.pick(lambda t: t.kind == "Flash" and t.how != "&")
        old = self.snapshot()
        if t and self.chance(0.7):
            self.say("%s shut(%s);" % (word, self.lent(t)) if self.on["heads"] and self.chance(0.15) else "%s %s.lock();" % (word, t.name))
            return False
        self.say("%s {" % word)
        self.cleaning, loops, self.loops = True, self.loops, 0
        self.inner(self.r.randint(1, 2))
        if self.odd(0.05):
            self.depth += 1
            self.say(self.r.choice(["return;", "break;", "try %s.erase(1);" % t.name if t and t.kind == "Flash" else "return;"]))
            self.depth -= 1
        self.cleaning, self.loops = False, loops
        self.say("}")
        self.back(old)
        return False

    def leave(self):
        r = self.r
        if self.loops and self.chance(0.4):
            self.say(r.choice(["break;", "continue;"]))
        elif self.chance(0.1):
            self.say("panic(.stopped);")
        elif self.errors and self.chance(0.5):
            self.say("return error.%s;" % r.choice(self.errors))
        elif self.none and self.chance(0.5):
            self.say("return none;")
        elif self.gives:
            self.say("panic(.lost);")
        else:
            self.say("return 1;" if self.data else "return;")
        return True

    # ---- the file
    def top(self):
        """claims, statics and lines that start the tasks and handlers"""
        r, out = self.r, []
        starts = [f for f in self.fns if f["kind"] in ("task", "handler")]
        lines, channels, ports, shared, made = [], 0, 0, {}, set()
        first = {}
        for f in starts:
            for again in range(1 + self.odd(0.1)):
                args = []
                for x in f["order"]:
                    p = f["scope"].get(x)
                    if p is None:
                        args.append("3")
                    elif p.kind == "Flash":
                        if "flash" not in first or first["flash"] and self.odd(0.2):
                            if "flash" not in first:
                                out.append("let flash = board.flash.claim();")
                            first["flash"] = 1
                            args.append("flash")
                        else:
                            return []
                    elif p.kind == "shared":
                        name = shared.get((f["name"], x)) if self.odd(0.2) and shared else None
                        if name is None:
                            if L not in p.promise or "flash" in first:
                                return []
                            first["flash"] = 0
                            name = "store"
                            out.append("shared store: Flash[%s] = board.flash.claim();" % self.set(p.promise))
                            shared[f["name"], x] = name
                        args.append(name)
                    elif p.kind == "DmaChannel":
                        if again and self.chance(0.5):
                            args.append("c%d" % channels)
                        else:
                            channels += 1
                            out.append("let c%d = board.dma1.ch%d.claim();" % (channels, channels if not self.odd(0.05) else 1))
                            args.append("c%d" % channels)
                    elif p.kind in ("Rx", "Tx"):
                        if x == "rx" or not self.chance(0.5):
                            ports += 1
                            out.append("let (tx%d, rx%d) = board.usart%d.claim(baud: 115_200, frame: .8n1).split();" % (ports, ports, ports))
                            args.append("%s%d" % (x, ports))
                        elif ports and "tx%d" % ports not in " ".join(args + lines):
                            args.append("tx%d" % ports)
                        else:
                            return []
                    elif p.kind == "cell":
                        if "qq" not in made:
                            out.append("shared qq: queue<u8, 4>;")
                            made.add("qq")
                        args.append("qq")
                    elif p.kind == "event":
                        if "go" not in made:
                            out.append("event go;")
                            made.add("go")
                        args.append("go")
                call = "%s(%s)" % (f["name"], ", ".join(args))
                lines.append("run %s every 10ms deadline 10ms budget 1ms;" % call if f["kind"] == "task" else "board.tim2.update -> %s budget 2us;" % call)
        return out + lines

    def text(self):
        r = self.r
        n = r.choice([1, 1, 2, 2, 3])
        for _ in range(r.randint(0, 1)):
            self.lines.append(self.header(self.fresh("h"), "fn", False))
        for i in range(n):
            last = i == n - 1
            kind = r.choice(["task", "task", "handler", "fn", "fn", "fn"]) if last and self.on["top"] else "fn"
            if kind == "handler":                                    # it waits for nothing
                keep = dict(self.on)
                self.on.update(limits=0, errors=0)
                self.function("f%d" % i, kind)
                self.on = keep
            else:
                self.function("f%d" % i, kind)
        top = self.top() if self.on["top"] else []
        if self.on["top"] and self.on["store"] and self.chance(0.1):
            top.insert(r.randint(0, len(top)), "let st = board.store.claim(Setup);")
            top += ["layout Setup { target: u8 }", KEEP, "run keep(st) background;"]
        body = "\n".join(self.lines + top)
        head = [text for name, text in HEAD[1:] if name + "(" in body]
        return "\n".join([HEAD[0][1]] * ("!E" in "\n".join(head) + body) + head + [body]) + "\n"


def uncancelled(text):
    """a header without a word on `cancelled`"""
    text = re.sub(r", on cancelled -> [A-Za-z |_]+(?=[,\]])", "", text)
    return text.replace("cancelled | ", "").replace(" | cancelled", "")


def program(seed, **features):
    return Program(seed, **features).text()


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    print(program(int(sys.argv[1]), **{k: int(v) for k, v in (x.split("=") for x in sys.argv[2:])}), end="")
