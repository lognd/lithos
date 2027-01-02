#!/usr/bin/env python3
"""Compares avr_tail.py with a scheduler that knows no stack and no byte: it keeps a list of the tasks that have begun, asks before each unit
of time which of them holds the highest level, and lets the interrupts that have come go first. Both have to give the same trace.
avr_tail_walk.c does the rest: it walks through the instructions with an interrupt at each of them.

usage: python3 -I avr_tail_attack.py <seed> <programs> [wrong version of avr_tail.py]
"""
import importlib.util
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True


def load(path, name="tail_under_test"):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def make(r):
    names = ["a", "b", "c", "d"][:r.choice([1, 2, 2, 3, 3, 4])]
    levels = sorted(r.choice([1, 2, 3, 4]) for _ in names)
    r.shuffle(levels)
    out = []
    for t, l in zip(names, levels):
        steps, open_ = [], False
        for _ in range(r.randrange(1, 7)):
            w = r.random()
            if w < .35:
                steps.append("run %d" % r.randrange(1, 4))
            elif w < .45:
                steps.append("off %d" % r.randrange(1, 4))
            elif w < .60 and len(names) > 1:
                steps.append("signal %s" % r.choice(names))
            elif w < .85:
                steps += ["end"] if open_ else ["section %d" % r.randint(l, 5)]
                open_ = not open_
            elif open_:
                steps.append("pause %d" % r.randrange(1, 6))
            else:
                steps.append("wait")
        if open_:
            steps.append("end")
        while sum(s.startswith("signal") for s in steps) > 1:                 # two tasks that keep each other going would never end
            steps.remove([s for s in steps if s.startswith("signal")][0])
        out.append((t, l, steps))
    order = {t: k for k, (t, _, _) in enumerate(out)}
    for k, (t, l, steps) in enumerate(out):                                    # signals go one way round, so the work ends
        out[k] = (t, l, [s for s in steps if not s.startswith("signal") or order[s.split()[1]] > k])
    text = ["task %s %d: %s" % (t, l, "; ".join(steps or ["run 1"])) for t, l, steps in out]
    r.shuffle(text)
    handlers = ["x", "y", "z"][:r.choice([1, 2, 2, 3])]
    text += ["handler %s %d: %s" % (h, r.randrange(1, 3), " ".join(r.sample(names, r.randrange(1, len(names) + 1)))) for h in handlers]
    text.append("at " + " ".join("%d %s" % x for x in sorted((r.randrange(0, 25), r.choice(handlers)) for _ in range(r.randrange(1, 7)))))
    return "\n".join(text)


def schedule(p):
    """the same answer without a stack: who has begun and not ended, and which level each holds"""
    coming, due, marks, behind = list(p.at), [], set(), dict.fromkeys(p.level, 0)
    begun, runs, trace, now = {}, dict.fromkeys(p.level, 0), [], 0                # begun: task -> [step, units done, ceiling, end of the pause]
    order = list(p.level)

    def held():
        return max([max(p.level[t], b[2]) for t, b in begun.items()], default=0)

    def begin():
        above = [t for t in marks if p.level[t] > held()]
        if above:
            t = min(above, key=lambda t: (-p.level[t], order.index(t)))
            marks.remove(t)
            assert t not in begun
            begun[t] = [behind[t], 0, 0, None]
            runs[t] += 1
    while True:
        due += [h for t, h in coming if t <= now and h not in due]
        coming = [x for x in coming if x[0] > now]
        due = list(dict.fromkeys(due))
        if due:
            h = [h for h in p.handlers if h in due][0]
            due.remove(h)
            trace += [h] * p.handlers[h][0]
            now += p.handlers[h][0]
            marks |= set(p.handlers[h][1])
            begin()
            continue
        if not begun:
            if not coming:
                break
            trace += [None] * (coming[0][0] - now)
            now = coming[0][0]
            continue
        t = max(begun, key=lambda t: max(p.level[t], begun[t][2]))
        b = begun[t]
        if b[0] == len(p.body[t]):
            behind[t] = 0
            del begun[t]
            begin()
            continue
        step = p.body[t][b[0]]
        if step[0] == "run":
            trace.append(t)
            now, b[1] = now + 1, b[1] + 1
            if b[1] == int(step[1]):
                b[0], b[1] = b[0] + 1, 0
            continue
        if step[0] == "pause":
            b[3] = now + int(step[1]) if b[3] is None else b[3]
            if now < b[3]:
                trace.append(t + ".")
                now += 1
            else:
                b[0], b[3] = b[0] + 1, None
            continue
        b[0] += 1
        if step[0] == "off":
            trace += [t] * int(step[1])
            now += int(step[1])
        elif step[0] == "section":
            b[2] = int(step[1])
        elif step[0] == "wait":
            behind[t] = b[0]
            del begun[t]
            begin()
        else:
            if step[0] == "end":
                b[2] = 0
            else:
                marks.add(step[1])
            begin()
    out, k = [], 0
    while k < len(trace):
        n = k
        while n < len(trace) and trace[n] == trace[k]:
            n += 1
        if trace[k]:
            out.append("%s %d-%d" % (trace[k], k, n))
        k = n
    return ", ".join(out) + "; " + " ".join("%s %d" % x for x in runs.items())


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    m = load(sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "avr_tail.py"))
    r, differ, units = random.Random(int(sys.argv[1])), 0, 0
    for n in range(int(sys.argv[2])):
        text = make(r)
        p = m.Program(text)
        want = schedule(p)
        try:
            got = m.judge(p)
        except AssertionError as e:
            got = "stopped: %s" % e
        units += want.count("-")
        if got != want:
            differ += 1
            if differ <= 3:
                print("----\n%s\navr_tail.py: %s\nscheduler:   %s" % (text, got, want))
    print("programs %d, pieces of the traces %d, differ %d" % (int(sys.argv[2]), units, differ))
    sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
