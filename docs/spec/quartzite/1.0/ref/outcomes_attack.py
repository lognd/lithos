#!/usr/bin/env python3
"""Random bodies, right ones and ones with mistakes, read by outcomes.py and by the second program outcomes_steps.py.
usage: python3 -I outcomes_attack.py <seed> <programs>            compares the two
       python3 -I outcomes_attack.py <seed> <programs> <file>     writes the programs with the answers of outcomes_steps.py, for outcomes_wrong.py"""
import collections
import importlib.util
import os
import random
import re
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
OPS = [("get", "u8!E", "k: u8", 1), ("ask", "?u8", "k: u8", 0), ("both", "?u8!E", "k: u8", 1), ("send", "void!E", "k: u8", 1), ("tell", "void!F", "k: u8", 0),
       ("level", "u8", "", 0), ("ready", "bool", "", 0), ("nap", "void", "", 1), ("mode", "M", "", 0), ("half", "u8", "k: u8", 0), ("conv", "u8!F", "k: u8", 0),
       ("find", "?u8!F", "k: u8", 1), ("pick", "?u8", "n: u8, k: u8", 0), ("show", "void", "r: ?u8", 0), ("some", "?u8!A", "k: u8", 0), ("only", "u8!A", "k: u8", 1),
       ("wipe", "void!A", "k: u8", 2), ("rest", "u8", "k: u8", 1), ("hold", "u8", "n: u8, r: ?u8", 0), ("give", "u8", "r: ?u8, n: u8", 0)]
SETS = {"E": "AB", "F": "BC", "A": "A", "B": "B"}


def load(name, path=None):
    spec = importlib.util.spec_from_file_location(name, path or os.path.join(HERE, name + ".py"))
    m = importlib.util.module_from_spec(spec)
    sys.modules[name] = m
    spec.loader.exec_module(m)
    return m


def parts(t):
    """(ok, none, errors) of a type; errors is None for auto"""
    none, t = t[0] == "?", t.lstrip("?")
    ok, _, e = t.partition("!")
    return ok, none, None if e == "auto" else SETS.get(e, e) if e else ""


def held(e, words=" orelse | catch "):
    """The value in brackets, if it is looser than its place allows."""
    return "(%s)" % e if re.match("(if|match) ", e) or re.search(words, e) else e


class Gen:
    def __init__(self, r):
        self.r, self.n, self.m, self.nest, self.under, self.sloppy = r, 0, 9, 0, 0, r.choice([0, 0, 0, .02, .06])
        self.mode = r.choice(["mixed", "mixed", "ways", "limits"])      # what the bodies have more of: outcomes that are taken late, limits and cleanups
        self.ops = r.sample(OPS, r.choice([3, 4, 5, 6])) + [("note", "void", "k: u8", 0)]
        if self.mode == "limits":
            own = ("nap", "get", "send", "ask", "rest", "hold", "give")
            self.ops = [o for o in OPS if o[0] in own] + [o for o in self.ops if o[0] not in own][-3:] + [o for o in OPS if o[0] == "wipe" and r.random() < .3]
        if self.mode == "ways":
            self.ops = [o for o in OPS if o[0] in ("ready", "ask", "get", "pick")] + [o for o in self.ops if o[0] not in ("ready", "ask", "get", "pick")][-3:]
        self.fns = []

    def wrong(self):
        return self.r.random() < self.sloppy

    def note(self):
        """A mark in the list of operations, mostly with a number of its own."""
        self.m = 10 + (self.m - 9) % 200
        return "note(%s)" % (self.m if self.r.random() < .8 else self.u8(0))

    def fits(self, none, errs):
        """Whether the header of this body has these cases."""
        g = parts(self.gives)
        return self.task or (g[1] or not none) and (g[2] is None or set(errs) <= set(g[2]))

    def new(self):
        self.n += 1
        return "v%d" % self.n

    def program(self):
        r, out = self.r, ["error E = A | B;", "error F = B | C;"]
        if any(o[0] == "mode" for o in self.ops):
            out.append("enum M: u8 { idle, run, stop }")
        out += ["fn %s(%s)%s%s;" % (n, p, "" if g == "void" else " -> " + g, ("", " waits", " waits to its end")[w]) for n, g, p, w in self.ops]
        for k in range(r.choice([0, 0, 1, 1, 2]) if self.mode != "limits" else r.choice([1, 1, 2])):
            out += self.body("h%d" % k, small=True)
        return "\n".join(out + self.body("f")) + "\n"

    def body(self, name, small=False):
        r = self.r
        self.task = not small and r.random() < .2
        gives = "void" if self.task else r.choice(["u8", "?u8", "u8!E", "?u8!E", "u8!A", "?u8!F", "u8!auto", "?u8!auto", "void!E", "void!auto", "void", "bool", "?u8"])
        if small and self.mode == "limits":
            gives = r.choice(["void", "void", "u8", "void!E", "u8!E"])
        self.gives, self.loop, self.clean, self.names = gives, 0, 0, []
        par = [] if self.task or r.random() < .4 else ["a: u8"] if r.random() < .8 else ["a: ?u8"]
        if par:
            self.names.append(("a", par[0][3:]))
        take = ["show(a);" if any(o[0] == "show" for o in self.ops) else "let %s = a orelse %s;" % (self.new(), self.u8(0))] if par == ["a: ?u8"] and not self.wrong() else []
        if self.mode == "limits" and small and r.random() < .6:         # an outcome that is open while something waits, here or in a function below
            t, e = self.outcome(0)
            v = self.new()
            self.names.append((v, t))
            take += ["let %s = %s;" % (v, e), self.pause(), self.outcome_statement(0, (t, v))]
        lines = take + self.block(1 if small else 2, end=True)
        head = "task %s()" % name if self.task else r.choice(["fn", "fn", "fn", "fn", "pub fn"] if small and not gives.endswith("auto") else ["fn"]) + " %s(%s)%s" % (name, ", ".join(par), "" if gives == "void" else " -> " + gives)
        if not self.task:
            self.fns.append((name, gives, par[0] if par else "", 0))
        return [head + " {"] + ["    " + x for x in lines] + ["}"]

    def block(self, deep, end=False, n=None):
        """Lines of a block; `end`: a way must not reach its brace"""
        r, names = self.r, list(self.names)
        out = []
        for _ in range(n if n is not None else r.choice([1, 1, 2, 2, 3] if deep < 2 else [1, 2, 3, 4])):
            out += self.statement(deep)
        if end and parts(self.gives)[0] != "void" and not self.wrong():
            out.append(self.leave() + ";")
        self.names = names
        return out

    def inner(self, deep, end=False, n=None):
        if self.nest > 3:
            return "{ %s; }" % self.note()
        self.nest += 1
        s = "{ " + " ".join(self.block(deep, end, n)) + " }"
        self.nest -= 1
        return s

    def statement(self, deep):
        r = self.r
        k = r.random()
        here = [(t, n) for n, t in self.names if t[0] == "?" or "!" in t]
        if self.mode == "ways" and here and r.random() < .45:
            return [self.outcome_statement(deep, r.choice(here))]
        if self.mode == "limits" and r.random() < .15:
            return self.aside()
        if self.mode == "limits" and r.random() < .5:
            fns = [o for o in self.fns if o[1] == "void"]
            k = r.choice([.55, .55, .55, .85, .85, 2 if not fns else 3, 2])
            if k == 3:
                o = r.choice(fns)
                return ["%s(%s);" % (o[0], self.given(o))]
            if k == 2:
                return [self.pause()]
        if k < .2:
            plain = [o for o in self.ops + self.fns if o[1] == "u8"]
            if plain and k < .02:                                       # a value that goes nowhere
                o = r.choice(plain)
                return ["%s%s(%s);" % ("" if self.wrong() else "_ = ", o[0], self.given(o))]
            return [self.note() + ";"]
        if k < .32:
            v, e = self.new(), self.u8(2)
            self.names.append((v, "u8"))
            return ["let %s = %s;" % (v, e)]
        if k < .5:
            return self.kept(deep)
        if k < .62 and deep and not self.clean:
            self.clean += 1
            loop, self.loop = self.loop, 0
            s = r.choice(["defer", "errdefer"]) + " " + (self.inner(0, n=r.choice([1, 1, 2])) if r.random() < .5 else r.choice([self.note() + ";", self.note() + ";", "nap();" if any(o[0] == "nap" for o in self.ops) else self.note() + ";"]))
            self.clean, self.loop = self.clean - 1, loop
            return [s]
        if k < .72 and deep:
            late = self.late() if self.mode == "ways" else None
            c = "ready() %s %s == 1" % (r.choice(["and", "or"]), late) if late else "ready()" if self.mode == "ways" and r.random() < .7 else self.bool(1)
            s = "if %s %s" % (c, self.inner(deep - 1))
            if r.random() < .4:
                s += " else " + self.inner(deep - 1)
            return [s]
        if (k < .8 or self.mode == "ways" and k < .9) and deep:
            self.loop += 1
            i, n = self.new(), r.choice([1, 2, 2])
            w = r.choice(["for", "while", "loop"])
            if w == "for":
                self.names.append((i, "u8"))
                if r.random() < .2:
                    self.names.remove((i, "u8"))
                    i = "_"
                s = "for %s in 0..%d %s" % (i, n, self.inner(deep - 1))
                self.names = [x for x in self.names if x != (i, "u8")]
                self.loop -= 1
            else:
                s = "%s%s %s" % (w + " " + self.bool(0) if w == "while" else w, "" if self.wrong() else " bound %d" % n, self.inner(deep - 1))
                self.loop -= 1
                s += "" if self.wrong() else " orelse " + r.choice(["{ }", "{ %s; }" % self.note(), self.inner(0)])
            return [s]
        if k < .87 and deep:
            s = "within 5ms " + self.inner(deep - 1, n=r.choice([2, 3]))
            return [s if self.wrong() else s + " catch " + ("{ }" if self.wrong() else "{ %s; }" % self.note() if r.random() < .5 else self.inner(0))]
        if k < .93:
            c = "ready()" if self.mode == "ways" and r.random() < .7 else self.bool(0)
            return [self.leave() + ";"] if r.random() < .2 else ["if %s { %s; }" % (c, self.leave())]
        return [self.outcome_statement(deep)]

    def aside(self):
        """An outcome that is open while another argument waits, in front of it or behind it, mostly under a limit."""
        r = self.r
        v, w = self.new(), self.new()
        wait = r.choice(["rest(1)", "rest(%s)" % self.u8(0), "(get(1) catch 0)", "(ask(2) orelse rest(0))", "hold(rest(1), none)", self.u8(0), "(get(1) catch %s)" % self.leave(True), "(ask(1) orelse %s)" % self.leave(True)]
                        + ["try get(1)"] * 2 * self.fits(False, "AB") + ["try ask(1)"] * 2 * self.fits(True, ""))
        e = "hold(%s, %s)" % (wait, v) if r.random() < .7 else "give(%s, %s)" % (v, wait)
        for _ in range(r.choice([0, 0, 1])):                            # a step, or a call, around it
            e = r.choice(["%s |> hold($, none)", "hold(%s, none)", "%s |> give(none, $)"]) % e
        if r.random() < .12 and self.fits(False, "AB") and not self.clean:    # a cleanup takes it on the way out of `try`
            self.names.append((w, "u8"))
            return ["let %s = ask(%s);" % (v, self.u8(0)), "%s note(%s orelse 1);" % (r.choice(["errdefer", "errdefer", "defer"]), v), "let %s = try get(1) !> hold($, %s);" % (w, v)]
        if r.random() < .12:                                            # the way of the error has it, the way of the value not
            self.names.append((w, "u8"))
            sides = ["1", "get(%s orelse 1)" % v]
            r.shuffle(sides)
            return ["let %s = ask(1);" % v, "let %s = (if %s { %s } else { %s }) catch %s;" % (w, self.bool(0), sides[0], sides[1], r.choice([self.leave(True), "0"])), r.choice(["note(%s orelse %s);" % (v, w), "note(%s);" % w])]
        if r.random() < .35:                                            # who answers may take it then, on the way that has not passed it on
            late = r.choice(["(%s orelse 1)" % v, "(%s orelse 1)" % v, "0", self.leave(True)])
            self.names.append((w, "u8"))
            if r.random() < .3:
                e = "get(1) !> hold($, %s) catch %s" % (v, late)
            elif r.random() < .5:
                e += " within 2ms catch " + late
            else:
                arms = ["ok(x%s) => x%s" % (w, w), "error.Timeout => " + late]
                r.shuffle(arms)
                e = "match (%s within 2ms) { %s }" % (e, ", ".join(arms))
            return ["let %s = ask(%s);" % (v, self.u8(0)), "let %s = %s;" % (w, e)]
        t = "u8!T" if r.random() < .8 else "u8"
        out = ["let %s = ask(%s);" % (v, self.u8(0)), "let %s = %s%s;" % (w, e, " within 2ms" if t != "u8" else "")]
        self.names.append((w, t))
        return out + ([self.outcome_statement(0, (t, w))] if t != "u8" else [])

    def pause(self):
        """A wait, in this body or in a function that it calls."""
        o = self.r.choice([("nap", "void", "", 1)] + 2 * [o for o in self.fns if o[1] in ("void", "u8")])
        e = "%s(%s);" % (o[0], self.given(o))
        if o[1] == "void":
            return e
        self.names.append((self.new(), "u8"))
        return "let v%d = %s" % (self.n, e)

    def kept(self, deep):
        """A name for an outcome, and mostly at once a line that takes it."""
        r = self.r
        t, e = self.outcome(1)
        v = self.new()
        out = ["let %s = %s;" % (v, e)]
        self.names.append((v, t))
        if self.mode == "ways" and deep:                                # taken later, or in a branch, or not at all
            return out + (self.statement(deep) if r.random() < .5 else [])
        if self.mode == "limits" and r.random() < .5:
            out += [self.pause()]
        for _ in range(r.choice([0, 0, 0, 1]) if self.sloppy else 0):
            out += self.statement(0)
        if not self.wrong():
            out.append(self.outcome_statement(deep, (t, v)))
        return out

    def outcome_statement(self, deep, which=None):
        r = self.r
        t, e = which or self.outcome(1)
        ok, none, errs = parts(t)
        if self.wrong():
            return r.choice(["_ = %s;", "%s;"]) % e
        if ok == "void" or r.random() < .35:
            if errs and not none and r.random() < .5:
                return "%s%s catch %s;" % ("_ = " if ok != "void" and not self.wrong() else "", e, self.hand(ok, deep))
            return "match %s %s" % (held(e, " within |> "), self.arms(t, None, deep))
        if r.random() < .06:
            return "%s%s;" % ("" if self.wrong() else "_ = ", self.taken(t, e, deep))
        v = self.new()
        s = "let %s = %s;" % (v, self.taken(t, e, deep))
        self.names.append((v, "u8"))
        return s

    def taken(self, t, e, deep):
        """A u8 out of an outcome of u8"""
        r = self.r
        ok, none, errs = parts(t)
        if (self.fits(none, errs) or self.wrong()) and r.random() < .6 and (not self.clean or self.wrong()):
            return "try " + e
        if none and errs and not self.wrong():
            return "match %s %s" % (held(e, " within |> "), self.arms(t, "u8", deep))
        word = "orelse" if none else "catch"
        if self.wrong():
            word = "catch" if none else "orelse"
        return "%s %s %s" % (e, word, self.hand(ok, deep))

    def hand(self, ok, deep):
        r = self.r
        k = r.random()
        if self.wrong():
            return "{ }" if ok == "void" else "{ %s; }" % self.note()
        if ok == "void":
            return self.inner(0) if k < .5 else self.leave(True)
        if k < .4:
            return self.u8(0)
        if k < .8 or not deep:
            return self.leave(True)
        return "{ " + " ".join(self.block(0) + [self.leave() + ";"]) + " }"

    def arms(self, t, want, deep):
        r = self.r
        ok, none, errs = parts(t)
        names = list(self.names)
        out = []

        def arm(pat, name=None):
            if name:
                self.names.append((name, "u8"))
            if want:
                w = r.choice([name or "7", self.u8(0), self.u8(deep and r.choice([0, 0, 1])), self.leave(True)])
            else:
                bad = "error" in pat or pat == "_" and errs
                w = r.choice([self.note(), self.note(), self.inner(0), "{ }" if not bad or self.wrong() else self.leave(True), self.leave(True)])
                if self.wrong():
                    w = self.u8(0)
            self.names = list(names)
            return "%s => %s" % (pat, w)
        v = self.new()
        out.append(arm("ok(%s)" % v, v) if ok != "void" and r.random() < .9 else arm("ok"))
        rest = (["none"] if none else []) + ["error." + {"T": "Timeout"}.get(x, x) for x in errs]
        r.shuffle(rest)
        if len(rest) > 1 and r.random() < .3:
            rest = [" | ".join(rest[:2])] + rest[2:]
        if r.random() < .35 and rest:
            rest = rest[:r.randrange(len(rest))] + ["_"]
        out += [arm(p) for p in rest]
        if errs and "_" not in rest and self.wrong():
            x = r.choice(["error.C", "none", "_", "error(e)"])
            out.append("%s => %s" % (x, "return e" if x == "error(e)" else "7" if want else self.note()))
        elif errs and "_" not in rest and not self.clean and r.random() < .3:
            e, own = self.new(), r.sample(list(errs), r.choice([0, 0, min(1, len(errs) - 1)]))
            if self.fits(False, set(errs) - set(own)) or self.wrong():
                out = out[:1] + [arm("none")] * none + [arm("error." + {"T": "Timeout"}.get(x, x)) for x in own] + ["error(%s) => return %s" % (e, e)]
        if self.wrong() and len(out) > 1:
            out.pop(r.randrange(len(out)))
        return "{ " + ", ".join(out) + " }"

    def leave(self, way=False):
        """A way out without its semicolon; `way`: it stands in an arm or behind `orelse` or `catch`"""
        w = self.any_leave()
        return "return " + held(w[7:]) if way and w[:7] == "return " else w

    def any_leave(self):
        r = self.r
        k = r.random()
        if self.clean and not self.wrong():
            return "panic(.x)"
        if self.loop and k < .35 or self.wrong():
            return r.choice(["break", "continue"])
        if k < .4:
            return "panic(.x)"
        ok, none, errs = parts(self.gives)
        if self.task:
            return r.choice(["return", "return", "return error.A", "return none"])
        some = [ok == "void" and "return" or "return " + (self.u8(1) if ok == "u8" else self.bool(0) if ok == "bool" else "7")] * 3
        some += ["return none"] * (none or self.wrong()) + ["return error." + r.choice(errs or "AB")] * 2 * (errs is None or bool(errs) or self.wrong())
        if ok == "u8" and (none or errs is None or errs):
            t, e = self.outcome(0)
            t = parts(t)
            if t[0] == "u8" and ((not t[1] or none) and (errs is None or set(t[2]) <= set(errs)) or self.wrong()):
                some += ["return " + e] * 3
        return r.choice(some)

    def outcome(self, deep):
        """(type, text) of an expression that can be absent or fail"""
        r = self.r
        here = [(t, n) for n, t in self.names if t[0] == "?" or "!" in t]
        ops = [o for o in self.ops + self.fns if (o[1][0] == "?" or "!" in o[1]) and not o[1].endswith("auto")]
        if here and r.random() < .3 or not ops:
            if here:
                return r.choice(here)
            return "?u8", "ask(1)" if any(o[0] == "ask" for o in self.ops) else self.force("ask", "?u8", "k: u8", 0) + "(1)"
        o = r.choice(ops)
        t, e = o[1], "%s(%s)" % (o[0], self.given(o))
        if (deep or self.mode == "ways") and r.random() < .3 and parts(t)[0] == "u8":
            u, c = self.chain(t, e)
            t, e = (u, c) if parts(u)[1] or parts(u)[2] else (t, e)
        if r.random() < .12:
            ok, none, errs = parts(t)
            t, e = self.type(ok, none, set(errs) | {"T"}), e + " within 2ms"
        return t, e

    def force(self, *op):
        self.ops.append(op)
        self.again = True
        return op[0]

    def type(self, ok, none, errs):
        name = "".join(sorted(errs))
        SETS.setdefault(name, name)
        return ("?" if none else "") + ok + ("!" + name if name else "")

    def chain(self, t, e):
        r = self.r
        ok, none, errs = parts(t)
        if r.random() < .3:                                             # a plain value in front
            ok, none, errs, e = "u8", False, "", held(self.u8(0), " within ")
        errs = set(errs)
        for k in range(r.choice([1, 1, 2, 3])):
            steps = [o for o in self.ops + self.fns if "u8" in o[2] and parts(o[1])[0] == "u8" and not o[1].endswith("auto") and "?" not in o[2]]
            if not steps:
                break
            o = r.choice(steps)
            g = parts(o[1])
            mark = "!>" if g[1] or g[2] or (k == 0 and (none or errs)) else "|>"
            if self.wrong():
                mark = "|>" if mark == "!>" else "!>"
            e += " %s %s" % (mark, o[0] + ("(%s, $)" % (self.late() or self.u8(0)) if "," in o[2] else r.choice(["", "", "($)"])))
            none, errs = none or g[1], errs | set(g[2])
        if not none and not errs:
            return "u8", e
        return self.type("u8", none, errs), e

    def given(self, o):
        return ", ".join((r"%s" % (self.r.choice(["none", self.u8(0)] + [n for n, t in self.names if t == "?u8"]))) if "?" in p else self.u8(0) for p in o[2].split(", ") if p)

    def late(self):
        """An outcome with a name, taken inside an expression."""
        here = [(t, n) for n, t in self.names if ("!" in t or "?" in t) and parts(t)[0] == "u8" and (not parts(t)[1] or not parts(t)[2])]
        if self.mode == "ways" and here and self.r.random() < .3:
            t, n = self.r.choice(here)
            return "(%s %s %s)" % (n, "orelse" if t[0] == "?" else "catch", self.r.choice([0, 1]))

    def u8(self, deep):
        self.under += 1
        e = self.number(deep) if self.under < 12 else "1"
        self.under -= 1
        return e

    def number(self, deep):
        r = self.r
        late = self.late()
        if late:
            return late
        if self.wrong():
            return self.outcome(0)[1]
        if deep and self.wrong():                                       # an answer to a value that is always there, or two to one fact
            return r.choice(["try %s", "%s orelse 0", "%s catch 0", "match %s { ok(x) => x, none => 0 }"]) % self.u8(0) if r.random() < .7 else "try %s catch 0" % self.outcome(0)[1]
        here = [n for n, t in self.names if t == "u8"]
        k = r.random()
        if k < .4 or not deep and k < .6:
            return str(r.choice([0, 1, 2]))
        if here and k < .75:
            return r.choice(here)
        ops = [o for o in self.ops + self.fns if o[1] == "u8"]
        if ops and k < .85:
            o = r.choice(ops)
            return "%s(%s)" % (o[0], self.given(o))
        if deep and k < .95:
            t, e = self.outcome(deep - 1)
            if parts(t)[0] == "u8" and (parts(t)[1] or parts(t)[2]):
                return self.taken(t, e, 0)
        if deep:
            if r.random() < .5:
                other = self.leave()
                other = [other if other[:5] == "panic" else other + ";", self.u8(0), self.u8(0), self.u8(deep - 1)]
                r.shuffle(other)
                if r.random() < .2:
                    return "if %s { %s } else if %s { %s } else { %s }" % (self.bool(0), other[2], self.bool(0), self.u8(0), other[0])
                return "if %s { %s } else { %s }" % (self.bool(0), self.u8(0), other[0])
            arms = r.choice([["0 => %s", "1..=9 => %s", "_ => %s"], ["0 | 1 => %s", "2..=255 => %s"], ["1 => %s", "_ => %s"], ["0..=1 => %s", "1..=9 => %s", "_ => %s"]] + [["0..=1 => %s", "1..=255 => %s", "_ => %s"], ["0 => %s", "3..=255 => %s"]] * self.wrong())
            return "match %s { %s }" % (self.u8(0), ", ".join(a % self.u8(0) for a in arms))
        return str(r.choice([0, 1]))

    def bool(self, deep):
        r = self.r
        k = r.random()
        if deep and k < .25:
            return "%s %s %s" % (self.bool(0), r.choice(["and", "or"]), self.bool(0))
        if k < .5 and any(o[0] == "ready" for o in self.ops):
            return r.choice(["ready()", "ready()", "not ready()"])
        if k < .55:
            return r.choice(["true", "false"])
        return "%s %s %s" % (self.small(), r.choice(["==", "!=", "<", ">="]), r.choice(["0", "1"]))

    def small(self):
        late = self.late()
        if late:
            return late
        here = [n for n, t in self.names if t == "u8"]
        ops = [o for o in self.ops if o[1] == "u8" and not o[2]]
        return self.r.choice(here + ["1"] * (not here) + [o[0] + "()" for o in ops])


def spoil(r, text):
    """One word changed, as a hand would do it."""
    pairs = {"orelse": "catch", "catch": "orelse", "|>": "!>", "!>": "|>", "defer": "errdefer", "errdefer": "defer", "try ": "", "return;": "break;", "none": "0", "break": "return"}
    at = [m for m in re.finditer(r"\borelse\b|\bcatch\b|\|>|!>|\berrdefer\b|\bdefer\b|\btry |\breturn;|\bnone\b|\bbreak\b", text)]
    if not at:
        return text
    m = r.choice(at)
    return text[:m.start()] + pairs[m.group()] + text[m.end():]


def make(r):
    while True:
        g = Gen(r)
        g.again = False
        text = g.program()
        if not g.again:
            return spoil(r, text) if r.random() < .2 else text


def write(r, count, path, b):
    with open(path, "w") as f:
        for _ in range(count):
            text = make(r)
            try:
                f.write(text + "".join("= " + x + "\n" for x in b.results(text)) + "\n")
            except b.Unread:
                pass


def main():
    a, b = load("outcomes"), load("outcomes_steps")
    r, count = random.Random(int(sys.argv[1])), int(sys.argv[2])
    if len(sys.argv) > 3:
        return write(r, count, sys.argv[3], b)
    seen, differ, runs = collections.Counter(), 0, 0
    for k in range(count):
        text = make(r)
        try:
            x = a.results(text)
        except a.NotRead as e:
            x, why = ["cannot read"], str(e)
        except Exception as e:                                          # only a wrong version comes here
            x, why = ["stops"], repr(e)
        try:
            y = b.results(text)
        except b.Unread as e:
            y, why = ["cannot read"], "steps: " + str(e)
        if x != y:
            differ += 1
            if differ <= int(os.environ.get("SHOW", 3)):
                print("program %d of seed %s differs\n%s" % (k, sys.argv[1], text))
                print("\n".join(["  only the reference: " + z for z in x if z not in y][:5] + ["  only the steps:     " + z for z in y if z not in x][:5]))
                if {"cannot read", "stops"} & set(x + y):
                    print(why)
        codes = {z.split()[0] for z in x if re.match(r"[QR]\d{5} ", z)}
        seen.update(codes or {"cannot read" if x == ["cannot read"] else "accepted"})
        runs += 0 if codes or x == ["cannot read"] else len(x)
    print("programs %d, differ %d, runs %d" % (count, differ, runs))
    print(", ".join("%s %d" % z for z in sorted(seen.items())))
    sys.exit(differ > 0)


if __name__ == "__main__":
    main()
