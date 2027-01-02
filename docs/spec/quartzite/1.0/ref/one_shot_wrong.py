#!/usr/bin/env python3
"""Runs wrong versions. Of the rule in one_shot.py: the clock of one_shot_attack.c has to see each, and so have at least five of the vectors.
Of one_shot_bodies.py: one_shot_paths.py has to come to another finding for each, and so have at least five of the vectors.
Of the pieces of code in one_shot_walk.c: the walk has to come to harm with each.
usage: python3 -I one_shot_wrong.py rule <programs> [<from> <to>]
       python3 -I one_shot_wrong.py bodies <programs> [<from> <to>]
       python3 -I one_shot_wrong.py pieces [<from> <to>]"""
import importlib.util
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
RULE = [
    ("a fire at the end of the hold time still closes the pin", "elif t >= armed[1]:", "elif t > armed[1]:"),
    ("the hold time is not looked at", "elif t >= armed[1]:", "elif False:"),
    ("the hold time is as long as it says and no tick longer", '(t, over(t, n["hold"]))', '(t, up(t + n["hold"]))'),
    ("the shot is as long as it says and no tick longer", 't = over(t, n["for"])', 't = up(t + n["for"])'),
    ("the band of the clock is forgotten", 'n * (10000 + d["band"])', "n * 10000"),
    ("the clock can only be slower", 'n * (10000 + d["band"])', 'n * (10000 - d["band"])'),
    ("one tick less, as if the first one were whole", "// (10000 * tick)) + 1 ", "// (10000 * tick)) "),
    ("one tick more", "// (10000 * tick)) + 1 ", "// (10000 * tick)) + 2 "),
    ("the count is rounded down", '-(-n * (10000 + d["band"]) // (10000 * tick)) + 1', 'n * (10000 + d["band"]) // (10000 * tick) + 1'),
    ("the fire pin opens between two ticks", 't = over(t, n["for"])', 't = t + n["for"]'),
    ("disarm leaves the arm pin to the tick", "            arm.append((armed[0], min(t, armed[1])))\n            res, armed = ", "            arm.append((armed[0], armed[1]))\n            res, armed = "),
    ("nobody opens the arm pin when the hold time is over", "            arm.append((armed[0], min(t, armed[1])))\n            res, armed = ", "            arm.append((armed[0], t))\n            res, armed = "),
    ("a channel can fire twice", 'res, armed, used = "ok %d" % t, None, True', 'res, armed, used = "ok %d" % t, None, False'),
    ("an arm uses the channel up", "            res, armed = str(t), None\n", "            res, armed, used = str(t), None, True\n"),
    ("a lapse uses the channel up", 'res, armed, left = "Lapsed %d" % t, None, True', 'res, armed, left, used = "Lapsed %d" % t, None, True, True'),
    ("the next release forgets the shot", "res, last_end, left = str(t), t, False", "res, last_end, left, used = str(t), t, False, False"),
    ("with a switch nothing lapses", "elif t >= armed[1]:", "elif t >= armed[1] and not switch:"),
    ("the arm pin opens before the fire pin does", "fire.append((start, t)), arm.append((armed[0], t))", "fire.append((start, t)), arm.append((armed[0], min(t, armed[1])))"),
    ("the body goes on behind a lapse", 'res, armed, left = "Lapsed %d" % t, None, True', 'res, armed, left = "Lapsed %d" % t, None, False'),
    ("the mode changes while a release is open", "turn = lambda: asked if stays or last_end < asked else (last_end // tick + 1) * tick", "turn = lambda: asked"),
    ("a release that ends at a tick is over for this tick", "turn = lambda: asked if stays or last_end < asked else (last_end // tick + 1) * tick", "turn = lambda: asked if stays else max(asked, up(last_end))"),
    ("a mode with `arms` for the channel waits for it all the same", "turn = lambda: asked if stays or", "turn = lambda: asked if"),
    ("a mode with `arms` for the channel holds up its next release", "            if not stays:\n                break\n", "            if not stays:\n                break\n            t = (t // tick + 1) * tick\n"),
    ("no mode stops the task", "            if not stays:\n                break\n", ""),
    ("every other mode stops the task", "            if not stays:\n                break\n", "            break\n"),
    ("a release begins at the tick that sees the event", "if begins and t >= asked and change is None:", "if begins and t > asked and change is None:"),
    ("the pins stay as they are on a fault", "(a, min(b, fault)) for a, b in some", "(a, b) for a, b in some"),
    ("a call that ends at the fault has ended", "res if over < fault else", "res if over <= fault else"),
    ("the arm pin of a switch is moved", '"-" if switch else closed(arm)', "closed(arm)"),
    ("the count of ticks has 8 bits", "// (10000 * tick)) + 1 ", "// (10000 * tick)) + 1 & 255 "),
    ("the count of ticks has 16 bits", "// (10000 * tick)) + 1 ", "// (10000 * tick)) + 1 & 65535 "),
    ("the time has 32 bits", "numbers = lambda line: {k: int(v) for", "numbers = lambda line: {k: int(v) & 0xFFFFFFFF for"),
]
# B stands for one_shot_bodies.py, H for handles.py, on which it rests
B, H = "one_shot_bodies.py", "handles.py"
CHECK = "p.how != \"&\" and handles.wanted(p) == ARMED and any(isinstance(q, Open) for q in are)"
WAIT = "if e.kind == \"wait\" and getattr(e, \"event\", None) and st is not None:"
MARK = 'lambda q: "Armed" if e.event in q.clear else q'
BODIES = [
    ("nobody asks for an await", B, CHECK, "False"),
    ("an old signal decides: no clear is asked for", B, MARK, 'lambda q: "Armed"'),
    ("the clear of any event will do", B, MARK, 'lambda q: "Armed" if q.clear else q'),
    ("a clear in front of the `arm` counts", B, "return frozenset(Open() if", "return frozenset(Open(CLEARED) if", "SAFE, ARMED =", "CLEARED = set()\nSAFE, ARMED =",
     "            return {\"ok\": self.marked(st, lambda q: Open(q.clear | {e.event}", "            CLEARED.add(e.event) if e.word == \"clear\" else None\n            return {\"ok\": self.marked(st, lambda q: Open(q.clear | {e.event}"),
    ("the clear is enough, nothing is awaited", B, "Open(q.clear | {e.event} if e.word == \"clear\" else q.clear - {e.event})", "\"Armed\" if e.word == \"clear\" else q"),
    ("a signal of its own counts as a decision", B, "else q.clear - {e.event})", "else q.clear)"),
    ("a call that gets the event may signal it", B, "        return self.marked(st, lambda q: Open(q.clear - gets))\n", "        return st\n"),
    ("a time that passes, and a condition, count as a decision", B, WAIT, 'if e.kind == "wait" and st is not None:', MARK, 'lambda q: "Armed"'),
    ("an await does not count when its limit ends it", B, "        return super().ways(e, st)\n\n    def asks", "        return super().ways(e, st)\n\n    def stop(self, st, at):\n"
     "        super().stop(undone(st), at)\n\n    def asks", "class Reader(reader.Reader):", "def undone(st):\n    return {x: undecided(s) if \"Armed\" in s else s for x, s in st.items()}\n\n\nclass Reader(reader.Reader):"),
    ("an await in a cleanup does not count", B, WAIT, WAIT[:-1] + ' and not any(k.kind == "cleanup" for k in self.frames):'),
    ("an await without a limit does not count", B, WAIT, WAIT[:-1] + ' and any(k.kind == "limit" for k in self.frames):'),
    ("an await counts for one channel only", B, "st = self.marked(st, " + MARK + ")", 'one = next((x for x, s in st.items() if any(isinstance(q, Open) for q in s)), None)\n            st = {**st, **{x: s for x, s in self.marked(st, ' + MARK + ").items() if x is one}}"),
    ("a fire in a cleanup is refused", B, CHECK, CHECK + ' or p.how != "&" and handles.wanted(p) == ARMED and any(k.kind == "cleanup" for k in self.frames)'),
    ("a call that takes it armed is no fire", B, CHECK, CHECK + ' and c.g.kind == "op"'),
    ("a look through a `&` is a fire", B, 'p.how != "&" and handles.wanted(p) == ARMED', 'handles.wanted(p) in (ARMED, SAFE | ARMED) and (p.how == "&" or handles.wanted(p) == ARMED)'),
    ("a call that gives it back armed is no arm", B, "return undecided(s) if p.type", "return undecided(s) if p in reader.OPS[\"OneShot\", \"arm\"].params and p.type"),
    ("what comes in armed has to be awaited here", H, "start = {p: wanted(p) for p in f.params if p.kept}", "start = {p: self.back.__globals__[\"undecided\"](wanted(p)) if p.type[0] == \"OneShot\" else wanted(p) for p in f.params if p.kept}"),
    ("a task may have it `Safe | Armed`", B, "            if (f.kind == \"task\" or f.handler) and not p.loan or p.how == \"shared\":\n", "            if p.how == \"shared\":\n"),
    ("a `shared` may have it `Safe | Armed`", B, "p.type[0] == \"OneShot\" and handles.wanted(p) != SAFE", "p.type[0] == \"OneShot\" and handles.wanted(p) != SAFE and p.how != \"shared\""),
    ("the entry mode may arm", B, "if here and (entry or ", "if here and (t is None or ", "if entry else ():", "if False else ():"),
    ("an `arm` behind a channel that goes in by value is not seen", B, 'and "Safe" in handles.wanted(p) and p in self.arming(c.g):', 'and "Safe" in handles.wanted(p) and p.how != "own" and p in self.arming(c.g):'),
    ("a header that gives it back armed by value is no `arm`", B, '(gives if p.how == "own" else', '(False if p.how == "own" else'),
    ("an `arm` in a `lock` is not seen", B, "self.out_of.update({x: [p] for x, p in zip(s.inner, s.shared)})", "pass"),
    ("a `shared` channel that goes on to a function is not seen", B, 'and "Safe" in handles.wanted(p) and p in self.arming(c.g):', 'and "Safe" in handles.wanted(p) and p.how != "shared" and p in self.arming(c.g):'),
    ("where two go in and one comes out, it is none of them", B, "self.out_of[got[0][0]] = [self.thing[x] for", "self.out_of[got[0][0]] = [] and [self.thing[x] for"),
    ("where two go in and one comes out, it is the first", B, "if x.kept and p.how == \"own\" and p.type == c.gives]", "if x.kept and p.how == \"own\" and p.type == c.gives][:1]"),
    ("a mode that stops the context has to name the channel too", B, "here = t is None or n.g.name not in [k.text for k in names(t, \"stops\")]", "here = True"),
    ("the modes are not asked", B, "        self.outside()\n", ""),
    ("a program without modes may arm", B, "in modes or [(\"the only mode\", True, None)]:", "in modes:"),
    ("an `arm` in a function below is not seen", B, "and p in self.arming(c.g):", "and c.g.kind == \"op\" and p in self.arming(c.g):"),
    ("a header that gives it back armed is no `arm` for the modes", B, "        return [p for p in g.params if p.type and", "        return [p for p in g.params if g.kind == \"op\" and p.type and"),
    ("one mode that names the channel is enough", B, "for name, entry, t in modes or", "for name, entry, t in [m for m in modes if m[1] or not any(x.text in [k.text for k in names(y[2], \"arms\")] for y in modes)] if modes else"),
    ("a condition is not looked at", H, "        if s.kind == \"if\":\n            st = self.runs(s.c, st)\n", "        if s.kind == \"if\":\n"),
    ("a call keeps in mind what becomes of its last channel only", H, "            return new\n        if g.waits", "            new.update({x: frozenset([\"Safe\"]) for p, x, _ in c.hands[:-1] if p.type[0] == \"OneShot\" and way != \"ok\"})\n            return new\n        if g.waits"),
    ("`return error.X` is a good way out", H, "return self.exit(s.way, s.at, st, \"Q43007\")", "return self.exit(\"ok\", s.at, st, \"Q43007\")"),
    ("a limit of the caller stops nothing", H, "        if self.f.stopped:\n            self.exit(\"cancelled\"", "        if False:\n            self.exit(\"cancelled\""),
    ("a limit around a call does not stop it", H, "            self.stop(after(\"cancelled\"), c.at)", "            pass"),
    ("a stopped call leaves the channel as after an error", H, "after(\"cancelled\")", "after(g.errors[0] if g.errors else \"ok\")"),
    ("a loop over numbers runs at least once", H, "begin if s.ends else None", "(end if s.c is None else begin) if s.ends else None"),
    ("the part behind `orelse` runs on every end of a loop", H, "begin if s.ends else None", "begin if s.ends and not s.bound else None"),
    ("an errdefer runs on every way out", H, "if st is not None and (always or error):", "if st is not None:"),
    ("a cleanup runs at the end of its block only", H, "        for i in range(len(frames) - 1, k - 1, -1):\n            for always, body in reversed(frames[i].clean):", "        for i in range(len(frames) - 1, k - 1, -1):\n            for always, body in reversed(frames[i].clean) if len(frames) - k == 1 else ():"),
]
PIECES = [
    ("fire does not look at the clock", "        s->pc = s->st == ARMED && s->count < s->until ? F3 : L1;", "        s->pc = s->st == ARMED ? F3 : L1;"),
    ("fire looks with interrupts on", "case F1: s->mask = 1;", "case F1:"),
    ("fire goes on although the hold time is over", "        s->pc = s->st == ARMED && s->count < s->until ? F3 : L1;", "        s->pc = F3;"),
    ("a lapse leaves the arm pin closed", "case L1: s->arm = 0;", "case L1:"),
    ("arm can be interrupted", "case A2: s->mask = 1;", "case A2:"),
    ("disarm forgets the pin", "case D1: s->arm = 0;", "case D1:"),
    ("the channel is not marked as spent", "case F3: s->used = 1;", "case F3:"),
    ("the time of fire counts from before the pin closes", "case F4: s->st = FIRING;", "case F4: s->until = s->count + TICKS(s->dur); s->st = FIRING;", "case F6: s->until = s->count + TICKS(s->dur);", "case F6:"),
    ("fire keeps the end of the hold time", "case F6: s->until = s->count + TICKS(s->dur);", "case F6:"),
    ("the tick does not end fire, the task does", "(s->st == ARMED || s->st == FIRING) && s->count >= s->until", "s->st == ARMED && s->count >= s->until",
     "case F8: if (way || s->st != IDLE) return 0;", "case F8: if (way || s->count < s->until) return 0; s->arm = 0; open_fire(s); s->st = IDLE;"),
    ("nobody watches the hold time", "(s->st == ARMED || s->st == FIRING) && s->count >= s->until", "s->st == FIRING && s->count >= s->until"),
    ("the tick leaves the arm pin closed", "is cut short\"; s->arm = 0; s->tick = 3;", "is cut short\"; s->tick = 3;"),
    ("the tick leaves the fire pin closed", "case 3: open_fire(s); s->tick = 4;", "case 3: s->tick = 4;"),
    ("a hold time and a shot have one tick less", "(TIMES[d] + U - 1) / U + 1)", "(TIMES[d] + U - 1) / U)"),
    ("the count leaves out a tick whose handler still waits", "case F6: s->until = s->count + TICKS(s->dur);", "case F6: s->until = s->count - s->due + TICKS(s->dur);"),
    ("and so does the hold time", "case A3: s->until = s->count + TICKS(s->hold);", "case A3: s->until = s->count - s->due + TICKS(s->hold);"),
    ("the change forgets that a channel is armed", "s->changed = 1; if (!s->stays", "s->changed = 1; s->st = IDLE; if (!s->stays"),
    ("a limit ends fire and leaves the pins", "case F8: if (way || s->st != IDLE) return 0;", "case F8: if (way == 1) { s->pc = LEFT; return 1; } if (way || s->st != IDLE) return 0;"),
    ("a limit ends fire and opens the pins", "case F8: if (way || s->st != IDLE) return 0;", "case F8: if (way == 1) { s->arm = 0; open_fire(s); s->st = IDLE; s->pc = LEFT; return 1; } if (way || s->st != IDLE) return 0;"),
    ("a body may end with an armed channel", "if (way == 3) s->pc = D1;", "if (way == 3) s->pc = LEFT;"),
    ("the mode does not wait for the release", "(s->no_more && !s->open)", "s->no_more"),
    ("the panic path opens the fire pin first", "case 2: s->arm = 0; s->panic = 3; break;\n    case 3: open_fire(s); s->panic = 4; break;", "case 2: open_fire(s); s->panic = 3; break;\n    case 3: s->arm = 0; s->panic = 4; break;"),
    ("the panic path forgets the arm pin", "case 2: s->arm = 0; s->panic = 3;", "case 2: s->panic = 3;"),
    ("the reset comes before the pins", "case 1: s->mask = 1; s->panic = 2;", "case 1: s->mask = 1; s->panic = 4;"),
]


def changed(source, *pairs):
    """The source with each pair of texts, the old one and the new one, exchanged."""
    for old, new in zip(pairs[::2], pairs[1::2]):
        assert source.count(old) == 1, (source.count(old), old)
        source = source.replace(old, new)
    return source


def load(path):
    spec = importlib.util.spec_from_file_location("wrong", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def rule(some, count):
    source, missed = open(os.path.join(HERE, "one_shot.py")).read(), 0
    vectors = load(os.path.join(HERE, "one_shot.py")).read(os.path.join(HERE, "one_shot.txt"))
    for k, (name, *pairs) in enumerate(some):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "wrong.py")
            open(path, "w").write(changed(source, *pairs))
            got = subprocess.run([sys.executable, "-I", os.path.join(HERE, "one_shot_attack.py"), str(1000 + k), count, path], capture_output=True, text=True, env=dict(os.environ, SHOW="0")).stdout
            m = load(path)
        seen, by = int(re.search(r"differ (\d+)", got).group(1)), 0
        for p in vectors:
            body = [x for x in p if not x[0].startswith("= ")]
            try:
                out = m.judge([x[0] for x in body])
            except Exception:
                out = None
            by += out != ([x[1] or "" for x in body], [x[0][2:] for x in p if x[0].startswith("= ")])
        missed += seen == 0 or by < 5
        print("%-55s %6d random programs, %3d vectors%s" % (name, seen, by, "" if seen and by >= 5 else "   MISSED"), flush=True)
    print("%d wrong versions of the rule, %d missed" % (len(some), missed))


def bodies(some, count):
    missed = 0
    for k, (name, file, *pairs) in enumerate(some):
        with tempfile.TemporaryDirectory() as d:
            for f in ("one_shot_bodies.py", "one_shot_paths.py", "handles.py", "handles_read.py", "handles_paths.py"):
                shutil.copy(os.path.join(HERE, f), d)
            open(os.path.join(d, file), "w").write(changed(open(os.path.join(HERE, file)).read(), *pairs))
            run = lambda *a: subprocess.run([sys.executable, "-I", os.path.join(d, a[0])] + list(a[1:]), capture_output=True, text=True, env=dict(os.environ, SHOW="0"))
            got = run("one_shot_paths.py", "--random", str(2000 + k), count)
            check = run("one_shot_bodies.py", "--check", os.path.join(HERE, "one_shot_bodies.txt")).stdout
        seen = re.search(r"differ (\d+)", got.stdout)                    # where the second judge says it is not to see: the wrong version stops
        by = re.search(r"programs, (\d+) differ", check)
        seen, by = int(seen.group(1)) if seen else 1, int(by.group(1)) if by else 5
        missed += seen == 0 or by < 5
        print("%-62s %6d random programs, %3d vectors%s" % (name, seen, by, "" if seen and by >= 5 else "   MISSED"), flush=True)
    print("%d wrong versions of the rule for bodies, %d missed" % (len(some), missed))


def pieces(some):
    source, missed = open(os.path.join(HERE, "one_shot_walk.c")).read(), 0
    for name, *pairs in some:
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "walk")
            open(path + ".c", "w").write(changed(source, *pairs))
            subprocess.run(["gcc", "-O2", "-w", "-o", path, path + ".c"], check=True)
            got = subprocess.run([path], capture_output=True, text=True).stdout.split("\n")[0]
        missed += not got.startswith("harm")
        print("%-55s %s%s" % (name, got.split(", state")[0], "" if got.startswith("harm") else "   MISSED"), flush=True)
    print("%d wrong versions of the pieces, %d missed" % (len(some), missed))


def main():
    part = lambda some, at: some[int(at[0]):int(at[1])] if len(at) > 1 else some
    if sys.argv[1] == "rule":
        rule(part(RULE, sys.argv[3:]), sys.argv[2])
    elif sys.argv[1] == "bodies":
        bodies(part(BODIES, sys.argv[3:]), sys.argv[2])
    else:
        pieces(part(PIECES, sys.argv[2:]))


if __name__ == "__main__":
    main()
