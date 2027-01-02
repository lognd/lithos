#!/usr/bin/env python3
"""Makes random programs for a one-shot and compares one_shot.py with one_shot_attack.c, a clock with two pins, a tick and a task.
usage: gcc -O2 -o one_shot_attack one_shot_attack.c
       python3 -I one_shot_attack.py <seed> <programs> [a wrong version of one_shot.py]"""
import collections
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
    return large(r) if r.random() < .02 else small(r)


def large(r):
    """Times of hours in units of a microsecond: counts of ticks and times that need many bits."""
    tick, band, start = r.choice([1000, 10000]), r.choice([0, 100, 200]), r.choice([0, r.randrange(1 << 31, 1 << 34)])
    hold, d = r.choice([r.randrange(200000, 900000), r.randrange(60000000, 90000000)]), r.choice([r.randrange(1000, 90000), r.randrange(250000, 800000), r.randrange(65000000, 70000000)])
    wait = r.choice([r.randrange(0, hold), hold, hold + r.randrange(0, 3 * tick)])
    mode, fault = (start + r.randrange(0, 2 * hold) if r.random() < .2 else -1 for _ in "ab")
    lines = ["channel tick=%d band=%d start=%d" % (tick, band, start) + (" mode=%d" % mode if mode >= 0 else "") + (" fault=%d" % fault if fault >= 0 else "")]
    last = r.random() < .7
    lines += ["arm hold=%d" % hold, "wait %d" % wait, "fire for=%d" % d if last else "disarm", "end 1"]
    return lines, [(tick, band, start, 0, mode, 0, fault), (0, hold), (1, wait), (2, d) if last else (3, 0), (4, 1)]


def small(r):
    """One program: its lines, and the numbers that the C program needs."""
    tick = r.choice([1, 2, 5, 10, 10])
    band = r.choice([0, 0, 100, 200, 1000, 2500])
    start = r.randrange(0, 2 * tick + 1)
    switch = r.random() < .15
    mode = r.randrange(0, 12 * tick + 20) if r.random() < .3 else -1
    fault = r.randrange(0, 16 * tick + 40) if r.random() < .35 else -1
    stays = mode >= 0 and r.random() < .5
    head = "channel tick=%d" % tick + (" band=%d" % band if band else "") + (" start=%d" % start if start else "") + " switch" * switch + (" mode=%d" % mode if mode >= 0 else "") + " stays" * stays + (" fault=%d" % fault if fault >= 0 else "")
    lines, nums = [head], [(tick, band, start, int(switch), mode, int(stays), fault)]
    some = lambda most: r.choice([0, 1, r.randrange(0, most + 1), r.randrange(0, most + 1)])

    def add(text, *n):
        lines.append(text)
        nums.append(n)

    def wait():
        n = some(3 * tick + 4)
        add("wait %d" % n, 1, n)
    for _ in range(r.choice([1, 1, 2, 2, 3, 4])):
        if r.random() < .3:
            wait()
        for _ in range(r.choice([1, 1, 1, 2])):
            hold = r.randrange(1, 4 * tick + 6)
            add("arm hold=%d" % hold, 0, hold)
            for _ in range(r.choice([0, 1, 1, 2])):
                wait()
            if r.random() < .2:                                          # a wait that ends just where the hold time does
                n = max(0, (-(-hold * (10000 + band) // (10000 * tick)) + 1) * tick - r.choice([0, 0, 1, tick]))
                add("wait %d" % n, 1, n)
            if r.random() < .72:
                d = r.randrange(1, 3 * tick + 2)
                add("fire for=%d" % d, 2, d)
            else:
                add("disarm", 3, 0)
            if r.random() < .2:
                wait()
        n = some(2 * tick + 3)
        add("end %d" % n, 4, n)
    return lines, nums


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m = load(os.path.join(HERE, sys.argv[3] if len(sys.argv) > 3 else "one_shot.py"))
    r, differ, seen = random.Random(seed), 0, collections.Counter()
    for k in range(0, count, 5000):
        some = [make(r) for _ in range(min(5000, count - k))]
        text = "".join("%d %s\n%s\n" % (len(n) - 1, " ".join(map(str, n[0])), "\n".join(" ".join(map(str, x)) for x in n[1:])) for _, n in some)
        got = subprocess.run([os.path.join(HERE, "one_shot_attack")], input=text, capture_output=True, text=True, check=True).stdout.split(".\n")
        for (lines, _), g in zip(some, got):
            try:
                out, ends = m.judge(lines)
            except Exception as e:                                       # only a wrong version comes here
                out, ends = [repr(e)], []
            want = "\n".join(out + ["= " + x for x in ends]) + "\n"
            seen.update(x.split()[0] for x in out if x and not x[0].isdigit())
            seen["both pins closed"] += "fire -" not in ends
            if want != g:
                differ += 1
                if differ <= int(os.environ.get("SHOW", 2)):
                    print("\n".join("%-34s %-14s %s" % (a, b, c) for a, b, c in zip(lines + [""] * 4, want.split("\n") + [""] * 4, g.split("\n") + [""] * 4)))
    print("programs %d, differ %d; %s" % (count, differ, ", ".join("%s %d" % x for x in sorted(seen.items()))))
    sys.exit(differ > 0)


if __name__ == "__main__":
    main()
