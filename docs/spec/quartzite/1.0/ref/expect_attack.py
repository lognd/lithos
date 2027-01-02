#!/usr/bin/env python3
"""The attack on the reference of chapter 17: random runs, judged by expect.py and by the walk of expect_ticks.c.
Python 3, standard library only.  Build first: cc -O2 -o expect_ticks expect_ticks.c

usage: python3 -I expect_attack.py [--seed s] [--runs n] [--other <module.py>]
"""
import os
import random
import subprocess
import sys
import types
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import expect


def changes(r, length, first, values, how_many):
    """a random list of changes, some of them to the value that is there already"""
    times = sorted(r.sample(range(1, length + 20), min(how_many, length + 19)))
    return [str(first)] + ["%d:%s" % (t, r.choice(values)) for t in times]


def line_of(r, length, bit):
    """a serial line with bytes of a sender whose clock can be wrong, with pauses, spikes and broken stop bits"""
    t, out, sent, speed = r.randint(0, 20), [], [], bit * r.choice([1, 1, 1, Fraction(102, 100), Fraction(97, 100), Fraction(93, 100)])
    while t < length and len(sent) < 6:
        if r.random() < 0.15:                          # a spike
            out += [(t, 0), (t + max(1, int(bit / 4)), 1)]
            t += r.choice([int(bit / 4) + 2, int(2 * bit)])
        byte = r.choice([0, 255, 0x55, 65, r.randrange(256)])
        bits = [0] + [byte >> k & 1 for k in range(8)] + [0 if r.random() < 0.05 else 1]
        out += [(round(t + k * speed), b) for k, b in enumerate(bits)] + [(round(t + 10 * speed), 1)]
        sent.append(byte)
        t = round(t + 10 * speed) + r.choice([0, 0, 1, int(bit), 30])
    clean = []
    for at, level in out:                              # times rise, the later one counts
        while clean and clean[-1][0] >= at:
            clean.pop()
        clean.append((at, level))
    return ["1"] + ["%d:%d" % x for x in clean if x[0] > 0], sent


def random_run(r):
    length = r.choice([40, 60, 100, 200, 300])
    lines, probes, nets = [["run", str(length)]], [], []
    for name in ["a", "b"][:r.randint(1, 2)]:
        lines.append(["net", name] + changes(r, length, r.randint(0, 1), [0, 1], r.choice([0, 1, 3, 6, 12])))
        nets.append(name)
    if r.random() < 0.6:
        lines.append(["switch", "key", str(r.choice([0, 1, 5, 7, 10, 20]))] + changes(r, length, 0, [0, 1], r.choice([1, 2, 4, 8])))
        nets.append("key")
    lines.append(["value", "v"] + changes(r, length, r.randint(0, 9), range(10), r.choice([0, 2, 5])))
    if r.random() < 0.7:
        lines.append(["event", "go"] + [str(t) for t in sorted(r.sample(range(length + 5), r.choice([0, 1, 2, 4])))])
        probes.append("go")
    probes += [n + "." + w for n in nets for w in ("rose", "fell", "edges")]
    sent = None
    if r.random() < 0.5:
        bit = r.choice([Fraction(2), Fraction(4), Fraction(8), Fraction(5), Fraction(7, 2), Fraction(25, 3)])
        wave, sent = line_of(r, length, bit)
        lines.append(["net", "tx"] + wave)
    for k in range(r.randint(3, 6)):
        t = lambda: r.randint(0, length + (5 if r.random() < 0.2 else 0))
        window = r.choice([[], [], ["after", str(t())], ["during", "%d..%d" % tuple(sorted((t(), t())))], ["within", str(t())]]
                          + [["within", str(r.choice([1, 5, 10, 20, 60])), "after", r.choice(probes)]] * 3)
        kind = r.choice(["count", "count", "high", "value"] + ["text"] * 3 * (sent is not None))
        if kind == "count":
            low = r.randint(0, 3)
            what = [r.choice(probes), r.choice(["%d..%d" % (low, low + r.randint(0, 2)), "..%d" % low, "%d.." % low, "%d..%d" % (low, low)])]
        elif kind == "high":
            low = r.choice([0, 0.25, 0.5])
            what = [r.choice(nets), "%s..%s" % (low, low + r.choice([0.25, 0.5]))]
        elif kind == "value":
            low = r.randint(0, 6)
            what = ["v", "%d..%d" % (low, low + r.randint(2, 9))]
        else:                                          # mostly what was sent, so that many pass
            a = r.randint(0, len(sent))
            part = r.choice([sent, sent, sent, sent[a:], sent[:a], sent + [7]])
            what = ["tx", str(bit), ",".join(str(x) for x in part) or "-"]
        lines.append(["expect", "e%d" % k, kind] + what + window)
    return "\n".join(" ".join(x) for x in lines)


def judged(texts, module=expect):
    return [module.read(t)[0][0].text() for t in texts]


def walked(texts):
    """what the second program says, one line for each run"""
    out = subprocess.run([os.path.join(HERE, "expect_ticks")], input="\n\n".join(texts) + "\n", capture_output=True, text=True, check=True).stdout
    return out.split("\n")[:-1]


def load(source):
    module = types.ModuleType("other")
    exec(compile(source, "other", "exec"), module.__dict__)
    return module


def main():
    args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    if set(args) - {"--seed", "--runs", "--other"} or len(sys.argv) % 2 == 0:
        sys.exit(__doc__)
    r = random.Random(int(args.get("--seed", 1)))
    module = load(open(args["--other"]).read()) if "--other" in args else expect
    left, bad, seen = int(args.get("--runs", 1000)), 0, {}
    total = left
    while left > 0:
        texts = [random_run(r) for _ in range(min(left, 2000))]
        left -= len(texts)
        for text, one, two in zip(texts, judged(texts, module), walked(texts)):
            for word in one.split():
                seen[word.split(":")[1]] = seen.get(word.split(":")[1], 0) + 1
            if one != two:
                bad += 1
                if bad < 4:
                    print("the two programs differ:\n%s\n  expect: %s\n  walk:   %s\n" % (text, one, two))
    print("%d runs, %d differ; expectations: %s" % (total, bad, ", ".join("%s %d" % x for x in sorted(seen.items()))))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
