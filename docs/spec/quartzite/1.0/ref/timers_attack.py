#!/usr/bin/env python3
"""Random questions about outputs, steps and encoders: timers.py and the second program, timers_attack.c, have to give the same answer. Then two searches
over the bridge: the stores of `enable()` against a fault line that moves between any two of them, and the loop of page 9c that counts its tries.
usage: gcc -O2 -o timers_attack timers_attack.c -lm
       python3 -I timers_attack.py <seed> <questions> [a wrong version of timers.py]
       python3 -I timers_attack.py search"""
import importlib.util
import itertools
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def load(path):
    spec = importlib.util.spec_from_file_location("under_test", path)
    m = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(m)
    return m


def make(r):
    kind = r.random()
    if kind < .5:
        center, count = r.random() < .5, r.choice([2, 3, 5, 8, 12, 15, 16, 24, 30, 31, 32])
        period, repeat = count * (1 + center), r.choice([1, 1, 1, 2, 3])
        until = period * r.randrange(2, 8) + r.randrange(period)
        head = "timer %s count %d" % ("center" if center else "edge", count) + (" repeat %d" % repeat if repeat > 1 else "")
        pair, brk = r.random() < .6, r.random() < .4
        head += " dead %d" % r.choice([1, 2, 3, 5, count]) * pair + " break" * brk
        if pair and r.random() < .7:
            head += " fall %d" % r.randrange(0, 25)
        head += " max %s%%" % r.choice([88, 90, 50, 95, 33.3]) * (r.random() < .25) + " bits %d" % r.choice([4, 5, 5, 6]) * (count > 12 and r.random() < .4)
        calls = ["duty"] * 4 + (["enable"] * 2 + ["disable"] if pair or brk else []) + (["line low", "line high", "tripped", "enable"] if brk else []) + ["panic"] * (r.random() < .1 and (pair or brk))
        moments = sorted(r.choice([r.randrange(until), r.randrange(0, until, period)]) for _ in range(r.randrange(1, 9)))
        body = []
        if (pair or brk) and r.random() < .7:
            body.append("%d enable" % r.choice([0, moments[0]]) if moments[0] else "0 enable")
        for t in moments:
            w = r.choice(calls)
            body.append("%d %s" % (t, w + (" %g%%" % r.choice([0, 100, 50, 25, 2.5, 97.5, r.randrange(101)]) if w == "duty" else "")))
        return [head] + body + ["until %d" % until]
    if kind < .8:
        rates = [2000, 5000, 10000, 20000, 25000, 40000, 50000, 62500, 100000]
        setup = r.choice([0, 0, 5, 30, 120])
        head = "steps rate %d..100000" % r.choice(rates[:5]) + (" setup %d" % setup if setup else "")
        until, body, t = r.randrange(300, 2500), [], 0
        for _ in range(r.randrange(2, 12)):
            w = r.choice(["rate", "rate", "start", "start", "start", "endless", "stop_after", "stop_at", "stop_at", "done"])
            back = " back" * (setup > 0 and r.random() < .5)
            body.append("%d %s" % (t, {"rate": "rate %d" % r.choice(rates), "start": "start" + back, "endless": "endless" + back, "done": "done",
                                       "stop_after": "stop_after %d" % r.choice([0, 1, 2, 3, 9]), "stop_at": "stop_at %d" % r.choice([0, 1, 2, 4, 8, 15, 4294967295])}[w]))
            t += r.choice([0, 0, 1, 10, 20, 50, 100, r.randrange(1, 400)])
        return [head] + [b for b in body if int(b.split()[0]) < until] + ["until %d" % until]
    if kind < .82:
        return ["encoder edge %s%% fastest %d" % (r.choice([25, 12.5, 15, 20, 10]), r.choice([6000, 1000, 400, 12000, r.randrange(50, 20000)]))]
    entry = r.randrange(0, 12)
    until, body, t, a, b = 400, [], 0, r.randrange(2), r.randrange(2)
    head = "encoder entry %d read %d a %d b %d" % (entry, entry + r.randrange(0, 6), a, b)
    while True:
        t += r.choice([0, 1, 2, 5, 12, 20, 20, 40])
        if t > 360:
            return [head] + body + ["until %d" % until]
        if r.random() < .6:
            a ^= r.random() < .95
            body.append("%d a %d" % (t, a))
        else:
            b ^= 1
            body.append("%d b %d" % (t, b))


def second(questions, program=os.path.join(HERE, "timers_attack")):
    text = "\n\n".join("\n".join(q) for q in questions) + "\n"
    return subprocess.run([program], input=text, capture_output=True, text=True, check=True).stdout.splitlines()


def enable_stores():
    """enable() is: take the flag away, set the switch, read the flag, and if it is set open the switch again and say no. The line may move before each of
    these steps and behind the last one. The flag may never stand while the switch is closed, and `yes` is only said when the line was quiet."""
    runs = 0
    for first, *moves in itertools.product((0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1)):
        low, flag, switch, said = first, 1, 0, None
        for step, new in enumerate(moves):
            def settle():
                nonlocal flag, switch
                if low:
                    flag, switch = 1, 0
            if new and not low:                                              # a short pull between two steps counts as well
                low = 1
                settle()
            low = new
            settle()
            if step == 0:
                flag = 0
            elif step == 1:
                switch = 1
            elif step == 2:
                said = not flag
            elif step == 3 and not said:
                switch = 0
            settle()
            if step >= 3:
                assert not (flag and switch), (first, moves)
        assert said or not switch
        runs += 1
    return runs


def tries():
    """The loop of page 9c, a release each millisecond: `on` and `count` are its statics. Each pattern of a line that is low for some of 11 releases and of a
    short circuit that is there for some of them: at most four times the bridge is closed before the panic, and no panic comes without them."""
    runs = panics = 0
    for pattern in itertools.product((0, 1, 2), repeat=11):                  # 0: quiet, 1: the line is held low, 2: a short: the line falls when the bridge is on
        on, count, tripped, switch, closed, old = False, 0, False, False, 0, True      # old: the program knew of the fault a release ago
        for what in pattern:
            if what == 1:
                tripped, switch = True, False
            if on and tripped:
                if count == 3:
                    assert closed == 4
                    panics += 1
                    break
                count, on, old = count + 1, False, False
            if not on and not old:
                old = True                                                   # the gates are not empty yet: `enable` says no
            elif not on and what != 1:
                tripped, switch, on, closed = False, True, True, closed + 1
            if what == 2 and switch:
                tripped, switch = True, False
            assert closed <= 4 and count == closed - (1 if on else 0)
        runs += 1
    return runs, panics


def main(args):
    if args == ["search"]:
        print("enable(): %d orders of a line that moves, never a flag with a closed switch" % enable_stores())
        print("the loop: %d patterns, %d panics, each behind four closed bridges" % tries())
        return 0
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "timers.py"))
    count, differ = int(args[1]), 0
    for k in range(0, count, 5000):
        questions = [make(r) for _ in range(min(5000, count - k))]
        answers = second(questions)
        assert len(answers) == len(questions)
        for lines, want in zip(questions, answers):
            try:
                got = first.answer(lines)
            except Exception as e:                                           # a wrong version may stumble
                got = repr(e)
            if got != want:
                differ += 1
                if differ <= 3 and len(args) < 3:
                    print("\n".join(lines), "\n  timers.py: %s\n  second:    %s" % (got, want))
    print("%d questions: %d differ" % (count, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
