#!/usr/bin/env python3
"""Wrong versions of handles.py, each with one mistake that a reader of chapter 7 can make. Python 3, standard library only.

usage: python3 -I handles_wrong.py <vectors> [<first> <last>]            how many vectors see each; at least five have to
       python3 -I handles_wrong.py --random <programs> [<first> <last>]  how many random programs the second program judges otherwise
Behind it stands how many of the refused programs a wrong version accepts, and on how many of these the machine comes to harm.
The first 34 are from an older checker, the next 14 are holes that audits found in it, the others are new.
"""
import os
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(HERE)
WRONG = [
    # ---- from the older checker
    ("the first branch wins", "return join(self.behind(s.a, st), self.behind(s.b, st) if s.b else st)",
     "a, b = self.behind(s.a, st), self.behind(s.b, st) if s.b else st\n            return a if a is not None else b"),
    ("a join keeps what both ways have", "{x: out.get(x, GONE) | st.get(x, GONE) for x in {**out, **st}}", "{x: out.get(x, GONE) & st.get(x, GONE) or out.get(x, GONE) for x in {**out, **st}}"),
    ("a loop is read once", "            if more == head:", "            if True:"),
    ("`continue` is forgotten", 'more = join(head, end, got.get("continue"))', "more = join(head, end)"),
    ("`break` is forgotten", 'return join(got.get("break"), begin if s.ends', "return join(None, begin if s.ends"),
    ("`errdefer` runs always", "if st is not None and (always or error):", "if st is not None:"),
    ("`errdefer` runs never", "if st is not None and (always or error):", "if st is not None and always:"),
    ("`errdefer` runs on `none`", 'self.leave(st, 0, way not in ("ok", "none"), at, code)', 'self.leave(st, 0, way != "ok", at, code)'),
    ("the first cleanup runs first", "for always, body in reversed(frames[i].clean):", "for always, body in frames[i].clean:"),
    ("the outer block is left first", "for i in range(len(frames) - 1, k - 1, -1):", "for i in range(k, len(frames)):"),
    ("no cleanup at `break` and `continue`", 'self.leave(st, k + 1, False, s.at, "Q43007")) if k is not None', "st) if k is not None"),
    ("a stopped wait does not leave the body", "        if self.f.stopped:\n            self.exit(", "        if False:\n            self.exit("),
    ("a limit in the body stops nothing", '            if self.frames[k].kind == "limit":\n', "            if False:\n"),
    ("a limit reaches into a cleanup", '            if self.frames[k].kind == "cleanup":\n                return\n            if self.frames[k].kind == "limit":', '            if self.frames[k].kind == "limit":',
     "if st is None or self.nearest() is None:", 'if st is None or self.nearest() is None and way != "cancelled":'),
    ("only a limit right at a call stops it", 'g.stopped = g.stopped or limit or f.stopped and f.waits == "stop" and not clean', "g.stopped = g.stopped or limit"),
    ("nothing is asked at the end of a lock", "return self.block(s.body, {**st, **lock}, lock)", "return self.block(s.body, {**st, **lock}, {})"),
    ("a refused state goes on", "st[x] = are & wanted(p)", "st[x] = are"),
    ("one handle twice in a call passes", 'if others and set(others + [p.how]) != {"&"}:', 'if others and set(others + [p.how]) != {"&"} and not (x.kept and x.type[0] != "memory"):'),
    ("a name that holds something is filled", "            there = st.get(x, GONE)\n            if there != GONE:", "            there = GONE\n            if there != GONE:"),
    ("a name is asked before its handle has left it", "        new, on = dict(st), True\n        for (x, at), got", "        new, on = dict(st), True\n        st = {**st, **{x: s for x, s in before.items() if st.get(x) == GONE}}\n        for (x, at), got",
     '        """a value and the names that it gets; `do` is a value without a name"""\n', "        before = st\n"),
    ("`same` is any state in which it may come", 'return came if s == "same" else', 'return wanted(p) if s == "same" else'),
    ("`same` is asked once for all states", "for self.came in [{**start, p: frozenset([q])} for p in same for q in sorted(start[p])] or [start]:", "for self.came in [start]:",
     "self.mute = [p for p in same if len(self.came[p]) > 1]", "self.mute = []"),
    ("a handler gives up what it has", 'f.handler = f.kind == "fn" and (f.inside or f.started)', "f.handler = False"),
    ("a task gives up what it has", 'if p.kept and p.how == "own" and self.f.kind == "fn" and not self.f.handler:', 'if p.kept and p.how == "own" and not self.f.handler:'),
    ("a `&` can be changed", 'if are != GONE and x.how == "&" and p.how != "&":', "if False:"),
    ("a `&` can be given away", 'if st is not None and x.how == "&":', "if False:"),
    ("a read of memory is no use", "            st = self.there(e.name, st, e.at)\n", "            pass\n"),
    ("a handler of an error begins with the good state", 'good, late = ways.pop("ok", None), self.behind(e.by, join(*ways.values()))',
     'good = ways.pop("ok", None)\n            late = self.behind(e.by, good if ways else None)'),
    ("a wait that is stopped leaves the state as it was", 'return {**ways, "Timeout": got["late"]}', 'return {**ways, "Timeout": st}'),
    ("`error` covers `none`", 'named.get("error") if way in errors else None', 'named.get("error")', "not (w in f.errors and \"error\" in named)]", 'not "error" in named]'),
    ("`try` has no way out", 'self.exit(way, e.at, ways[way], "Q43008")', "pass"),
    ("what a block leaves behind is forgotten", "            for x in names:\n                self.over(x, st, at, code)\n", "", " or any(not GONE & st.get(x, GONE) for x in names):", ":"),
    ("what goes back may be gone", "        if not are <= want:\n", "        if not are - GONE <= want:\n"),
    ("a handle that comes out needs no name", 'if got and x is None and self.f.kind != "top":', "if False:"),
    # ---- holes that audits found
    ("another transfer goes back", "if GONE <= there and self.thing.setdefault(x, got[0]) != got[0]:", 'if GONE <= there and self.thing.setdefault(x, got[0]) != got[0] and x.type[0] != "Transfer":'),
    ("another channel or memory goes back", "if GONE <= there and self.thing.setdefault(x, got[0]) != got[0]:", 'if GONE <= there and self.thing.setdefault(x, got[0]) != got[0] and x.type[0] == "Transfer":'),
    ("a run line is not asked for the state", "                self.asks(n, st)\n", "                pass\n"),
    ("a task may end in any state", 'return wanted(p) if p.how == "own" else', 'return states_of(p.type[0]) if p.how == "own" else'),
    ("a claim in a body passes", 'self.say("Q43021", e.at,', '(lambda *x: None)('),
    ("a part in a call does not count as the whole", "            c.parts += parts\n            c.hands.append((p, x, at))\n",
     "            c.parts += parts\n            c.hands += [(p, x, at)] if size is None else []\n"),
    ("a limit stops `erase`, `write` and `cancel`", '("end" if t.get("its") else "stop")', '"stop"'),
    ("a lock in a lock passes", '        if self.locked():\n            self.say("Q34135"', '        if False:\n            self.say("Q34135"'),
    ("a lock behind a call in a lock passes", 'if self.locked() and g.kind != "op" and g.locks:', "if False:"),
    ("one object twice in a lock passes", "            if x in s.shared[:i]:", "            if False:"),
    ("one shared object for two parameters passes", 'if others and set(others + [p.how]) != {"&"}:', 'if others and set(others + [p.how]) != {"&"} and p.how != "shared":'),
    ("a wait in a lock passes", '        if self.locked():\n            self.say("Q34006"', '        if False:\n            self.say("Q34006"'),
    ("the register end of a transfer is not read", "                c.parts += uses(x, here)\n", ""),
    ("a shared object passes with other states", 'if p.how == "shared" and x.type and wanted(p) != wanted(x):', "if False:"),
    # ---- new
    ("a shared object passes with fewer states", 'if p.how == "shared" and x.type and wanted(p) != wanted(x):', 'if p.how == "shared" and x.type and not wanted(x) <= wanted(p):'),
    ("a transfer is the same when its channel is", "self.thing.setdefault(x, got[0]) != got[0]:", "(self.thing.setdefault(x, got[0]) != got[0] and (x.type[0] != \"Transfer\" or self.thing[x][0] != got[0][0])):"),
    ("a transfer is the same when its memory is", "self.thing.setdefault(x, got[0]) != got[0]:", "(self.thing.setdefault(x, got[0]) != got[0] and (x.type[0] != \"Transfer\" or self.thing[x][1] != got[0][1])):"),
    ("the memory of a lent transfer is not compared", 'if want and have and want[0] == have[0] == "Transfer" and want[1] != have[1]:', "if False:", "        if want != have:\n", '        if want != have and not (want and have and want[0] == have[0] == "Transfer"):\n'),
    ("the bound of a loop is no way on", ", self.behind(s.arm, begin) if s.bound else None)", ")"),
    ("the right side of `and` always runs", "st = join(st, self.runs(e.b, st))", "st = self.runs(e.b, st)"),
    ("a call in a condition is not seen", "            st = self.runs(s.c, st)\n            return join(", "            return join("),
    ("the state of a result is not asked", 'self.back(None, given[0][1], self.f.states or states_of(self.f.gives[0]), s.at, "the normal return")', "pass"),
    ("a `pub` function is asked only when a limit reaches it", "f.pub or not f.body", "not f.body"),
    ("a call in a cleanup can be stopped", ' and f.waits == "stop" and not clean', ' and f.waits == "stop"'),
    ("a wait in a cleanup makes a function one that can be stopped", '"stop" if ("stop", False) in wait else', '"stop" if "stop" in {w for w, _ in wait} else'),
    ("a handler can be called", 'if g.kind != "op" and g.handler and', "if False and"),
    ("an outcome that is kept is the good one", "return join(*ways.values())\n            st, given", 'return ways.get("ok")\n            st, given'),
    ("a `for` over memory does not read it", "c=data(first.at, *uses(first.name, first.at)) if memory else None)", "c=None)"),
    ("one memory for two parameters passes", 'if others and set(others + [p.how]) != {"&"}:', 'if others and set(others + [p.how]) != {"&"} and not (x.type and x.type[0] == "memory"):'),
    ("a `return f(..)` hands on the good way only", '        for way, st in ways.items():\n            self.exit(way, s.at, st, "Q43007")\n', '        self.exit("ok", s.at, ways.get("ok"), "Q43007")\n'),
    ("a `return` in a cleanup passes", 'if loops is not None and (n.kind in ("try", "return") or', 'if loops is not None and (n.kind == "try" or'),
    ("a `break` out of a cleanup passes", ' or n.kind in ("break", "continue") and not loops):', "):"),
    ("no limit works in a cleanup", '        """a wait is stopped: by each limit around it, and by one around the call of this body"""\n',
     '        if any(fr.kind == "cleanup" for fr in self.frames):\n            return\n'),
    ("a run line leaves the handle with its name", "st = {**st, **{x: GONE for _, x, _ in n.hands if x.kept}}", "pass"),
    ("a run begins in the first state that the header names", "start = {p: wanted(p) for p in f.params if p.kept}", 'start = {p: frozenset(sorted(wanted(p))[:1]) if p.how == "own" else wanted(p) for p in f.params if p.kept}'),
    ("a run line wants every state that the header names", "elif not are - GONE <= wanted(p):", 'elif not are - GONE <= wanted(p) or c.kind == "begin" and are != wanted(p):'),
    ("a way out that a header leaves out is like the normal return", 's = p.post if way == "ok" else named.get(way,', 's = p.post if way == "ok" or way not in named and not ("error" in named and way in errors) else named.get(way,'),
    ("`error` goes before an error that is named", 'named.get(way, named.get("error") if way in errors else None)', 'named.get("error", named.get(way)) if way in errors else named.get(way)'),
    ("a `let` takes an array out of its name", 'e.kind == "name" and e.name.how in ("own", "array") and', 'e.kind == "name" and e.name.how == "array" and'),
    ("only the first branch of an `if` that is a value", "            st = join(self.behind(e.a, st), self.behind(e.b, st))\n", "            st = self.behind(e.a, st)\n"),
    ("a static of the body does not go to the hardware", 'for p, x, at in lent if x.how == "array"]', 'for p, x, at in lent if x.how == "array" or x.lasting]'),
    ("a local array goes to a function that hands it on", 'if p.taken or g.kind != "op" and p in g.lends]', "if p.taken]"),
    ("memory behind a `&` can be written", 'if st is not None and e.writes and e.name.how == "&":', "if False:"),
    ("a task has something behind a `&`", 'if (f.kind == "task" or f.handler) and p.loan:\n                self.say(', 'if False:\n                self.say('),
    ("nothing is claimed twice", 'self.say("Q43001", e.at,', '(lambda *x: None)('),
    ("a handle that a function gives back is a new one", "[(things[0] if len(things) == 1 else (\"made\", c.at),", "[((\"made\", c.at),"),
    ("the part behind `orelse` begins in front of the condition", "self.behind(s.arm, begin) if s.bound", "self.behind(s.arm, head) if s.bound"),
    ("a way goes on behind what a block leaves behind", "                st = None                                            # no way goes on that was refused\n                break\n",
     "                pass\n"),
    ("a way goes on behind a handle without a name", 'on = self.say("Q43007", core(s.e).at,', 'self.say("Q43007", core(s.e).at,'),
    ("the store is a block of its own", 'BLOCK = {"store": "flash"}', "BLOCK = {}"),
    ("a `retained` array goes to the hardware", ' and not t.get("retained")', ""),
    ("an element that is lent is only read", "            c.parts += parts\n            c.hands.append((p, x, at))\n",
     "            c.parts += parts + (uses(x, at) if size is None else [])\n            c.hands += [] if size is None else [(p, x, at)]\n"),
    ("a copy does not read the buffer", "size + element(x.type[1])), parts=parts + uses(x, at))", "size + element(x.type[1])), parts=parts)"),
    ("one value or one event under two names passes", 'for p, x, at in c.hands + getattr(c, "also", []):', "for p, x, at in c.hands:"),
    ("the edit is offered without asking", 'if at not in out and not judge("\\n".join(lines)):', "if at not in out:"),
]


def version(*pairs):
    """handles.py with each old text replaced by the new one, in whichever of its two files it stands"""
    source = {name: open(os.path.join(HERE, name + ".py"), encoding="utf-8").read() for name in ("handles_read", "handles")}
    for old, new in zip(pairs[::2], pairs[1::2]):
        where = [name for name in source if source[name].count(old) == 1]
        if len(where) != 1:
            raise SystemExit("not once: %r" % old)
        source[where[0]] = source[where[0]].replace(old, new)
    had = sys.modules.get("handles_read")
    made = {}
    for name in ("handles_read", "handles"):
        made[name] = types.ModuleType(name)
        made[name].__file__ = os.path.join(HERE, name + ".py")
        sys.modules["handles_read"] = made["handles_read"]
        exec(compile(source[name], name, "exec"), made[name].__dict__)
    sys.modules["handles_read"] = had
    return made["handles"]


def lines(v, text):
    try:
        return v.lines_of(text)
    except v.NotRead as e:
        return ["%d:%d not read" % e.at]
    except RecursionError:
        return ["no end"]


def main():
    a = [x for x in sys.argv[1:] if x != "--random"]
    if not a:
        sys.exit(__doc__)
    import handles
    import handles_paths
    import handles_programs
    import handles_read
    import handles_run
    first, last = (int(a[1]), int(a[2])) if a[2:] else (0, len(WRONG))
    if "--random" in sys.argv:
        programs = []                                                # those on which the two programs say the same, to the last place
        for seed in range(10 ** 7, 10 ** 7 + int(a[0])):
            text = handles_programs.program(seed)
            try:
                found = ["%d:%d %s" % (at + (code,)) for at, code in handles_paths.judge(text)]
            except handles_paths.Unread:
                continue
            if [x.split(" + ")[0] for x in lines(handles, text)] == found:
                programs.append((text, found))
    else:
        programs = [(text, want) for _, _, text, want in handles.vectors(open(a[0], encoding="utf-8").read())]
    few, all_passed, all_harm, least = 0, 0, 0, len(programs)
    for name, *pairs in WRONG[first:last]:
        v, seen, passed, harm = version(*pairs), 0, 0, 0
        for seed, (text, want) in enumerate(programs):
            got = lines(v, text)
            if "--random" in sys.argv:
                got = [x.split(" + ")[0] for x in got]
            if not got and want and not want[0].endswith("not read"):    # it accepts what is refused: does it do harm?
                passed += 1
                try:
                    tree = handles_read.read(text)
                except handles_read.Found:
                    tree = v.read(text)
                harm += bool(handles_run.harm(tree, seed, 60))
            seen += got != want
        few += seen < 5 and "--random" not in sys.argv
        print("%-62s %4d of %d programs%s; accepts %3d of the refused, harm on %3d" %
              (name, seen, len(programs), "" if seen >= 5 or "--random" in sys.argv else " TOO FEW", passed, harm))
        sys.stdout.flush()
        all_passed, all_harm, least = all_passed + passed, all_harm + harm, min(least, seen)
    print("%d wrong versions: each seen by %d programs or more; %d times one accepts a refused program, and %d times that does harm" %
          (len(WRONG[first:last]), least, all_passed, all_harm))
    sys.exit(1 if few else 0)


if __name__ == "__main__":
    main()
