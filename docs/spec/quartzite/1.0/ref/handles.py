#!/usr/bin/env python3
"""Reference for chapter 7: where each handle is, in which states, and what a program does wrong with it. Python 3, standard library
only. handles_read.py beside it reads the text.

usage: python3 -I handles.py <file.qz>           one line for each finding, `<line>:<column> <code> <sentence>`; exit 1 if there is one,
                                                 3 with `<line>:<column> not read: ..` where a form is not read here
       python3 -I handles.py --check <vectors>   compares every program of the file with the findings that stand behind it

A vector is a line `== <number> <group>`, a program, and a line `-- <line>:<column> <code>` for each finding, in the order of their
places; without one the program is accepted. Behind a Q43103 can stand ` + <line>:<column> <statement>`: written behind the statement at
that place it makes the program an accepted one. That statement is the first of the body whose call can leave the handle in a state that is
not promised, and behind which this holds.

The walk goes through a body once from top to bottom, a loop until nothing changes. It carries for each name the set of states in which
its handle can be, `gone` among them; where ways join, the sets join. Beside it stands one table for the whole body: which handle a name
stands for. What a way out runs and asks is worked out at each way out anew.

Behind Q34006, Q34030, Q34135, Q43001, Q43021 and R25816 the walk goes on as if nothing were wrong, behind any other finding only with the
ways that had none. A wrong type, Q25205 or a stored handle (Q20001), is told alone. Seven codes belong to other pages and are asked here
because a rule of this page rests on them: Q25205, Q34006, Q34030, Q34135, Q43006, Q43204, R25816.
"""
import os
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
from handles_read import OPS, STATES, Fn, Found, Node, NotRead, Param, read     # noqa: E402

GONE, HELD = frozenset(["gone"]), frozenset(["held"])                # nothing is there; what a type without states is in
LEFT = {"Q43007": "when this block is left", "Q43008": "when this `try` leaves", "Q43009": "when this wait is stopped"}
SLUG = dict(x.split() for x in """Q20001 type_not_allowed_here/Q20323 borrowed_state_set_undecided/Q20325 transition_not_on_mut
Q20331 parameter_without_lender/Q25205 quantity_type_mismatch/Q34006 effect_waits_in_lock/Q34030 context_class_not_admitted/Q34135 lock_in_lock
Q43001 claimed_twice/Q43005 linear_value_used_twice/Q43006 static_lent_twice/Q43007 handle_not_given_back/Q43008 linear_value_live_across_try
Q43009 linear_value_live_across_wait/Q43021 claim_not_at_top_level/Q43101 handle_op_wrong_typestate/Q43103 typestate_exit_state_mismatch
Q43104 exit_state_unspecified/Q43105 another_handle_in_name/Q43204 dma_buffer_in_stack_frame/R20201 name_unresolved/R20203 duplicate_name
R25816 error_in_cleanup""".replace("\n", "/").split("/"))
BLOCK = {"store": "flash"}                                           # the store (15.7) lies in the flash: one block, one claim
WAY = {"ok": "the normal return", "none": "`none`", "cancelled": "a stopped wait"}


def states_of(kind):
    return frozenset(STATES.get(kind) or HELD)


def wanted(p):
    """the states in which a header wants p"""
    return states_of(p.type[0]) if p.pre is None else p.pre


def join(*all_):
    out = None
    for st in all_:
        if st is not None:
            out = st if out is None else {x: out.get(x, GONE) | st.get(x, GONE) for x in {**out, **st}}
    return out


def below(n):
    """the nodes right below n"""
    for v in n.__dict__.values():
        for k in v if isinstance(v, list) else [v]:
            k = k[-1] if isinstance(k, tuple) else k
            if isinstance(k, Node):
                yield k


def every(n, limit=False, clean=False):
    """n and every node below it: (it, whether a limit stands around it, whether it is in a cleanup, which no limit from outside reaches)"""
    yield n, limit, clean
    for k in below(n):
        cut = n.kind == "cleanup"
        yield from every(k, not cut and (limit or n.kind == "limit" or n.kind == "within" and k is n.body), clean or cut)


class Frame:
    """what a way out leaves: a `block`, a `loop`, a `limit`; or a `cleanup`, which nothing leaves. clean: the cleanups met so far;
    lock: whether it is the block of a lock; back: {what has to be there at its end: in which states}; got: what has left to here"""
    def __init__(self, kind, block=None, back=None):
        self.kind, self.block, self.lock, self.back, self.clean, self.got = kind, block, back is not None, dict(back or {}), [], {}


class Walk:
    def __init__(self, file):
        self.file, self.found, self.wrong = file, {}, {}
        self.thing, self.frames, self.claimed = {}, [], None         # thing: {name: the handle that it stands for}

    def say(self, code, at, text):
        self.found.setdefault((at, code), text)

    def run(self):
        """[(place, code, sentence)]"""
        for f in self.facts():
            self.heading(f)
            if f.body:
                self.stays(f.body)
                self.function(f)
        self.top()
        left = {at for at, code in self.found if code in LEFT}
        for (at, f, x), (are, ways, want) in self.wrong.items():
            are = are - GONE if at in left else are                  # what is gone where something is left over is said there
            if are:
                self.say("Q43103", at, "`%s` leaves %s %s on %s, promised is %s" %
                         (f.name, "`%s`" % x.text if x else "its result", text(are), " and ".join(ways), text(want)))
        return sorted((at, code, text) for (at, code), text in self.found.items())

    # ---- what goes up and down through the calls
    def facts(self):
        """The functions, each behind those that it calls. waits: `stop` where a limit around a call can stop it, `end` where it waits and
        none can; stopped: there is such a limit; locks: it takes a lock; lends: the parameters whose memory it gives to the hardware"""
        order, open_ = [], []

        def calls(n):
            return [(k.g, limit, clean) for k, limit, clean in every(n) if k.kind == "call" and k.g.kind != "op"]

        def visit(f):
            if f in open_:
                raise NotRead(f.at, "`%s` calls itself (Q38001)" % f.name)
            if f in order:
                return
            open_.append(f)
            nodes, f.stopped = list(every(f.body)) if f.body else [], f.pub or not f.body
            f.handler = f.kind == "fn" and (f.inside or f.started)
            for g, _, _ in calls(f.body) if f.body else ():
                visit(g)
            wait = [(k.g.waits or "never" if k.kind == "call" else "stop", clean) for k, _, clean in nodes if k.kind in ("call", "wait")]
            f.locks = any(k.kind == "lock" or k.kind == "call" and k.g.kind != "op" and k.g.locks for k, _, _ in nodes)
            if f.body:
                f.waits = "stop" if ("stop", False) in wait else "end" if {w for w, _ in wait} - {"never"} else None
            else:
                f.locks = any(p.how == "shared" for p in f.params)
            open_.pop()
            order.append(f)
        for f in self.file.fns.values():
            visit(f)
        for f in reversed(order):                                    # the callers first
            for g, limit, clean in calls(f.body) if f.body else ():
                g.stopped = g.stopped or limit or f.stopped and f.waits == "stop" and not clean
        for f in order:
            f.stopped = f.stopped and f.waits == "stop"
        return order

    def stays(self, n, loops=None):
        """a cleanup is left at its end only; that is asked in all of its text. loops: how many are open in it"""
        if loops is not None and (n.kind in ("try", "return") or n.kind in ("break", "continue") and not loops):
            self.say("R25816", n.at, "a cleanup is left at its end only")
        loops = 0 if n.kind == "cleanup" else loops
        for k in below(n):
            self.stays(k, loops + 1 if loops is not None and n.kind == "loop" and k is n.body else loops)

    # ---- headers
    def heading(self, f):
        ways = f.errors + ["none"] * f.none
        for p in f.params:
            if p.odd or p.type and p.type[0] == "Transfer" and p.how in ("own", "shared"):
                self.say("Q20001", p.at, "%s is not in 1.0" % (p.odd or "a `Transfer` that is not lent"))
            if (f.kind == "task" or f.handler) and p.loan:
                self.say("Q20331", p.at, "nobody lends `%s` to `%s`: write its type without `&`" % (p.text, f.name))
            if p.type is None or p.type[0] == "event":
                continue
            for q in sorted(q for s in [p.pre, p.post] + [s for _, s, _ in p.exits] if isinstance(s, frozenset) for q in s - states_of(p.type[0])):
                self.say("R20201", p.at, "`%s` is no state of `%s`" % (q, p.type[0]))
            if (f.kind == "task" or f.handler) and p.loan:
                continue
            if p.arrow and p.how != "&mut":
                self.say("Q20325", p.at, "`%s` is no `&mut`, and nothing else can come back in another state" % p.text)
            elif p.arrow:
                named = [w for who, _, _ in p.exits for w in who]
                for w in sorted(set(named) - set(ways + ["error"] * bool(f.errors) + ["cancelled"] * (f.waits == "stop"))):
                    self.say("R20201", p.at, "`%s` has no way out `%s`" % (f.name, w))
                if len(set(named)) < len(named):
                    self.say("R20203", p.at, "a way out is named twice")
                miss = [w for w in ways + ["cancelled"] * f.stopped if w not in named and not (w in f.errors and "error" in named)]
                if miss:
                    self.say("Q43104", p.at, "the header of `%s` does not say how it leaves `%s` on %s: write `on %s -> ..`" %
                             (f.name, p.text, " and ".join(WAY.get(w, w) for w in miss), " | ".join(miss)))
            elif p.how == "&mut" and p.written and len(wanted(p)) > 1:
                self.say("Q20323", p.at, "`%s` may come in %s: say how it goes back, for example `-> same`" % (p.text, text(wanted(p))))
        if f.odd and f.odd[1]:
            self.say("Q20001", f.odd[0], "%s is not in 1.0" % f.odd[1])
        elif f.gives and (f.states or HELD) - states_of(f.gives[0]) - HELD:
            self.say("R20201", f.odd[0], "`%s` is no state of `%s`" % (text(f.states - states_of(f.gives[0])), f.gives[0]))

    @staticmethod
    def promise(p, way, errors, came):
        """the states in which a header leaves p on a way out, when it came in `came`; a way out that it does not name leaves any"""
        if p.how != "&mut" or not p.arrow:
            return wanted(p) if p.how == "own" else came if p.how == "&" or len(wanted(p)) > 1 else wanted(p)
        named = {w: s for who, s, _ in reversed(p.exits) for w in who}
        s = p.post if way == "ok" else named.get(way, named.get("error") if way in errors else None)
        return came if s == "same" else states_of(p.type[0]) if s is None else s

    # ---- bodies
    def function(self, f):
        self.f, self.frames = f, []
        start = {p: wanted(p) for p in f.params if p.kept}
        self.thing.update({p: (("channel of", p), ("memory of", p)) if p.type[0] == "Transfer" else p for p in start})
        same = [p for p in start if p.how == "&mut" and len(start[p]) > 1 and (not p.arrow or "same" in [p.post] + [s for _, s, _ in p.exits])]
        # `same` is asked state by state: one walk for each handle that has it and each state in which it can come
        for self.came in [{**start, p: frozenset([q])} for p in same for q in sorted(start[p])] or [start]:
            self.mute = [p for p in same if len(self.came[p]) > 1]
            self.out("ok", f.body.end, self.block(f.body, self.came), "Q43007")

    def out(self, way, at, st, code):
        """the function is left: what comes back is there, in a state that its header promises; what it got for itself is gone"""
        for p in self.f.params if st is not None else ():
            if p.kept and p.how == "own" and self.f.kind == "fn" and not self.f.handler:
                self.over(p, st, at, code)
            elif p.kept and p not in self.mute:
                self.back(p, st[p], self.promise(p, way, self.f.errors, self.came[p]), at, WAY.get(way, way))

    def back(self, x, are, want, at, way):
        """x comes back, or a result where it is None"""
        if not are <= want:
            a, b, c = self.wrong.setdefault((at, self.f, x), (set(), [], set()))
            a.update(are - want)
            b.extend([way] * (way not in b))
            c.update(want)

    def over(self, x, st, at, code):
        there = st.get(x, GONE) - GONE
        if there:
            self.say(code, at, "`%s` is still there%s, %s" % (x.text, in_(there), LEFT[code]))

    def leave(self, st, k, error, at, code):
        """the frames from k on are left, the inner first: the cleanups of a block run, the latest first; then it is asked what is left"""
        frames = self.frames
        for i in range(len(frames) - 1, k - 1, -1):
            for always, body in reversed(frames[i].clean):
                if st is not None and (always or error):
                    self.frames = frames[:i + 1] + [Frame("cleanup")]
                    st = self.block(body, st)
            if st is None:
                break
            back, names = frames[i].back, frames[i].block.names if frames[i].block else []
            for x in back:
                self.back(x, st[x], back[x], at, "the end of its block")
            for x in names:
                self.over(x, st, at, code)
            if any(not st[x] & back[x] for x in back) or any(not GONE & st.get(x, GONE) for x in names):
                st = None                                            # no way goes on that was refused
                break
            st = {x: s for x, s in st.items() if x not in back and x not in names}
        self.frames = frames
        return st

    def arrives(self, k, way, st):
        self.frames[k].got[way] = join(self.frames[k].got.get(way), st)

    def nearest(self, *kinds):
        """the number of the innermost frame of these kinds, None where a cleanup stands before it"""
        for k in range(len(self.frames) - 1, -1, -1):
            if self.frames[k].kind in kinds or self.frames[k].kind == "cleanup":
                return k if self.frames[k].kind != "cleanup" else None
        return -1

    def exit(self, way, at, st, code):
        """a way out of the whole body"""
        if st is None or self.nearest() is None:
            return
        f = self.f
        if f.kind != "task" and way not in ["ok", "cancelled"] + f.errors + ["none"] * f.none:
            raise NotRead(at, "`%s` has no way out `%s` (Q25805)" % (f.name, way))
        self.out(way, at, self.leave(st, 0, way not in ("ok", "none"), at, code), code)

    def stop(self, st, at):
        """a wait is stopped: by each limit around it, and by one around the call of this body"""
        for k in range(len(self.frames) - 1, -1, -1):
            if self.frames[k].kind == "cleanup":
                return
            if self.frames[k].kind == "limit":
                self.arrives(k, "late", self.leave(st, k + 1, True, at, "Q43009"))
        if self.f.stopped:
            self.exit("cancelled", at, st, "Q43009")

    # ---- statements: each gives what is behind it, None where nothing goes on
    def block(self, b, st, lock=None):
        self.frames.append(Frame("block", b, lock))
        for s in b.body:
            st = None if st is None else self.step(s, st)
        st = None if st is None else self.leave(st, len(self.frames) - 1, False, b.end, "Q43007")
        self.frames.pop()
        return st

    def framed(self, kind, do, *args):
        fr = Frame(kind)
        self.frames.append(fr)
        got = do(*args)
        self.frames.pop()
        return got, fr.got

    def behind(self, by, st):
        """a block, a jump, or a value behind `catch` or an arrow"""
        if st is None:
            return None
        return self.block(by, st) if by.kind == "block" else self.step(by, st) if by.kind in ("return", "break", "continue") else self.runs(by, st)

    def step(self, s, st):
        if s.kind in ("do", "let"):
            return self.let(s, st)
        if s.kind == "return":
            return self.give(s, st)
        if s.kind in ("break", "continue"):
            k = self.nearest("loop")
            if k == -1:
                raise NotRead(s.at, "`%s` outside a loop (Q34242)" % s.kind)
            return self.arrives(k, s.kind, self.leave(st, k + 1, False, s.at, "Q43007")) if k is not None else None
        if s.kind == "cleanup":
            self.frames[-1].clean.append((s.always, s.body))
            return st
        if s.kind == "if":
            st = self.runs(s.c, st)
            return join(self.behind(s.a, st), self.behind(s.b, st) if s.b else st)
        if s.kind == "within":
            end, got = self.framed("limit", self.block, s.body, st)
            return join(end, self.behind(s.late, got.get("late")) if s.late else got.get("late"))
        if s.kind == "loop":
            return self.loop(s, self.runs(s.once, st) if s.once else st)
        if s.kind == "static":                                       # it is there at the start of each run, and so it has to be at the end
            if s.name.lasting:
                self.thing[s.name], self.frames[-1].back[s.name] = s.name, HELD
                return {**st, s.name: HELD}
            return st
        assert s.kind == "lock", s.kind
        if self.locked():
            self.say("Q34135", s.at, "a lock inside a lock: write one `lock (a, b)`")
        for i, x in enumerate(s.shared):
            if x in s.shared[:i]:
                return self.say("Q43006", s.places[i], "`%s` stands twice in one `lock`" % x.text)
        lock = {x: wanted(p) for x, p in zip(s.inner, s.shared) if x.kept}
        self.thing.update({x: x for x in lock})
        return self.block(s.body, {**st, **lock}, lock)

    def loop(self, s, head):
        """The ways that come to the head are joined until nothing is new. Behind the loop go on: `break`, the condition where it is false,
        and the part behind `orelse`, which runs when the count is used up and the condition is still true"""
        while head is not None:
            begin = self.runs(s.c, head) if s.c else head
            end, got = self.framed("loop", self.behind, s.body, begin)
            more = join(head, end, got.get("continue"))
            if more == head:
                return join(got.get("break"), begin if s.ends else None, self.behind(s.arm, begin) if s.bound else None)
            head = more
        return None

    def locked(self):
        return any(fr.lock for fr in self.frames)

    def let(self, s, st):
        """a value and the names that it gets; `do` is a value without a name"""
        if s.e.kind == "name":
            st, given = self.move(s.e.name, st, s.at)
        else:
            ways = self.ways(s.e, st)
            if not s.e.gives:                                        # an outcome that is kept or dropped: all its ways go on together
                return join(*ways.values())
            st, given = ways.pop("ok", None), self.given(s.e)
            if join(*ways.values()) is not None:
                raise NotRead(s.at, "an outcome with a handle in it is taken apart where it comes from")
        if st is None:
            return None
        new, on = dict(st), True
        for (x, at), got in zip(s.targets if s.kind == "let" else [(None, s.at)] * len(given), given):
            if got and x is None and self.f.kind != "top":
                on = self.say("Q43007", core(s.e).at, "a handle that comes out here gets no name")
            if not got or x is None:
                continue
            there = st.get(x, GONE)
            if there != GONE:
                self.say("Q43007", at, "`%s` is still there%s, and this would take its place" % (x.text, in_(there - GONE)))
            if GONE <= there and self.thing.setdefault(x, got[0]) != got[0]:
                on = self.say("Q43105", at, "`%s` stands for %s in the whole body, and this is %s: give it a name of its own" %
                              (x.text, called(self.thing[x]), called(got[0])))
            on = on and GONE <= there
            new[x] = got[1]
        return new if on else None

    def give(self, s, st):
        """`return`: each way out of its value is one of the body"""
        if s.e is None:
            return self.exit(s.way, s.at, st, "Q43007")
        if s.e.kind == "name":
            st, given = self.move(s.e.name, st, s.at)
            ways = {"ok": st}
        else:
            ways = self.ways(s.e, st)
            given = self.given(s.e) if s.e.gives and "ok" in ways else []
        if given and self.f.gives and ways["ok"] is not None:
            self.back(None, given[0][1], self.f.states or states_of(self.f.gives[0]), s.at, "the normal return")
        for way, st in ways.items():
            self.exit(way, s.at, st, "Q43007")
        return None

    def move(self, x, st, at):
        """the handle of x is given away: (what is behind it, [(the handle, its states)])"""
        st = self.there(x, st, at)
        if st is not None and x.how == "&":
            st = self.say("Q43101", at, "`%s` is a `&`: it is used and passed on, and not given away" % x.text)
        return (None, []) if st is None else ({**st, x: GONE}, [(self.thing[x], st[x])])

    def there(self, x, st, at):
        """x is used: only the ways on which it is there go on"""
        if GONE <= st[x]:
            self.say("Q43005", at, "`%s` %s gone here" % (x.text, "is" if st[x] == GONE else "may be"))
        return {**st, x: st[x] - GONE} if st[x] != GONE else None

    # ---- expressions: {way out: what is behind it}
    def runs(self, e, st):
        """a value that is data: however it ends, it goes on"""
        return None if st is None else join(*self.ways(e, st).values())

    def ways(self, e, st):
        for p in getattr(e, "parts", ()):
            st = self.runs(p, st)
        if st is None or e.kind == "panic":
            return {}
        if e.kind == "claim":
            old = self.claimed.setdefault(BLOCK.get(e.path, e.path), (e.path, e.at)) if self.claimed is not None else None
            if old is None:
                self.say("Q43021", e.at, "`board.%s.claim` in `%s` would run at every call: a claim stands at the top level" % (e.path, self.f.name))
            elif old[1] != e.at:
                self.say("Q43001", e.at, "`board.%s` is claimed in %d:%d already" % ((old[0],) + old[1]))
        elif e.kind == "wait":
            self.waits(e.at)
            self.stop(st, e.at)
        elif e.kind == "use":
            st = self.there(e.name, st, e.at)
            if st is not None and e.writes and e.name.how == "&":
                st = self.say("Q43101", e.at, "`%s` is a `&`: it is not written" % e.name.text)
        elif e.kind == "either":                                     # the right side of `and` and `or` may not run
            st = self.runs(e.a, st)
            st = join(st, self.runs(e.b, st))
        elif e.kind == "choice":
            st = self.runs(e.c, st)
            st = join(self.behind(e.a, st), self.behind(e.b, st))
        elif e.kind == "limit":
            ways, got = self.framed("limit", self.ways, e.e, st)
            return {**ways, "Timeout": got["late"]} if got.get("late") is not None else ways
        elif e.kind == "try":
            ways = self.ways(e.e, st)
            for way in ways:
                if way != "ok":
                    self.exit(way, e.at, ways[way], "Q43008")
            st = ways.get("ok")
        elif e.kind == "handled":
            ways = self.ways(e.e, st)
            good, late = ways.pop("ok", None), self.behind(e.by, join(*ways.values()))
            if late is not None and e.gives:
                raise NotRead(e.at, "a handler that goes on has no handle to give")
            st = join(good, late)
        elif e.kind == "match":
            st = self.match(e, self.ways(e.e, st))
        elif e.kind == "call":
            return self.call(e, st)
        elif e.kind == "kept":                                       # an outcome that has a name: what it was does not show in a state
            return dict.fromkeys(["ok", *e.ways], st)
        return {} if st is None else {"ok": st}

    def match(self, e, ways):
        if not e.outcome:
            return join(*[self.behind(by, join(*ways.values())) for _, by in e.arms])
        out = []
        for who, by in e.arms:                                       # each way takes the first arm that fits
            mine = [w for w in ways if w in who or "_" in who or "error" in who and w not in ("ok", "none")]
            out.append(self.behind(by, join(*[ways.pop(w) for w in mine])))
        if ways:
            raise NotRead(e.at, "no arm for `%s` (Q25831)" % "`, `".join(ways))
        return join(*out)

    def waits(self, at):
        if self.locked():
            self.say("Q34006", at, "a wait inside a lock")

    def call(self, c, st):
        g = c.g
        if self.locked() and g.kind != "op" and g.locks:
            self.say("Q34135", c.at, "`%s` takes a lock, and one is open here" % g.name)
        if g.kind != "op" and g.handler and (g.inside or any(p.kept and p.how == "own" for p in g.params)):
            self.say("Q34030", c.at, "`%s` is started by an arrow and by nothing else" % g.name)
        lent = [(p, x, at) for p, x, at in c.hands if p.taken or g.kind != "op" and p in g.lends]     # memory that the hardware gets
        own = [(x, at) for p, x, at in lent if x.how == "array"]
        for x, at in own:
            self.say("Q43204", at, "the hardware works in a `static` array or in memory that came as a parameter, and `%s` is neither" % x.text)
        st = self.asks(c, st)
        if st is None or own:
            return {}
        self.f.lends.update(self.thing[x] for _, x, _ in lent if isinstance(self.thing.get(x), Param))
        if g.waits:
            self.waits(c.at)

        def after(way):
            new = dict(st)
            for p, x, _ in c.hands:
                if x.kept and (p.how != "&" or p.taken):
                    new[x] = GONE if p.how == "own" or p.taken else self.promise(p, way, g.errors, st[x])
            return new
        if g.waits == "stop":
            self.stop(after("cancelled"), c.at)
        return {way: after(way) for way in ["ok"] * (not g.never) + g.errors + ["none"] * g.none}

    def asks(self, c, st):
        """what a call or a run line asks of all that it gets, at once: what goes on, None where nothing does"""
        before, on, st = {}, True, dict(st)
        for p, x, at in c.hands + getattr(c, "also", []):            # one thing stands twice in a call only where it is read and nothing else
            others = before.setdefault(x, [])
            if others and set(others + [p.how]) != {"&"}:
                first = next(q for q, y, _ in c.hands + getattr(c, "also", []) if y is x)
                on = self.say("Q43006", at, "`%s` stands here under two names, `%s` and `%s`, and one of them can change it; hand it over once" %
                              (x.text, first.text, p.text))
            others.append(p.how)
        if not on:
            return None
        for p, x, _ in c.hands:
            if p.how == "shared" and x.type and wanted(p) != wanted(x):
                on = self.say("Q43101", c.at, "`%s` wants `%s` as a shared one in %s; it is one in %s" %
                              (c.g.name, x.text, text(wanted(p)), text(wanted(x))))
            if not x.kept:
                continue
            are = st.get(x, GONE)
            if GONE <= are:
                self.say("Q43005", c.at, "`%s` %s gone here" % (x.text, "is" if are == GONE else "may be"))
            if are != GONE and x.how == "&" and p.how != "&":
                self.say("Q43101", c.at, "`%s` wants `%s` %s; here it is a `&`" % (c.g.name, x.text, "as a `&mut`" if p.how == "&mut" else "for itself"))
                on = False
            elif not are - GONE <= wanted(p):
                self.say("Q43101", c.at, "`%s` wants `%s` in %s; here it %s in %s" %
                         (c.g.name, x.text, text(wanted(p)), "is" if len(are) == 1 else "may be", text(are - GONE - wanted(p))))
            st[x] = are & wanted(p)
            on = on and bool(st[x])
        return st if on else None

    def given(self, e):
        """[(the handle that comes out, its states)], None where it is data"""
        c = core(e)
        gives = c.gives if isinstance(c.gives, list) else [c.gives]
        if c.kind == "claim":
            return [((port, c.at) if gives[1:] else ("claimed", c.at), frozenset([c.state]) if c.state else HELD) for _, port in gives]
        things = [self.thing[x] for p, x, _ in c.hands if x.kept and (p.taken or p.how == "own" and (c.g.kind == "op" or p.type == c.gives))]
        if c.g.kind != "op":                                         # what a function gives back is what it got for itself, if it got one such
            return [(things[0] if len(things) == 1 else ("made", c.at), c.g.states or states_of(c.gives[0]))]
        if c.g.name == "start":
            return [(tuple(things), frozenset(["Running"]))]
        if c.g.name == "split":
            return [((port, things[0]), HELD) for _, port in gives]
        return [(things[0][0], HELD), (things[0][1], HELD), None]

    # ---- the file
    def top(self):
        """the top level from top to bottom. A run line and an arrow take their handles for good; nothing is asked at the end"""
        self.f = Fn("top", "the top level", (0, 0))
        self.frames, self.claimed, st = [], {}, {}
        for n in self.file.items:
            if n.kind == "begin":
                self.runs(Node("data", n.at, parts=n.parts), {})
                self.asks(n, st)
                st = {**st, **{x: GONE for _, x, _ in n.hands if x.kept}}
            elif n.kind == "shared":
                self.ways(n.e, {})
                if n.e.state and n.e.state not in wanted(n.name):
                    self.say("Q43101", n.e.at, "a claim gives a `%s`, and `%s` is one in %s" % (n.e.state, n.name.text, text(wanted(n.name))))
            else:
                st = self.let(n, st) or st


def core(e):
    """the call or the claim that a handle comes from"""
    while e.kind in ("try", "limit", "handled"):
        e = e.e
    return e


def text(states):
    return " or ".join(sorted("there" if s == "held" else s for s in states))


def in_(states):
    return "" if states == HELD else ", in " + text(states)


def called(t):
    """a handle in words"""
    if not isinstance(t, tuple):
        return "`%s`" % t.text
    if not isinstance(t[0], str):
        return "the transfer on %s with %s" % (called(t[0]), called(t[1]))
    return "the %s `%s`" % (t[0], t[1].text) if isinstance(t[1], Param) else "another one"


def judge(text):
    """[(place, code, sentence)]"""
    return judged(text)[0]


def judged(text):
    """the findings, and the walk that has them, None where a type is wrong"""
    try:
        w = Walk(read(text))
        return w.run(), w
    except Found as e:
        return [(e.at, e.code, e.text)], None


def edits(text, w):
    """{the place of a Q43103: (the place of a statement, what is written behind it)}: the operation that takes the handle back, behind the
    first statement whose call can leave it, on one of its ways out, in a state that is not promised; but only where the program with it is
    accepted, else behind the next such statement"""
    out = {}
    for (at, f, x), (_, ways, want) in w.wrong.items():
        word = "defer" if {WAY["ok"], WAY["none"], "the end of its block"} & set(ways) else "errdefer"
        for (kind, name), g in OPS.items():
            if x and kind == x.type[0] and len(g.params) == 1 and not g.errors and not g.waits and g.params[0].arrow and g.params[0].post <= want:
                for s in [n for n, _, _ in every(f.body or Node("none", at)) if n.kind == "do" and hasattr(n, "end") and core(n.e).kind == "call"]:
                    if any(y is x and p.arrow and any(q is None or q != "same" and not q <= want for q in [p.post] + [q for _, q, _ in p.exits])
                           for p, y, _ in core(s.e).hands):
                        lines, new = text.split("\n"), "%s %s.%s();" % (word, x.text, name)
                        line, column = s.end
                        lines[line - 1] = lines[line - 1][:column] + " " + new + lines[line - 1][column:]
                        if at not in out and not judge("\n".join(lines)):
                            out[at] = s.at, new
    return out


def lines_of(text):
    """the findings as they stand in a file of vectors"""
    got, w = judged(text)
    add = edits(text, w) if w else {}
    return ["%d:%d %s" % (at + (code,)) + (" + %d:%d %s" % (add[at][0] + (add[at][1],)) if code == "Q43103" and at in add else "") for at, code, _ in got]


def vectors(text):
    """[(number, group, program, its lines)]"""
    out = []
    for piece in ("\n" + text).split("\n== ")[1:]:
        head, *lines = piece.split("\n")
        number, group = head.split(" ", 1)
        out.append((int(number), group, "\n".join(x for x in lines if x[:3] != "-- ") + "\n", [x[3:] for x in lines if x[:3] == "-- "]))
    return out


def main():
    a = [x for x in sys.argv[1:] if x != "--check"]
    if len(a) != 1:
        sys.exit(__doc__)
    source = open(a[0], encoding="utf-8").read()
    if "--check" not in sys.argv:
        try:
            got, w = judged(source)
        except NotRead as e:
            print("%d:%d not read: %s" % (e.at + (e.text,)))
            sys.exit(3)
        add = edits(source, w) if w else {}
        for at, code, sentence in got:
            print("%d:%d %s %s: %s" % (at + (code, SLUG[code], sentence)))
            if code == "Q43103" and at in add:
                print("    fix: `%s` behind %d:%d" % ((add[at][1],) + add[at][0]))
        sys.exit(1 if got else 0)
    bad = 0
    for number, group, program, want in vectors(source):
        try:
            got = lines_of(program)
        except NotRead as e:
            got = ["%d:%d not read" % e.at]
        if got != want:
            bad += 1
            print("program %d (%s): %s, expected %s" % (number, group, got, want))
    print("%d programs, %d differ" % (len(vectors(source)), bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
