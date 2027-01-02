#!/usr/bin/env python3
"""Wrong versions of waits.py. Each must be found by the second program and be seen by at least five programs of waits.txt.
usage: python3 -I waits_wrong.py <most random programs for each> [first] [last]"""
import importlib.util
import os
import random
import signal
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
LOCK, FREE = "next(iter(env.locks.values()), ", "s.number is not None and kind != \"sleep\""
WRONG = [
    # what others can change (11.3, 11.4)
    ("only the place of the last read counts, not where a value comes from", ("any(y == x for y, _ in copies) or ", "")),
    ("only where a value comes from counts, not the last read", (" or (last not in (None, lock) and x not in new)", "")),
    ("an old copy is refused also beside the value of now", ("now = lock and (x in names or (x, lock) in copies)", "now = False")),
    ("what came in behind a wait is refused as well", ("and x not in new)", ")")),
    ("what came in without a wait may be stored", ("w.waited - objects)] if name", "frozenset(r[0] for r in w.read) - objects)] if name")),
    ("a constant may be stored behind a read", ("last not in (None, lock) and x not in new)", "last not in (None, lock) and x not in new and names)")),
    ("the lock of another object covers a read and a store", ('env.locks.get(x, "out")', 'env.locks.get(x, %s"out"))' % LOCK), ("env.locks.get(x))", "env.locks.get(x, %sNone)))" % LOCK)),
    ("a lock that was closed is the same when it opens again", ('"out" if at == place else at)', "at)")),
    ("every read has to stand in the lock, not only the last", ("[r for r in w.read if r[0] not in objects]", '[r for r in w.read if r[0] not in objects or r[1] == "out"]'),
     ("last not in (None, lock)", "{at for y, at in w.read if y == x} - {None, lock}")),
    ("a condition is no read", ('reads(w, frozenset(s.names) if kind == "shared" else NONE, "out")', 'reads(w, NONE, "out")')),
    ("each run of a background body is a release of its own", ("            self.run(body, frozenset(START._replace(", "            0 and self.run(body, frozenset(START._replace(")),
    ("each round of an endless loop is a release of its own", ("each(last, lambda w: w._replace(round=False)).ways", "each(last, lambda w: w._replace(round=False, read=NONE, waited=NONE)).ways")),
    ("a lock in a lock is not seen", ("if env.locks or len(set(s.names))", "if len(set(s.names))")),
    ("one object twice in a lock is not seen", ("if env.locks or len(set(s.names)) < len(s.names):", "if env.locks:")),
    # who answers (11.6, 11.8)
    ("a signal to itself counts", ("for j, s in enumerate(sets) if j != k]", "for j, s in enumerate(sets)]")),
    ("a signal in front of the endless loop counts", (" if not stays - {inside})", ")")),
    ("a loop that can be left holds for ever", ("w.loops.items() if not out]", "w.loops.items()]"), (" if not all(Walk(program, program.contexts[k][:3] + ([s],), shut, True, h).loops[no][1] for h in holds)}", "}")),
    ("a way out of a loop counts before its wait is answered", ("if not all(Walk(program, program.contexts[k][:3] + ([s],), shut, True, h).loops[no][1] for h in holds)}", "if no in held}")),
    ("a limit does not lead out of a loop", ("([s],), shut, True, h)", "([s],), shut, False, h)")),
    ("a condition that holds keeps nobody in a loop", ("loops[no][1] for h in holds)", "loops[no][1] for h in holds[:1])")),
    ("a condition that holds is the only case", ("loops[no][1] for h in holds)", "loops[no][1] for h in holds[-1:])")),
    ("the limit of a condition that holds for ever passes as well", ('steady = {p for', 'steady = NONE and {p for')),
    ("who stands in a wait for ever signals still", (" and all(w.waits[p][2] for p in shut):", ":")),
    ("a task that nobody starts signals still", ('(w.kind != "start" or w.event in others(k, again)) and ', "")),
    ("a signal behind a wait that nobody answers counts", ("program.contexts[k], shut, ", "program.contexts[k], NONE, ")),
    ("a limit leads past a wait that nobody answers", ("            if not self.by_limit:", "            if not self.by_limit and s.number is None and not env.limits:")),
    ("only a wait without a limit needs an answer", ("for p in lost(k) - named]", "for p in lost(k) - named if not w.waits[p][2]]")),
    ("the start by an event needs no answer", ('if w.kind == "start" and w.event not in others(k, again):\n            mine', "if False:\n            mine")),
    ("a condition needs an answer for each of its objects", ("not others(k, again) & set(names)", "not others(k, again) >= set(names)")),
    ("a store is no answer to a condition", ("self.signals[place] = (", 'self.signals["" if s.op == "write" else place] = (')),
    ("a `clear` in front of the wait is not looked at", ("lambda w: w._replace(taken=w.taken | {x}))", "lambda w: w)")),
    ("what comes once answers nothing", ("if not sure & set(names) or (", "if True or (")),
    ("a store in front of a loop holds though the loop stores again", ("NONE.union(more, *[", "NONE.union(*[")),
    ("what comes once answers a wait that comes again", ('(kind == "event" and not first or names[0] in before)', "False")),
    ("what is taken in front of the end of a body is not looked at", (" or names[0] in before)", ")")),
    ("a signal that an `if` can skip comes surely", ("bool(outs), frozenset.intersection(", "bool(outs), NONE.union(")),
    ("a sure signal behind a wait that nobody answers counts", ("sure = [sent for loop, sent in v.stuck if loop != held[0]] + [sent for no, (_, _, sent) in v.loops.items() if no == held[0]]", "sure = [w.loops[held[0]][2]]")),
    ("a store that comes once answers though others change the object", (' if kind == "event" or x not in others(j, changes)}', "}")),
    ("a `pop` answers who waits for a value", ('("room " + x if s.op == "pop" else x,', "(x,")),
    ("two tasks may not wait for one condition", ('if f[0] == "event"] + list(', 'if f[0] in ("event", "shared")] + list(')),
    ("an event may stand beside something else in `await`", ('len(s.names) > 1 and "event" in', 'len(s.names) > 9 and "event" in')),
    ("two conditions in one `await` are refused as well", ('and "event" in [self.p.what[n] for n in s.names]', "")),
    ("a second context may clear", (" + list(w.clears.items())", "")),
    ("a started task is no waiter", ('([(w.name, w.event)] if w.kind == "start" else [])', "[]")),
    ("a task may wait for the event that starts it", ("(user.setdefault(x, k) != k or (x == w.event and p in w.waits))", "user.setdefault(x, k) != k")),
    ("one event may start two tasks", ('mine.append((p, "Q33301", " " + x))', "pass")),
    ("a wait in a handler is no waiter", ('if f[0] == "event"] + list(', 'if f[0] == "event" and w.kind != "handler"] + list(')),
    # which waits need a limit, and how long they last (11.7)
    ("a limit around a block reaches into its cleanups", ("env._replace(limits=(), top=False), state._replace(S=0, U=0)", "env._replace(top=False), state._replace(S=0, U=0)")),
    ("an operation counts as one with a limit", ("longest < NEVER or bool(env.limits)", 'kind == "op" or longest < NEVER or bool(env.limits)')),
    ("a lock around a call is not seen", ('place="%s/%s." % (place, x) if x else env.place)', 'place="%s/%s." % (place, x) if x else env.place, locks={} if x else env.locks)')),
    ("a limit lasts as long as it says", ("return n + 1 if", "return n if")),
    ("a clock that is off changes nothing", ("return n + 1 if self.tick is None else", "return n + 1 if True else")),
    ("the ticks of a limit are those of the slowest clock", ("Fraction(n * self.tick[1], 100)", "Fraction(n * self.tick[0], 100)")),
    ("a tick is as long as the fastest clock makes it", ("Fraction(100, self.tick[0])", "Fraction(100, self.tick[1])")),
    ("an operation with a limit lasts as long as the limit", ("min(NEVER if n is None else n for n in (own, chip))", "own if own is not None else NEVER if chip is None else chip")),
    ("a limit that is longer than the operation can pass", ("(chip is None or s.number < chip)", "True")),
    ("what goes on to its end is left out of the time", ("self.p.lasts(s.number) + st.U)", "self.p.lasts(s.number))")),
    ("the cleanups are left out of the work that goes on", ("U=min(NEVER, state.U + new.S))", "U=state.U)")),
    ("a limit ends what goes on to its end", ("longest = chip if whole else min(", "longest = min(")),
    ("a limit is a way out of what goes on to its end", ("for m, _ in env.limits if not whole and place not in self.steady]", "for m, _ in env.limits]")),
    ("only the longest work counts, not all of it", ("min(NEVER, state.U + longest * whole)", "max(state.U, longest * whole)")),
    ("only the innermost limit can be too short", ("st.o, min(NEVER, state.U + st.U)))", "st.o, state.U))")),
    ("a limit that is too short for the work under it is not seen", ('if s.number < st.U and (st.U < NEVER or self.kind == "background"):', "if False:")),
    ("a limit as long as the work under it is too short", ("if s.number < st.U and (", "if s.number <= st.U and st.U and (")),
    ("a limit is judged by the ticks that it can last", ("if s.number < st.U and (", "if self.p.lasts(s.number) < st.U and (")),
    ("work without an end is no work", (' and (st.U < NEVER or self.kind == "background"):', " and st.U < NEVER:")),
    ("a limit around a wait is no way on", ("+ [(m, behind(False)) for m, _ in env.limits if not whole and place not in self.steady]", "")),
    ("the time in transactions is left out", ("state.H + longest * memory", "state.H")),
    ("the time in transactions is not cut by a limit", ("state.H + min(most, st.H)", "state.H + st.H")),
    ("a transaction goes on to its end like an erase", ('"whole" in marks, "memory" in marks', '"whole" in marks or "memory" in marks, "memory" in marks')),
    ("the most waits are those of the longest way", ("*map(max, old[1:], state[1:])", "*max(old[1:], state[1:])")),
    # which limit counts, and what a driver does itself (11.7)
    ("a limit that is as long as the one around it can count", ("self.p.lasts(s.number) < env.limits", "self.p.lasts(s.number) <= env.limits")),
    ("every limit can count", (" and (not env.limits or self.p.lasts(s.number) < env.limits[-1][1])", "")),
    ("only the outermost limit counts", (" or self.p.lasts(s.number) < env.limits[-1][1])", ")")),
    ("two limits are compared by their numbers, not by their ticks", ("(mark, self.p.lasts(s.number or 0))", "(mark, s.number or 0)"), ("self.p.lasts(s.number) < env.limits", "s.number < env.limits")),
    ("a call on a bus may stand in a handler", ('if self.kind == "handler" or env.locks else {}', 'if self.kind != "handler" and env.locks else {}')),
    ("a call on a bus may stand in a lock", ('if self.kind == "handler" or env.locks else {}', 'if self.kind == "handler" else {}')),
    ("a call on a bus gives the others their turn", ("lambda w: reads(w, NONE, None, *s.names[1:]))}", "lambda w: reads(w._replace(body=True, round=True), NONE, None, *s.names[1:]))}")),
    ("what a call on a bus brings is new without a wait", ("lambda w: reads(w, NONE, None, *s.names[1:]))}", "lambda w: reads(w._replace(waited=frozenset(y for y, _ in w.read)), NONE, None, *s.names[1:]))}")),
    ("a limit ends a call on a bus", ('return {"end": each(state, lambda w: reads(w, NONE, None, *s.names[1:]))}', 'return dict([(m, each(state, lambda w: reads(w, NONE, None, *s.names[1:]))) for m in ["end"] + [n for n, _ in env.limits]])')),
    # loops, ways and cleanups
    ("only the first way of an `if`", ("for part in s.parts + [[]] * (len(s.parts) < 2):", "for part in s.parts[:1]:")),
    ("an `if` without `else` is always taken", ("for part in s.parts + [[]] * (len(s.parts) < 2):", "for part in s.parts:")),
    ("one round of a loop", ("while head and n < (NEVER if endless else s.number):", "while head and n < 1:")),
    ("a loop with a bound has all its rounds", ('if s.op == "loop" and not endless:', "if False:")),
    ("a `for` may have none", ('if s.op == "loop" and not endless:', "if not endless:")),
    ("a wait in front of the loop counts for each round", ("each(head, lambda w: w._replace(round=False)) if endless", "head if endless"), ("each(last, lambda w: w._replace(round=False)).ways", "last.ways")),
    ("any loop of a background task may be without a bound", ('env.top and self.kind == "background")', 'self.kind == "background")')),
    ("what stands behind `leave` counts", ("return {s.op: state}", 'return {s.op: state, "end": state}')),
    ("a cleanup runs at the end of its block only", ("self.leave(outs, way, st, cleanups, env)", "self.leave(outs, way, st, [], env)")),
    ("the cleanup that was set first runs first", ("for s in reversed(cleanups):", "for s in cleanups:")),
    ("an `errdefer` runs at every end", ('(s.op == "defer" or way == "fail" or isinstance(way, tuple))', "True")),
    ("an `errdefer` does not run when a limit leaves the block", (' or way == "fail" or isinstance(way, tuple))', ' or way == "fail")')),
    ("a wait in a cleanup gives nobody a turn", ("state = new and new._replace(", "state = new and new._replace(ways=frozenset(w._replace(body=any(v.body for v in state.ways), round=any(v.round for v in state.ways)) for w in new.ways), ")),
    ("a function that returns ends its caller", ('way in ("fail", "leave")', 'way == "fail"')),
    ("a function that fails ends its caller without `try`", ('way in ("fail", "leave")', 'way == "leave"')),
    ("`try` in front of a call or a block is not looked at", ('"fail" if s.tried and way != "leave" else "end"', '"end"')),
    ("`try await` goes on behind", ('join(outs, "fail" if s.tried else "end", behind(False))', 'join(outs, "end", behind(False))')),
]


def verdict(m, text):
    """what this version says; a wrong one may break, or go round for ever"""
    def stop(*_):
        raise RecursionError("no end")
    signal.signal(signal.SIGVTALRM, stop)
    signal.setitimer(signal.ITIMER_VIRTUAL, 0.3)
    try:
        return m.judge(m.Program(text))
    except (KeyError, IndexError, TypeError, ValueError, AttributeError, RecursionError) as e:
        return "breaks: %s" % e
    finally:
        signal.setitimer(signal.ITIMER_VIRTUAL, 0)


def main():
    """The random programs that a wrong version judges as waits.py does say nothing about it; the others go to the second program"""
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    first, last = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 else (0, len(WRONG))
    spec = importlib.util.spec_from_file_location("waits_walk", os.path.join(HERE, "waits_walk.py"))
    walk = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(walk)
    right, source, bad = walk.load(os.path.join(HERE, "waits.py")), open(os.path.join(HERE, "waits.py")).read(), 0
    table = right.read(open(os.path.join(HERE, "waits.txt")).read()) if os.path.exists(os.path.join(HERE, "waits.txt")) else []
    r, programs = random.Random(77), []
    with tempfile.TemporaryDirectory() as d:
        for k, (name, *changes) in list(enumerate(WRONG))[first:last]:
            text = source
            for old, new in changes:
                assert text.count(old) == 1, (name, old, text.count(old))
                text = text.replace(old, new)
            path = os.path.join(d, "wrong%d.py" % k)
            open(path, "w").write(text)
            wrong, n, other, found = walk.load(path), 0, 0, 0
            c = walk.Compare(wrong)
            while n < int(sys.argv[1]) and c.count["differ"] + c.count["careful"] + found < 5 and other < 200:
                if n == len(programs):
                    program = walk.make(r) if r.random() < .5 else walk.rare(r)
                    programs.append((program, right.judge(right.Program(program))))
                program, result = programs[n]
                n += 1
                says = verdict(wrong, program)
                if says != result:
                    other += 1
                    if says.startswith("breaks"):
                        found += 1
                        continue
                    c.program(program)
                    if other % 10 == 0:
                        c.flush()
            c.flush()
            if not c.count["differ"] + c.count["careful"] + found:               # too rare there: then the programs of the table go to the second program
                for program, result in table:
                    if not verdict(wrong, program) == result and not verdict(wrong, program).startswith("breaks"):
                        c.program(program)
                c.flush()
            found, seen = found + c.count["differ"] + c.count["careful"], sum(verdict(wrong, program) != result for program, result in table)
            bad += found < 1 or seen < 5
            print("%2d %-68s %5d programs, %3d judged otherwise, found %3d, seen in waits.txt %3d%s" % (k, name, n, other, found, seen, "" if found > 0 and seen > 4 else "   TOO FEW"), flush=True)
    print("%d wrong versions, %d too few" % (last - first, bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
