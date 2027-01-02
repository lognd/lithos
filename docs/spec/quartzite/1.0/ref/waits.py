#!/usr/bin/env python3
"""Reference for chapter 11: which change can be lost, which waits need a limit, which nobody can answer, and how long a release can wait.
Python 3, standard library only.   python3 -I waits.py <file>            judges every program of the file
                                   python3 -I waits.py --check <file>    compares every program with the result that stands behind it (`= ..`)

A program is a list of items; a line that begins with `=` holds its result and ends it, and so does a blank line. `#` starts a comment.
  tick 99 101;                    in 100 units of time fall 99 to 101 ticks; without this line all numbers of times count ticks
  event go;  shared level cfg;    events, latches of one bit; shared objects
  queue q;                        `await q` waits for a value in it, `await room q` for a free place
  op print 2;                     an operation that waits; the chip ends it after at most 2. Without a number: when something comes, perhaps
  op erase 25 whole memory;       never. `whole`: no limit stops it (11.7). `memory`: a transaction in which it waits (12.4)
  op gyro bus;                    a call of a driver that moves its bytes itself: work, no wait (11.7)
  fn fetch { .. }                 a function; the names of values are those of the context that calls it
  every ctl { .. }  handler rx { .. }  start go work { .. }  background log { .. }        the contexts; `work` is started by the event `go`
  await go;  await go within 5;   waits for an event, or for a condition that reads the shared objects named (`await level cfg;`)
  do print;  do line v within 5;  an operation; `v` is what came in.   sleep 3;   do gyro v;
  call fetch;  call fetch within 5;  within 5 { .. }      if the limit passes, or `fetch` fails, the body goes on behind; with `try ..` it fails
  signal go;  clear go;  push q;  pop q v;
  read level a;                   takes a copy;  let b a c;  computes b from a and c, without them it is a constant
  write level b;                  stores what is computed from b;  write level level;  from its own value;  write level;  a constant
  lock level cfg { .. }           what is read and written inside is the open object
  defer { .. }  errdefer { .. }   a cleanup of the block in which it stands; the second runs only if an error or a limit leaves the block
  if { .. } else { .. }           either way can be taken; `else` may be absent
  loop 8 { .. }                   at most 8 rounds;  for 8 { .. }  exactly 8;  loop { .. }  without a bound
  leave;  fail;  break;           leaves the body; leaves it with an error; leaves the innermost loop
A place is the number of a statement in its body, counted from 1 in the order of the text: `ctl.2`; behind a call `ctl.2/fetch.1`.
The result is the list of findings, or `ok`; then `ctl S=6 o=1` for each task: the longest time that a release can wait, with the ticks that a
limit can last (11.7), and the most waits outside of transactions (`H=`: the part of S inside of them); and `log go` for each background task
that waits for `go` without a limit.
  Q34001 a wait or a call on a bus in a handler;  Q34006 in a lock;  Q34135 a lock in a lock;  Q43006 one object twice in `lock`
  Q34134 this store can bury a change of somebody else            Q34248 a limit shorter than the work under it that no limit stops
  Q34203 loop without a bound, but directly in the body of a background task             Q34240 a round of such a task without a wait
  Q34207 condition without a limit;  Q34208 event or operation without a limit;  Q34220 nobody can answer this wait, or start this task
  Q34215 a second one waits for this event, is started by it or clears it;  Q33301 a second task is started by it;  Q34250 it is not alone in `await`
"""
import re, sys
from collections import namedtuple
from fractions import Fraction
from itertools import combinations
from math import ceil

NEVER = 10 ** 9                                                                  # the length of a wait that nothing ends
NONE = frozenset()
WAITS, PLAIN = ("await", "do", "sleep"), "call signal clear push pop read let write leave fail break".split()
WITH_BLOCK = "within lock defer errdefer if loop for".split()
Statement = namedtuple("Statement", "no op names number parts tried")


class Program:
    def __init__(self, text):
        self.t, self.i, self.tick = re.findall(r"\w+|[{};]", text), 0, None
        self.what, self.time, self.marks, self.fns, self.contexts = {}, {}, {}, {}, []       # name -> event | shared | op; op -> time
        while self.i < len(self.t):
            head = self.next()
            if head == "tick":
                self.tick = int(self.next()), int(self.next())
                self.want(";")
            elif head in ("event", "shared", "queue", "op"):
                names = self.names()
                self.want(";")
                if head == "op":
                    self.time[names[0]], self.marks[names[0]] = next((int(n) for n in names if n.isdigit()), None), names[1:]
                    names = names[:1]
                names += ["room " + q for q in names] * (head == "queue")
                self.what.update({n: head if head in ("event", "op") else "shared" for n in names})
            elif head in ("fn", "every", "handler", "start", "background"):
                event = self.next() if head == "start" else None
                name, self.no = self.next(), 0
                body = (name, head, event, self.block())
                if head == "fn":
                    self.fns[name] = body
                else:
                    self.contexts.append(body)
            else:
                raise SystemExit("unknown item `%s`" % head)

    def lasts(self, n):
        """how long a limit or a `sleep` of n can last: ceil(n * f) + 1 ticks, each as long as the slowest clock makes it"""
        return n + 1 if self.tick is None else (ceil(Fraction(n * self.tick[1], 100)) + 1) * Fraction(100, self.tick[0])

    def next(self):
        self.i += 1
        return self.t[self.i - 1]

    def want(self, w):
        if self.next() != w:
            raise SystemExit("`%s` where `%s` is due" % (self.t[self.i - 1], w))

    def names(self):
        out = []
        while self.t[self.i] not in ("{", "}", ";", "within"):
            w = self.next()
            out.append("room " + self.next() if w == "room" else w)
        return out

    def block(self):
        self.want("{")
        out = []
        while self.t[self.i] != "}":
            op, tried, n, parts = self.next(), False, None, []
            if op == "try":
                op, tried = self.next(), True
            if op not in WAITS and op not in PLAIN + WITH_BLOCK:
                raise SystemExit("unknown statement `%s`" % op)
            self.no += 1
            no, names = self.no, self.names()
            if self.t[self.i] == "within":
                self.i, n = self.i + 2, int(self.t[self.i + 1])
            elif names and names[-1].isdigit():
                n = int(names.pop())
            if op in WITH_BLOCK:
                parts = [self.block()]
                if self.t[self.i] == "else":
                    self.i += 1
                    parts.append(self.block())
            else:
                self.want(";")
            out.append(Statement(no, op, names, n, parts, tried))
        self.i += 1
        return out


# One way through a body up to a place: where the last read of each object stands, in the open lock with that place or "out"; the objects behind
# whose last read a wait stands; for each name of a value the copies in it and the objects for which it is new, for it came behind such a wait;
# what was signalled; the events whose signal was taken; whether a wait was passed since the body and since the round began.
Way = namedtuple("Way", "read waited value sent taken body round")
# All ways to a place, and the greatest numbers on any: S the sum of the waits, H its part in transactions, o the number of the others, U its part
State = namedtuple("State", "ways S H o U")                                      # that no limit around stops: whole operations and cleanups
each = lambda state, change: state._replace(ways=frozenset(change(w) for w in state.ways))
order = lambda place: [(int(n), f) for f, n in re.findall(r"(\w+)\.(\d+)", place)]
number = lambda t: str(int(t)) if t == int(t) else "%.2f" % (ceil(t * 100) / 100)
# What stands around a statement: the limits that can stop a wait here, with their lengths, the open locks, the loop without a bound; `top`: nothing.
Env = namedtuple("Env", "place limits locks loop top")
START = Way(NONE, NONE, NONE, NONE, NONE, False, False)


def join(outs, way, state):
    if state is not None:
        old = outs.get(way)
        outs[way] = state if old is None else State(old.ways | state.ways, *map(max, old[1:], state[1:]))


def reads(w, objects, at, name=None):
    """the objects are read, or something else comes in: `name` is a copy of it. For these objects no value is new any more"""
    value = [(n, c, new - objects) for n, c, new in w.value if n != name]
    value += [(name, frozenset((x, at) for x in objects), w.waited - objects)] if name else []
    return w._replace(read=frozenset([r for r in w.read if r[0] not in objects] + [(x, at) for x in objects]), waited=w.waited - objects, value=frozenset(value))


def made(w, names):
    """the copies in a value that is computed from these names, and the objects for which it is new"""
    parts = [(c, new) for n, c, new in w.value if n in names]
    return NONE.union(*[c for c, _ in parts]), NONE.union(*[new for _, new in parts])


def loses(w, x, names, lock):
    """a store of x on this way, computed from these names: can it bury a change of x that this release does not know?"""
    (copies, new), last = made(w, names), dict(w.read).get(x)
    now = lock and (x in names or (x, lock) in copies)                           # it is computed from what x is now
    return not now and (any(y == x for y, _ in copies) or (last not in (None, lock) and x not in new))


class Walk:
    """Follows every way through the body of one context; no condition is looked at. `closed`: the waits that no way passes, or `by_limit` only; `steady`: here the condition holds"""
    def __init__(self, program, context, closed=None, by_limit=False, steady=NONE):
        self.p, self.closed, self.by_limit, self.steady, self.depth = program, closed or NONE, by_limit, steady, 0
        self.name, self.kind, self.event, body = context
        self.waits, self.signals, self.clears, self.late, self.found = {}, {}, {}, {}, {}     # by place; late: the stores that can bury a change
        self.loops, self.stuck = {}, []         # loops without a bound: number -> (its statement, a way leads out, what every way to it has signalled)
        self.end = self.run(body, frozenset([START]))
        if self.kind == "background" and self.end and closed is None:
            self.found.update({self.name: "Q34240"} if not all(w.body for w in self.end.ways) else {})
            self.run(body, frozenset(START._replace(read=w.read, waited=w.waited) for w in self.end.ways))       # it knows what the last run read

    def run(self, body, ways):
        ends = {}
        for st in self.block(body, Env(self.name + ".", (), {}, None, True), State(ways, 0, 0, 0, 0)).values():
            join(ends, "end", st)
        return ends.get("end")

    def block(self, statements, env, state):
        """the ways out of a block, each with its state"""
        outs, cleanups = {}, []
        for s in statements:
            if s.op in ("defer", "errdefer") or state is None:                   # what cannot be reached is not looked at
                cleanups.append(s)
                continue
            ways = self.statement(s, env, state)
            state = ways.pop("end", None)
            for way, st in ways.items():
                self.leave(outs, way, st, cleanups, env)
        self.leave(outs, "end", state, cleanups, env)
        return outs

    def leave(self, outs, way, state, cleanups, env):
        for s in reversed(cleanups):                                             # no limit around the block reaches into a cleanup
            if state is not None and (s.op == "defer" or way == "fail" or isinstance(way, tuple)):
                new = self.block(s.parts[0], env._replace(limits=(), top=False), state._replace(S=0, U=0)).get("end")
                state = new and new._replace(S=min(NEVER, state.S + new.S), U=min(NEVER, state.U + new.S))
        join(outs, way, state)

    def statement(self, s, env, state):
        place, inside, x, outs = env.place + str(s.no), env._replace(top=False), s.names[0] if s.names else None, {}
        if s.op in WAITS and (s.op != "do" or "bus" not in self.p.marks[x]):
            return self.wait(s, place, env, state)
        if s.op == "do":                                                         # work: no turn, no time for S, no limit ends it
            self.found.update({place: "Q34001" if self.kind == "handler" else "Q34006"} if self.kind == "handler" or env.locks else {})
            return {"end": each(state, lambda w: reads(w, NONE, None, *s.names[1:]))}
        if s.op in ("leave", "fail", "break"):
            return {s.op: state}
        if s.op in ("signal", "push", "pop", "write"):
            self.signals[place] = ("room " + x if s.op == "pop" else x, env.loop)
            if s.op == "write" and any(loses(w, x, s.names[1:], env.locks.get(x)) for w in state.ways):
                self.late[place] = x
            sent, name = NONE if s.op in ("push", "pop") else {x}, s.names[1] if s.op == "pop" and s.names[1:] else None
            return {"end": each(state, lambda w: reads(w, NONE, None, name)._replace(sent=w.sent | sent))}
        if s.op == "clear":
            self.clears[place] = x
            return {"end": each(state, lambda w: w._replace(taken=w.taken | {x}))}
        if s.op == "read":
            return {"end": each(state, lambda w: reads(w, frozenset([x]), env.locks.get(x, "out"), *s.names[1:]))}
        if s.op == "let":
            return {"end": each(state, lambda w: w._replace(value=frozenset([v for v in w.value if v[0] != x] + [(x,) + made(w, s.names[1:])])))}
        if s.op in ("loop", "for"):
            return self.rounds(s, place, env, state, env.top and self.kind == "background")
        if s.op == "if":
            for part in s.parts + [[]] * (len(s.parts) < 2):
                for way, st in self.block(part, inside, state).items():
                    join(outs, way, st)
        elif s.op == "lock":
            if env.locks or len(set(s.names)) < len(s.names):
                self.found[place] = "Q34135" if env.locks else "Q43006"
            shut = lambda marks: frozenset((y, "out" if at == place else at) for y, at in marks)         # behind the lock others can change it
            for way, st in self.block(s.parts[0], inside._replace(locks=dict(env.locks, **{y: place for y in s.names})), state).items():
                join(outs, way, each(st, lambda w: w._replace(read=shut(w.read), value=frozenset((n, shut(c), new) for n, c, new in w.value))))
        else:                                                                    # call and within
            self.depth += 1
            mark, body = ("stop", self.depth), s.parts[0] if s.parts else self.p.fns[x][3]
            inside = inside._replace(limits=env.limits + ((mark, self.p.lasts(s.number or 0)),) * self.counts(s, env), place="%s/%s." % (place, x) if x else env.place)
            if x and "/%s." % x in env.place:
                raise SystemExit("`%s` calls itself" % x)
            for way, st in self.block(body, inside, state._replace(S=0, H=0, U=0)).items():
                most = st.S
                if s.number is not None:                                         # when it passes, what no limit stops is left
                    most = min(most, self.p.lasts(s.number) + st.U)
                    if s.number < st.U and (st.U < NEVER or self.kind == "background"):
                        self.found[place] = "Q34248"
                if way == mark or (x and way in ("fail", "leave")):
                    way = "fail" if s.tried and way != "leave" else "end"
                join(outs, way, State(st.ways, min(NEVER, state.S + most), state.H + min(most, st.H), st.o, min(NEVER, state.U + st.U)))
        return outs

    def counts(self, s, env):                                                    # where the time of two limits is over the outer one counts
        return s.number is not None and (not env.limits or self.p.lasts(s.number) < env.limits[-1][1])

    def rounds(self, s, place, env, state, mine):
        """`mine`: directly in the body of a background task, where a loop needs no bound"""
        endless, outs, end, head, n = s.number is None, {}, {}, state, 0
        if s.op == "loop" and not endless:
            join(end, "end", state)
        while head and n < (NEVER if endless else s.number):
            head = each(head, lambda w: w._replace(round=False)) if endless else head
            ways, n = self.block(s.parts[0], env._replace(loop=s.no if mine and endless else env.loop, top=False), head), n + 1
            last = ways.pop("end", None)
            for way, st in ways.items():
                join(outs, way, st)
            if endless and last:
                if mine and not all(w.round for w in last.ways):
                    self.found[self.name] = "Q34240"
                last = State(head.ways | each(last, lambda w: w._replace(round=False)).ways, *last[1:])
                if last.ways == head.ways:                                       # another round shows nothing new
                    break
            elif s.op == "loop" or n == s.number:
                join(end, "end", last)
            head = last
        if endless and mine:
            self.loops[s.no] = s, bool(outs), frozenset.intersection(*[w.sent for w in state.ways])
        elif endless:
            self.found[place] = "Q34203"
        join(end, "end", outs.pop("break", None))
        return dict(outs, **end)

    def wait(self, s, place, env, state):
        x = s.names[0] if s.names else None
        kind = self.p.what[x] if x else "sleep"
        chip, marks = (self.p.time[x], self.p.marks[x]) if kind == "op" else (None, ())
        whole, memory, own = "whole" in marks, "memory" in marks, None if s.number is None else self.p.lasts(s.number)
        longest = chip if whole else min(NEVER if n is None else n for n in (own, chip))
        mixed = s.op == "await" and len(s.names) > 1 and "event" in [self.p.what[n] for n in s.names]
        self.found.update({place: "Q34250"} if mixed else {place: "Q34248"} if whole and s.number is not None and s.number < chip else {})
        first = x not in NONE.union(*[w.taken for w in state.ways]) and self.waits.get(place, (True,))[-1]         # on no way was it taken before
        self.waits[place] = (kind, s.names[:1] if kind == "op" else s.names, longest < NEVER or bool(env.limits), bool(env.locks), env.loop, first)
        if place in self.closed:
            self.stuck.append((env.loop, frozenset.intersection(*[w.sent for w in state.ways])))
            if not self.by_limit:
                return {}
        result = s.names[1] if kind == "op" and s.names[1:] else None

        def behind(came):
            def change(w):
                w = w._replace(waited=frozenset(y for y, _ in w.read), body=True, round=True, taken=w.taken | {x} if kind == "event" and came else w.taken)
                w = reads(w, frozenset(s.names) if kind == "shared" else NONE, "out")                             # a condition reads its objects
                return reads(w, NONE, None, result) if came else w._replace(value=frozenset(v for v in w.value if v[0] != result))
            return each(State(state.ways, min(NEVER, state.S + longest), state.H + longest * memory, state.o + (not memory), min(NEVER, state.U + longest * whole)), change)
        outs = dict([("end", behind(True))] * (place not in self.closed or place in self.steady) + [(m, behind(False)) for m, _ in env.limits if not whole and place not in self.steady])
        if self.counts(s, env) and place not in self.steady and kind != "sleep" and not whole and (chip is None or s.number < chip):       # its own limit can pass
            join(outs, "fail" if s.tried else "end", behind(False))
        return outs


def answers(program, walks):
    """what each context signals again and again, or once but surely: the least sets; and a function that gives the waits of context k that nobody
    else can answer. An operation is answered by the hardware"""
    again, once = [NONE for _ in walks], [NONE for _ in walks]
    changes = [frozenset(x for x, _ in w.signals.values()) for w in walks]
    ends = [w.end.ways if w.end else NONE for w in walks]                        # the ways on which a body ends, and so begins again

    def others(k, sets):
        return NONE.union(*[s for j, s in enumerate(sets) if j != k])

    def lost(k):
        out, before = set(), NONE.union(*[w.taken for w in ends[k]])
        for p, (kind, names, _, _, _, first) in walks[k].waits.items():
            if kind in ("event", "shared") and not others(k, again) & set(names):
                sure = {x for j, s in enumerate(once) if j != k for x in s if kind == "event" or x not in others(j, changes)}
                if not sure & set(names) or (kind == "event" and not first or names[0] in before):       # this wait comes once, and so does its answer
                    out.add(p)
        return out
    old = None
    while old != (again, once):
        old = again[:], once[:]
        for k, w in enumerate(walks):
            shut, held = lost(k), [no for no, (_, out, _) in w.loops.items() if not out]
            steady = {p for p, f in w.waits.items() if f[0] == "shared" and not others(k, again) & set(f[1])}   # a condition that nobody changes again
            v = Walk(program, program.contexts[k], shut, False, steady)
            if held:                                                             # what every way to this loop signals, before it can get stuck
                sure = [sent for loop, sent in v.stuck if loop != held[0]] + [sent for no, (_, _, sent) in v.loops.items() if no == held[0]]
                more = {x for x, no in w.signals.values() if no == held[0] and program.what.get(x) != "event"}          # the loop stores it anew
                once[k] = frozenset.intersection(*sure) - NONE.union(more, *[u.sent for u in ends[k]])
            if (w.kind != "start" or w.event in others(k, again)) and all(w.waits[p][2] for p in shut):          # it starts, and no wait can hold it;
                holds = [(steady - shut).union(c) for n in range(len(steady & shut) + 1) for c in combinations(sorted(steady & shut), n)]
                stays = {no for no, (s, _, _) in w.loops.items() if not all(Walk(program, program.contexts[k][:3] + ([s],), shut, True, h).loops[no][1] for h in holds)}
                again[k] = frozenset(x for x, inside in v.signals.values() if not stays - {inside})              # but perhaps a loop
    return lost, others, again, changes


def judge(program):
    walks = [Walk(program, c) for c in program.contexts]                         # as if every wait could be answered
    lost, others, again, changes = answers(program, walks)
    found, user = [], {}
    for k, w in enumerate(walks):
        mine = [(p, c, "") for p, c in w.found.items()]
        for p, (kind, _, limited, locked, _, _) in w.waits.items():
            free = None if limited or w.kind == "background" else "Q34207" if kind == "shared" else "Q34208"
            code = "Q34001" if w.kind == "handler" else "Q34006" if locked else free
            mine += [(p, code, "")] if code else []
        named = {p for p, c, _ in mine if c != "Q34248"}
        mine += [(p, "Q34220", "") for p in lost(k) - named] + [(p, "Q34134", "") for p, x in w.late.items() if x in others(k, changes)]
        if w.kind == "start" and w.event not in others(k, again):
            mine.append((w.name, "Q34220", ""))
        uses = [(p, f[1][0]) for p, f in w.waits.items() if f[0] == "event"] + list(w.clears.items())
        for p, x in ([(w.name, w.event)] if w.kind == "start" else []) + sorted(uses, key=lambda u: order(u[0])):          # an event has one use
            if p == w.name and any(v.event == x for v in walks[:k]):
                mine.append((p, "Q33301", " " + x))
            elif (user.setdefault(x, k) != k or (x == w.event and p in w.waits)) and (k, x) not in user:
                user[k, x] = True
                mine.append((p, "Q34215", " " + x))
        found += ["%s %s%s" % (c, p, x) for p, c, x in sorted(mine, key=lambda m: (order(m[0]), m[1], m[2]))]
    out = ["ok"]
    for w in walks if not found else []:
        free = [x for p in sorted(w.waits, key=order) if not w.waits[p][2] for x in w.waits[p][1]]
        if w.kind != "background" and w.waits:
            out.append("%s S=%s o=%d" % (w.name, number(w.end.S), w.end.o) + (" H=%s" % number(w.end.H) if w.end.H else ""))
        elif free:
            out.append("%s %s" % (w.name, "+".join(dict.fromkeys(free))))
    return ", ".join(found or out)


def read(text):
    """the programs of a file, each with the result that stands behind it"""
    text = re.sub(r"(?m)^#.*\n|[ \t]*#.*", "", text) + "\n"
    return [(body.strip(), result.strip() if mark else None) for body, mark, result in re.findall(r"((?:(?!=).*\S.*\n)+)(?:(=)(.*))?", text)]


def main():
    files, check = [a for a in sys.argv[1:] if not a.startswith("--")], "--check" in sys.argv
    if len(files) != 1:
        sys.exit(__doc__)
    bad, n = 0, 0
    for n, (text, want) in enumerate(read(open(files[0]).read()), 1):
        got = judge(Program(text))
        bad += got != want
        if not check or got != want:
            print("program %d: %s" % (n, got) + (", expected %s" % want if check else ""))
    print("%d programs, %d differ" % (n, bad) if check else "", end="\n" * check)
    sys.exit(check and bad > 0)


if __name__ == "__main__":
    main()
