#!/usr/bin/env python3
"""Random questions about readings: readings.py and the second program, readings_attack.c, have to give the same answer.
usage: gcc -O2 -o readings_attack readings_attack.c -lm
       python3 -I readings_attack.py <seed> <questions> [a wrong version of readings.py]"""
import importlib.util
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
    if r.random() < .08:
        limit = r.randrange(5, 60)
        period = limit + r.randrange(0, 20)
        return ["release %s%s deadline %d period %d" % (r.choice(["reads", "duties", "plain", "plain", "plain"]), r.choice(["", " count 2", " count 3", " count 5"]), limit, period),
                "lasts " + " ".join(str(r.choice([limit, limit + 1, r.randrange(1, limit), r.randrange(1, limit), limit + period, limit + period + 1, r.randrange(1, 3 * period)])) for _ in range(r.randrange(1, 7)))]
    kind, bits = r.random(), r.choice([8, 10, 12, 12])
    last, off = 2**bits - 1, r.choice([0, 0, 0.25, 0.5, 2, 4.25, 7, 7.25])
    near = lambda x: min(last, max(0, round(x) + r.randrange(-3, 4)))
    if kind < .45:
        v, k, dv, dk = r.choice([3.3, 5, 1.1, 2.5]), r.choice([1, 2, 11, 24.9, 50, 0.05]), r.choice([0, 1, 2]), r.choice([0, 1, 2])
        zero = r.choice(["0", "0", "0.5", "0.25", "0.1"])
        share = r.choice(["0..1", "0..1", "0..0.95", "0..0.5", "0.045..0.955", "0.1..0.9", "%.3f..%.3f" % (r.uniform(0, .4), r.uniform(.6, 1))])
        beyond = r.choice(["", "", " beyond above", " beyond below", " beyond both", " beyond both"])
        ends = [float(x) * 2**bits for x in share.split("..")]
        count = r.choice([0, last, r.randrange(last + 1), r.randrange(last + 1), r.randrange(last + 1), near(ends[0]), near(ends[1]), near(ends[0] + off), near(ends[1] - off), near(float(zero) * 2**bits)])
        return ["chain bits %d off %g vref %.3f..%.3f scale %.4f..%.4f zero %s offset %g share %s%s"
                % (bits, off, v * (1 - dv / 100), v * (1 + dv / 100), k * (1 - dk / 100), k * (1 + dk / 100), zero, r.choice([0, 0.0126, 0.5, 0.001]), share, beyond), "count %d" % count]
    if kind < .5:
        return ["wiper bits %d off %g" % (bits, off), "count %d" % r.choice([0, last, near(0), near(last), r.randrange(last + 1)])]
    if kind < .7:
        x, rows = 32000.0, []
        for t in sorted(r.sample(range(-20, 121, 5), r.randrange(2, 9))):
            x *= r.uniform(.5, .9)
            rows.append("%d/%d..%d" % (t, x * .97, x * r.uniform(.98, 1.03)))
        o = r.choice([10000, 4700, 33000])
        leak = r.choice(["", "", "leak 0.15 vref 3.3 ", "leak 1 vref 3.234..3.366 ", "leak 5 vref 4.9..5.1 "])
        return ["ntc %s bits %d off %g r %d..%d %srows %s" % (r.choice(["low", "high"]), bits, off, o * .99, o * 1.01, leak, " ".join(rows)), "count %d" % r.choice([0, last, r.randrange(last + 1), r.randrange(last + 1)])]
    if kind < .85:
        channels, convert, period = r.randrange(1, 6), r.randrange(1, 60), r.randrange(20, 400)
        head = "trigger clock %dMHz off %s%% period %d channels %d convert %d" % (r.choice([8, 16, 125, 170]), r.choice(["0", "1", "0.5", "2"]), period, channels, convert)
        room = max(1, period - channels * convert)
        near = (room / (int(head.split()[2][:-3]) * (1 + float(head.split()[4][:-1]) / 100)))
        return [head, r.choice(["deadline", "deadline %.3fus" % (near * r.choice([.5, .999, 1.001, 1.2]) + .0005), "read %d" % r.randrange(period), "read %d" % min(period - 1, max(0, room + r.randrange(-2, convert + 2)))])]
    turn, sleep = r.randrange(3, 30), ""
    a = r.randrange(0, 200)
    b = a + r.randrange(1, 90)
    if r.random() < .5:
        sleep = " sleep %d %d" % (a, b)
    calls, t = [], 0
    for _ in range(r.randrange(1, 9)):
        t += r.choice([0, 1, 2, turn, turn - 1, 3 * turn, r.randrange(60)])
        calls.append(t)
    return ["continuous turn %d%s" % (turn, sleep), "read " + " ".join(map(str, calls))]


def second(questions, program=os.path.join(HERE, "readings_attack")):
    text = "\n\n".join("\n".join(q) for q in questions) + "\n"
    return subprocess.run([program], input=text, capture_output=True, text=True, check=True).stdout.splitlines()


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "readings.py"))
    count, differ, none = int(args[1]), 0, 0
    for k in range(0, count, 5000):
        questions = [make(r) for _ in range(min(5000, count - k))]
        answers = second(questions)
        assert len(answers) == len(questions)
        for lines, want in zip(questions, answers):
            try:
                got = first.answer(lines)
            except Exception as e:                                           # a wrong version may stumble
                got = repr(e)
            none += want == "none"
            if got != want:
                differ += 1
                if differ <= 3 and len(args) < 3:
                    print("\n".join(lines), "\n  readings.py: %s\n  second:      %s" % (got, want))
    print("%d questions, %d times none: %d differ" % (count, none, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
