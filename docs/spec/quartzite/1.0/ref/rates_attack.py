#!/usr/bin/env python3
"""Random questions about rates, times and CAN bits: rates.py and the second program, rates_attack.c, have to give the same answer.
usage: gcc -O2 -o rates_attack rates_attack.c
       python3 -I rates_attack.py <seed> <questions> [a wrong version of rates.py]"""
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
    """One question with small counters, so that the second program can try every setting. The asked value lies near one that can be made."""
    hertz = r.choice([8 * 10**6, 16 * 10**6, 48 * 10**6, 125 * 10**6, 170 * 10**6, 42_500_000, 32_000, 32_768, r.randrange(10**4, 2 * 10**8)])
    clock = "clock %dHz" % hertz + r.choice(["", " +/- 1%", " +/- 0.5%", " +/- 0.01%", " +/- 5%", " +/- %d.%d%%" % (r.randrange(3), r.randrange(1, 10)),
                                                 " -1.85% +1.55%", " -0.%d%% +%d%%" % (r.randrange(1, 10), r.randrange(3))])
    if r.random() < .05:
        clock = "clock %dHz..%dHz" % (hertz - (wide := hertz * r.randrange(1, 9) // 100), hertz + wide)
    kind = r.randrange(10)
    band = lambda: r.choice(["", " +/- 25%", " +/- 0.5%", " +/- 1.5%", " +/- 2.5%", " +/- 8%", " +/- 0.%d%%" % r.randrange(1, 10), " +/- %d.%d%%" % (r.randrange(1, 4), r.randrange(10))])
    if r.random() < .03:                                                     # an interval or a least time that is met exactly
        d, n, p = r.choice([1, 2, 4]), r.randrange(20, 250), r.randrange(1, 4)
        return r.choice([["clock %dHz +/- %d%%" % (d * n * 1000, p), "divide 1 2 4", "count 2..255", "%s 1000Hz +/- %d%%" % (r.choice(["rate", "pwm"]), p)],
                         ["clock 1MHz", "clocks 1..31", "at least %dus" % r.randrange(1, 31)], ["clock 1MHz", "clocks 1..31", "time %dus..%dus" % (r.randrange(1, 15), r.randrange(15, 31))]])
    if kind < 1:                                                             # places where two answers are nearly as good
        n, k, last = r.randrange(1, 7), r.randrange(10, 10**5), r.randrange(17, 300)
        return r.choice([
            ["clock %dHz" % (2 * n * (n + 1) * k), "divide 1", "count 1..255", "rate %dHz +/- 50%%" % ((2 * n + 1) * k)],
            ["clock %dHz" % hertz, "divide 1", "count 1..255", "rate %dHz +/- %d%%" % (round(hertz / (n + .5 - r.random() / (4 * n + 2))), r.choice([25, 35, 50]))],
            [clock, "divide 1", "count 1..%d" % last, "rate %dHz +/- 8%%" % round(hertz / (last * r.uniform(1, 1.09)))],
            [clock, "divide 1", "count %d..300" % last, "rate %dHz +/- 8%%" % round(hertz / (last * r.uniform(.91, 1)))]])
    if kind < 5:
        divide = r.choice(["1", "1..16", "2 4 6 8", "1 8 64", "8 16", "1/4", "1 2 4 6 8 10 12 16", "3..9", "2..24/2"])
        least = r.choice([1, 2, 2, 16])
        most = r.choice([255, 256, r.randrange(20, 300), r.randrange(17, 24)])
        d = r.choice([1, 2, 4, 8, 16]) if divide != "1/4" else .25
        n = r.choice([r.uniform(least, most), r.uniform(least, most), most + r.uniform(-1, 1), least + r.uniform(0, 3)])
        want = max(1, round(hertz / (d * n)))
        word = r.choice(["rate", "pwm"])
        ask = word + " %dHz" % want + band()
        if r.random() < .15:
            ask = word + " %dHz..%dHz" % (max(1, round(want * r.uniform(.93, 1))), round(want * r.uniform(1, 1.07)) + 1)
        return [clock, "divide " + divide, "count %d..%d" % (least, most), ask]
    if kind < 8 and r.random() < .15:                                        # in the middle between two lengths
        mega, c, wide = r.choice([8, 16, 125]), r.randrange(1, 28), r.choice([1, 2])
        pico = 10**6 // mega
        return ["clock %dMHz" % mega, "clocks 1..31", "time %.3fns..%.3fns" % (pico * (c + .5 - wide / 2) / 1000, pico * (c + .5 + wide / 2) / 1000)]
    if kind < 8:
        lengths = r.choice(["0..127 128..254/2 256..504/8 512..1008/16", "2.5 6.5 12.5 24.5 47.5 92.5 247.5 640.5", "1..31", "13 14 16 20 28 44 76 140", "4..64/4 96 128"])
        c = r.choice([3, 17, 25, 50, 100, 130, 300, 640])
        pico = max(1000, round(c * 10**12 / hertz * r.uniform(.9, 1.1)))
        if r.random() < .4:
            return [clock, "clocks " + lengths, "at least %.3fns" % (pico / 1000)]
        if r.random() < .4:
            return [clock, "clocks " + lengths, "time %.3fns" % (pico / 1000) + band()]
        return [clock, "clocks " + lengths, "time %.3fns..%.3fns" % (pico / 1000 * r.uniform(.9, 1), pico / 1000 * r.uniform(1, 1.1))]
    hertz = r.choice([8, 16, 20, 24, 40]) * 10**6
    clock = "clock %dMHz" % (hertz // 10**6) + r.choice(["", " +/- 0.005%", " +/- 0.5%", " +/- 1%", " +/- 0.%d%%" % r.randrange(1, 10)])
    a, b = sorted(r.sample([50, 60, 70, 75, 80, 85, 87.5, 90], 2))
    want = r.choice([1000, 800, 500, 250, 125, 100, r.randrange(80, 1000)])
    return [clock, "can divide 1..%d seg1 2..%d seg2 %d..%d jump %d" % (r.choice([8, 16]), r.choice([16, 40]), r.choice([1, 2]), r.choice([8, 16]), r.choice([1, 4, 16])),
            "bitrate %dkHz sample %g%%..%g%%" % (want, a, b)]


def second(questions, program=os.path.join(HERE, "rates_attack")):
    """The answers of the second program to a list of questions."""
    text = "\n\n".join("\n".join(q) for q in questions) + "\n"
    return subprocess.run([program], input=text, capture_output=True, text=True, check=True).stdout.splitlines()


def main(args):
    r, first = random.Random(int(args[0])), load(args[2] if len(args) > 2 else os.path.join(HERE, "rates.py"))
    count, differ, refused = int(args[1]), 0, 0
    for k in range(0, count, 2000):
        questions = [make(r) for _ in range(min(2000, count - k))]
        answers = second(questions)
        assert len(answers) == len(questions)
        for lines, want in zip(questions, answers):
            try:
                got = first.answer(lines)
            except Exception as e:                                           # a wrong version may stumble
                got = repr(e)
            refused += want.startswith("refused")
            if got != want:
                differ += 1
                if differ <= 3 and len(args) < 3:
                    print("\n".join(lines), "\n  rates.py: %s\n  second:   %s" % (got, want))
    print("%d questions, %d of them refused: %d differ" % (count, refused, differ))
    return differ > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
